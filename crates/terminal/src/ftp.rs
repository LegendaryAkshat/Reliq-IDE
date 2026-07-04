use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::connection::MainframeConfig;

/// Mainframe FTP client (Hercules / z/OS catalog via LIST).
pub struct MainframeFtp {
    stream: TcpStream,
    user: String,
}

impl MainframeFtp {
    pub fn connect(config: &MainframeConfig) -> Result<Self, String> {
        let addr = format!("{}:{}", config.host, config.ftp_port);
        let mut stream =
            TcpStream::connect(&addr).map_err(|e| format!("FTP connect failed ({addr}): {e}"))?;
        stream
            .set_read_timeout(Some(Duration::from_millis(10000)))
            .map_err(|e| e.to_string())?;

        let banner = read_response(&mut stream)?;
        if !banner.starts_with("220") {
            return Err(format!("FTP greeting error: {banner}"));
        }

        send_cmd(&mut stream, &format!("USER {}", config.user))?;
        let user_resp = read_response(&mut stream)?;
        if user_resp.starts_with("331") {
            send_cmd(&mut stream, &format!("PASS {}", config.password))?;
            let pass_resp = read_response(&mut stream)?;
            if !pass_resp.starts_with("230") {
                return Err(format!("FTP login failed: {pass_resp}"));
            }
        } else if !user_resp.starts_with("230") {
            return Err(format!("FTP USER failed: {user_resp}"));
        }

        Ok(Self {
            stream,
            user: config.user.clone(),
        })
    }

    pub fn list_datasets(&mut self, pattern: &str) -> Result<Vec<String>, String> {
        let data = self.list_transfer("")?;
        let mut names = parse_catalog_listing(&data);
        if pattern != "*" && !pattern.is_empty() {
            let upper = pattern.to_uppercase();
            let prefix = upper.trim_end_matches('*').trim_end_matches('.');
            names.retain(|n| n.starts_with(prefix));
        }
        names.sort();
        names.dedup();
        Ok(names)
    }

    pub fn list_members(&mut self, dataset: &str) -> Result<Vec<String>, String> {
        let dsn = dataset.trim_matches('\'').to_uppercase();
        let data = self.list_transfer(&format!("{dsn}/"))?;
        Ok(parse_catalog_listing(&data))
    }

    pub fn read_dataset(&mut self, dataset: &str) -> Result<String, String> {
        let dsn = dataset.trim_matches('\'').to_uppercase();
        let path = if dsn.contains('(') {
            let open = dsn.find('(').unwrap();
            let close = dsn.find(')').unwrap_or(dsn.len());
            let base = &dsn[..open];
            let member = &dsn[open + 1..close];
            format!("{base}/{member}")
        } else {
            dsn
        };

        let bytes = self.retr_binary(&path)?;
        Ok(decode_mainframe_bytes(&bytes))
    }

    pub fn store_dataset(&mut self, dataset: &str, content: &str) -> Result<(), String> {
        let dsn = dataset.trim_matches('\'').to_uppercase();
        let path = if dsn.contains('(') {
            let open = dsn.find('(').unwrap();
            let close = dsn.find(')').unwrap_or(dsn.len());
            let base = &dsn[..open];
            let member = &dsn[open + 1..close];
            format!("{base}/{member}")
        } else {
            dsn
        };
        let bytes = encode_mainframe_bytes(content);
        self.stor_binary(&path, &bytes)
    }

    fn list_transfer(&mut self, path: &str) -> Result<Vec<u8>, String> {
        send_cmd(&mut self.stream, "TYPE A")?;
        let _ = read_response(&mut self.stream)?;
        let cmd = if path.is_empty() {
            "LIST".to_string()
        } else {
            format!("LIST {path}")
        };
        self.data_transfer(&cmd)
    }

    fn retr_binary(&mut self, path: &str) -> Result<Vec<u8>, String> {
        send_cmd(&mut self.stream, "TYPE I")?;
        let _ = read_response(&mut self.stream)?;
        self.data_transfer(&format!("RETR {path}"))
    }

    fn stor_binary(&mut self, path: &str, payload: &[u8]) -> Result<(), String> {
        send_cmd(&mut self.stream, "TYPE I")?;
        let _ = read_response(&mut self.stream)?;
        send_cmd(&mut self.stream, "PASV")?;
        let pasv_resp = read_response(&mut self.stream)?;
        let data_addr = parse_pasv(&pasv_resp)?;

        send_cmd(&mut self.stream, &format!("STOR {path}"))?;
        let transfer_resp = read_response(&mut self.stream)?;
        if !transfer_resp.starts_with("125") && !transfer_resp.starts_with("150") {
            return Err(format!("FTP STOR rejected: {transfer_resp}"));
        }

        let mut data_stream =
            TcpStream::connect(data_addr).map_err(|e| format!("FTP data connect failed: {e}"))?;
        data_stream
            .write_all(payload)
            .map_err(|e| format!("FTP upload failed: {e}"))?;
        drop(data_stream);

        let complete = read_response(&mut self.stream)?;
        if !complete.starts_with("226") && !complete.starts_with("250") {
            return Err(format!("FTP upload incomplete: {complete}"));
        }
        Ok(())
    }

