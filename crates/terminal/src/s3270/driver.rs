use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::Duration;

/// Resolve bundled **s3270** binary (Tauri sidecar, workspace copy, env, or PATH).
pub fn resolve_s3270_binary() -> Result<PathBuf, String> {
    if let Ok(path) = std::env::var("RELIQ_S3270_BIN") {
        let p = PathBuf::from(&path);
        if p.is_file() {
            return Ok(p);
        }
        return Err(format!("RELIQ_S3270_BIN points to missing file: {path}"));
    }

    for path in bundled_search_paths() {
        if path.is_file() {
            return Ok(path);
        }
    }

    for name in ["s3270.exe", "s3270", "ws3270.exe", "ws3270"] {
        if let Ok(path) = which_simple(name) {
            return Ok(path);
        }
    }

    Err(
        "s3270 not found. Bundled binary missing — rebuild Reliq desktop or set RELIQ_S3270_BIN."
            .into(),
    )
}

fn bundled_search_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            paths.push(dir.join("s3270.exe"));
            paths.push(dir.join("s3270-x86_64-pc-windows-msvc.exe"));
            paths.push(dir.join("binaries").join("s3270-x86_64-pc-windows-msvc.exe"));
        }
    }

    let terminal_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if let Some(workspace) = terminal_dir.parent().and_then(|p| p.parent()) {
        paths.push(
            workspace
                .join("apps/desktop/src-tauri/binaries/s3270-x86_64-pc-windows-msvc.exe"),
        );
        paths.push(workspace.join("s3270 Suite/s3270.exe"));
    }

    paths
}

fn which_simple(name: &str) -> Result<PathBuf, String> {
    let paths = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&paths) {
        let full = dir.join(name);
        if full.is_file() {
            return Ok(full);
        }
    }
    Err(format!("{name} not on PATH"))
}

pub struct S3270Driver {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    pub last_command: String,
}

impl S3270Driver {
    pub fn spawn() -> Result<Self, String> {
        let bin = resolve_s3270_binary()?;
        let mut child = Command::new(&bin)
            .arg("-script")
            .arg("-model")
            .arg("3279-3")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("failed to spawn {}: {e}", bin.display()))?;

        let stdin = child.stdin.take().ok_or("s3270 stdin unavailable")?;
        let stdout = child
            .stdout
            .take()
            .ok_or("s3270 stdout unavailable")?;
        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            last_command: String::new(),
        })
    }

    pub fn execute(&mut self, command: &str) -> Result<Vec<String>, String> {
        self.last_command = command.to_string();
        writeln!(self.stdin, "{command}")
            .map_err(|e| format!("s3270 write failed: {e}"))?;
        self.stdin
            .flush()
            .map_err(|e| format!("s3270 flush failed: {e}"))?;

        let mut data = Vec::new();
        let mut saw_status = false;
        loop {
            let mut line = String::new();
            let n = self
                .stdout
                .read_line(&mut line)
                .map_err(|e| format!("s3270 read failed: {e}"))?;
            if n == 0 {
                return Err("s3270 process closed stdout".into());
            }
            let trimmed = line.trim_end_matches(['\r', '\n']).to_string();
            if trimmed.starts_with("data: ") {
                data.push(trimmed.replacen("data: ", "", 1));
                continue;
            }
            if !saw_status {
                saw_status = true;
                continue;
            }
            if trimmed.eq_ignore_ascii_case("ok") {
                return Ok(data);
            }
            if trimmed.starts_with("error") || trimmed.starts_with("Error") {
                return Err(format!("s3270 error: {trimmed}"));
            }
            if !trimmed.is_empty() {
                return Err(format!("s3270 unexpected response: {trimmed}"));
            }
        }
    }

    pub fn connect(&mut self, host: &str, port: u16) -> Result<(), String> {
        let addr = format!("{host}:{port}");
        self.execute(&format!("Connect({addr})"))?;
        let _ = self.execute("Wait(Connect,30)");
        self.wait_unlock(60)?;
        Ok(())
    }

    pub fn disconnect(&mut self) -> Result<(), String> {
        let _ = self.execute("Disconnect");
        Ok(())
    }

    pub fn wait_unlock(&mut self, secs: u32) -> Result<(), String> {
        let _ = self.execute(&format!("Wait(Unlock,{secs})"));
        Ok(())
    }

    pub fn ascii_screen(&mut self) -> Result<Vec<String>, String> {
        self.execute("Ascii()")
    }

    pub fn query_cursor(&mut self) -> Result<(usize, usize), String> {
        let rows = self.execute("Query(Cursor)")?;
        let parts: Vec<&str> = rows
            .first()
            .map(|s| s.split_whitespace().collect())
            .unwrap_or_default();
        if parts.len() >= 2 {
            let r: usize = parts[0].parse().unwrap_or(0);
            let c: usize = parts[1].parse().unwrap_or(0);
            return Ok((r + 1, c + 1));
        }
        Ok((1, 1))
    }

    pub fn query_keyboard_lock(&mut self) -> Result<bool, String> {
        let rows = self.execute("Query(KeyboardLock)")?;
        let v = rows.first().map(|s| s.as_str()).unwrap_or("0");
        Ok(v == "1" || v.eq_ignore_ascii_case("true"))
    }

    pub fn move_cursor(&mut self, row_1: usize, col_1: usize) -> Result<(), String> {
        let r = row_1.saturating_sub(1);
        let c = col_1.saturating_sub(1);
        self.execute(&format!("MoveCursor({r},{c})"))?;
        Ok(())
    }

    pub fn string_at(&mut self, text: &str) -> Result<(), String> {
        let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
        self.execute(&format!("String(\"{escaped}\")"))?;
        Ok(())
    }

    pub fn aid(&mut self, token: &str) -> Result<(), String> {
        let cmd = aid_to_script(token)?;
        self.execute(&cmd)?;
        Ok(())
    }

    pub fn tab(&mut self) -> Result<(), String> {
        self.execute("Tab")?;
        Ok(())
    }

    pub fn back_tab(&mut self) -> Result<(), String> {
        self.execute("BackTab")?;
        Ok(())
    }

    pub fn key(&mut self, name: &str) -> Result<(), String> {
        self.execute(name)?;
        Ok(())
    }
}

impl Drop for S3270Driver {
    fn drop(&mut self) {
        let _ = self.disconnect();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn aid_to_script(token: &str) -> Result<String, String> {
    let upper = token.to_uppercase();
    if upper.contains("[ENTER]") {
        return Ok("Enter".into());
    }
    if upper.contains("[CLEAR]") {
        return Ok("Clear".into());
    }
    for pf in 1..=24u8 {
        if upper.contains(&format!("[PF{pf}]")) {
            return Ok(format!("PF({pf})"));
        }
    }
    if upper.contains("[PA1]") {
        return Ok("PA(1)".into());
    }
    if upper.contains("[PA2]") {
        return Ok("PA(2)".into());
    }
    if upper.contains("[PA3]") {
        return Ok("PA(3)".into());
    }
    Err(format!("unknown AID token: {token}"))
}

pub fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_s3270_present_in_workspace() {
        let found = bundled_search_paths().iter().any(|p| p.is_file());
        assert!(
            found,
            "expected s3270 at apps/desktop/src-tauri/binaries/ or s3270 Suite/"
        );
    }
}
