#![allow(dead_code)]
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Shared mainframe connection configuration (TN3270 + FTP).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MainframeConfig {
    pub host: String,
    pub tn3270_port: u16,
    pub ftp_port: u16,
    pub user: String,
    pub password: String,
}

impl Default for MainframeConfig {
    fn default() -> Self {
        Self {
            host: env_or("RELIQ_MAINFRAME_HOST", "127.0.0.1"),
            tn3270_port: env_u16("RELIQ_MAINFRAME_TN3270_PORT", 3270),
            ftp_port: env_u16("RELIQ_MAINFRAME_FTP_PORT", 2121),
            user: env_or("RELIQ_MAINFRAME_USER", "HERC01"),
            password: env_or("RELIQ_MAINFRAME_PASSWORD", "CUL8TR"),
        }
    }
}

static CONFIG: OnceLock<RwLock<MainframeConfig>> = OnceLock::new();

fn config_lock() -> &'static RwLock<MainframeConfig> {
    CONFIG.get_or_init(|| RwLock::new(MainframeConfig::default()))
}

pub fn get_config() -> MainframeConfig {
    config_lock().read().map(|c| c.clone()).unwrap_or_default()
}

pub fn set_config(config: MainframeConfig) {
    if let Ok(mut guard) = config_lock().write() {
        *guard = config;
    }
}

pub fn update_from_connect(host: &str, port: u16, user: &str, password: Option<&str>) {
    let mut cfg = get_config();
    cfg.host = host.to_string();
    cfg.tn3270_port = port;
    cfg.user = user.to_string();
    if let Some(pw) = password {
        cfg.password = pw.to_string();
    }
    set_config(cfg);
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_u16(key: &str, default: u16) -> u16 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Quick TCP probe to verify FTP credentials before opening TN3270.
pub fn probe_ftp(config: &MainframeConfig) -> Result<(), String> {
    let addr = format!("{}:{}", config.host, config.ftp_port);
    let mut stream =
        TcpStream::connect(&addr).map_err(|e| format!("FTP probe connect failed ({addr}): {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_millis(5000)))
        .map_err(|e| e.to_string())?;

    let mut banner = vec![0u8; 512];
    let n = stream
        .read(&mut banner)
        .map_err(|e| format!("FTP banner read failed: {e}"))?;
    let greeting = String::from_utf8_lossy(&banner[..n]);
    if !greeting.starts_with("220") {
        return Err(format!("Unexpected FTP greeting: {}", greeting.trim()));
    }

    send_ftp_line(&mut stream, &format!("USER {}", config.user))?;
    let user_resp = read_ftp_line(&mut stream)?;
    if !user_resp.starts_with("331") && !user_resp.starts_with("230") {
        return Err(format!("FTP USER rejected: {user_resp}"));
    }

    if user_resp.starts_with("331") {
        send_ftp_line(&mut stream, &format!("PASS {}", config.password))?;
        let pass_resp = read_ftp_line(&mut stream)?;
        if !pass_resp.starts_with("230") {
            return Err(format!("FTP login failed: {pass_resp}"));
        }
    }

    send_ftp_line(&mut stream, "QUIT")?;
    Ok(())
}

fn send_ftp_line(stream: &mut TcpStream, line: &str) -> Result<(), String> {
    let cmd = format!("{line}\r\n");
    stream
        .write_all(cmd.as_bytes())
        .map_err(|e| format!("FTP send failed: {e}"))?;
    Ok(())
}

fn read_ftp_line(stream: &mut TcpStream) -> Result<String, String> {
    let mut buf = vec![0u8; 1];
    let mut line = String::new();
    loop {
        let n = stream
            .read(&mut buf)
            .map_err(|e| format!("FTP read failed: {e}"))?;
        if n == 0 {
            break;
        }
        let ch = buf[0] as char;
        if ch == '\n' {
            break;
        }
        if ch != '\r' {
            line.push(ch);
        }
    }
    Ok(line)
}