    fn data_transfer(&mut self, cmd: &str) -> Result<Vec<u8>, String> {
        send_cmd(&mut self.stream, "PASV")?;
        let pasv_resp = read_response(&mut self.stream)?;
        let data_addr = parse_pasv(&pasv_resp)?;

        send_cmd(&mut self.stream, cmd)?;
        let transfer_resp = read_response(&mut self.stream)?;
        if !transfer_resp.starts_with("125") && !transfer_resp.starts_with("150") {
            return Err(format!("FTP transfer rejected: {transfer_resp}"));
        }

        let mut data_stream =
            TcpStream::connect(data_addr).map_err(|e| format!("FTP data connect failed: {e}"))?;
        data_stream
            .set_read_timeout(Some(Duration::from_millis(30000)))
            .ok();

        let mut buf = Vec::new();
        data_stream
            .read_to_end(&mut buf)
            .map_err(|e| format!("FTP data read failed: {e}"))?;

        let complete = read_response(&mut self.stream)?;
        if !complete.starts_with("226") && !complete.starts_with("250") {
            return Err(format!("FTP transfer incomplete: {complete}"));
        }
        Ok(buf)
    }

    #[allow(dead_code)]
    pub fn user(&self) -> &str {
        &self.user
    }
}

impl Drop for MainframeFtp {
    fn drop(&mut self) {
        send_cmd(&mut self.stream, "QUIT").ok();
        read_response(&mut self.stream).ok();
    }
}

fn send_cmd(stream: &mut TcpStream, cmd: &str) -> Result<(), String> {
    let line = format!("{cmd}\r\n");
    stream
        .write_all(line.as_bytes())
        .map_err(|e| format!("FTP command failed: {e}"))
}

fn read_response(stream: &mut TcpStream) -> Result<String, String> {
    let mut out = String::new();
    let mut buf = [0u8; 1];
    loop {
        stream
            .read(&mut buf)
            .map_err(|e| format!("FTP response read failed: {e}"))?;
        let ch = buf[0] as char;
        if ch == '\n' {
            break;
        }
        if ch != '\r' {
            out.push(ch);
        }
    }
    Ok(out)
}

fn parse_pasv(resp: &str) -> Result<String, String> {
    let start = resp.find('(').ok_or("PASV response missing '('")? + 1;
    let end = resp.find(')').ok_or("PASV response missing ')'")?;
    let parts: Vec<u16> = resp[start..end]
        .split(',')
        .map(|s| {
            s.trim()
                .parse()
                .map_err(|_| format!("invalid PASV: {resp}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if parts.len() != 6 {
        return Err(format!("invalid PASV tuple: {resp}"));
    }
    let host = format!("{}.{}.{}.{}", parts[0], parts[1], parts[2], parts[3]);
    let port = (parts[4] << 8) | parts[5];
    Ok(format!("{host}:{port}"))
}

fn parse_catalog_listing(data: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(data);
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with("total") {
                return None;
            }
            line.split_whitespace()
                .last()
                .map(|s| s.trim_end_matches('/').to_uppercase())
        })
        .filter(|name| !name.is_empty())
        .collect()
}

fn decode_mainframe_bytes(bytes: &[u8]) -> String {
    if bytes.iter().all(|b| {
        *b == 0x40 || (*b >= 0x20 && *b <= 0x7E) || *b == b'\n' || *b == b'\r' || *b == 0x0C
    }) {
        return bytes
            .iter()
            .map(|b| if *b == 0x40 { ' ' } else { *b as char })
            .collect();
    }
    crate::ebcdic::cp037_to_utf8(bytes)
}

fn encode_mainframe_bytes(text: &str) -> Vec<u8> {
    if text.is_ascii() {
        text.bytes().collect()
    } else {
        crate::ebcdic::utf8_to_cp037(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_pasv_tuple() {
        let resp = "227 Entering Passive Mode (127,0,0,1,8,33)";
        assert_eq!(parse_pasv(resp).unwrap(), "127.0.0.1:2081");
    }

    #[test]
    fn parse_catalog_lines() {
        let sample = b"total 1\r\ndr-xr-xr-x 1 MVSCE MVSCE 1024 Jun 28 2026 HERC01.TEST.CNTL\r\n";
        let names = parse_catalog_listing(sample);
        assert_eq!(names, vec!["HERC01.TEST.CNTL"]);
    }
}
