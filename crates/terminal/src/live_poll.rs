//! Fast-fail polling helpers for live localhost 3270 tests.

use serde_json::Value;

/// Exit after this many identical wait states (localhost should not stall).
pub const STALL_LIMIT: u8 = 3;

/// Tracks repeated wait reasons and fails fast on localhost.
#[derive(Debug, Default)]
pub struct StallGuard {
    last: Option<String>,
    count: u8,
}

impl StallGuard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Log the wait reason; return `Err` after [`STALL_LIMIT`] identical reasons.
    pub fn check(&mut self, reason: &str) -> Result<(), String> {
        if self.last.as_deref() == Some(reason) {
            self.count += 1;
        } else {
            self.last = Some(reason.to_string());
            self.count = 1;
        }
        eprintln!(
            "[poll] wait ({}/{STALL_LIMIT}) — {reason}",
            self.count
        );
        if self.count >= STALL_LIMIT {
            return Err(format!(
                "giving up after {STALL_LIMIT} identical waits on localhost: {reason}"
            ));
        }
        Ok(())
    }

    pub fn reset(&mut self) {
        self.last = None;
        self.count = 0;
    }
}

/// Build a compact stall key from a terminal screen JSON payload.
pub fn screen_stall_reason(screen: &Value) -> String {
    let locked = screen["keyboard_locked"].as_bool().unwrap_or(true);
    let cursor = format!(
        "cur={}/{}",
        screen["cursor_row"].as_u64().unwrap_or(0),
        screen["cursor_col"].as_u64().unwrap_or(0)
    );
    let cmd = screen
        .pointer("/debug/last_command")
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    let snippet = screen
        .get("text")
        .and_then(|t| t.as_array())
        .and_then(|lines| {
            lines
                .iter()
                .filter_map(|l| l.as_str())
                .map(str::trim)
                .find(|l| !l.is_empty())
        })
        .unwrap_or("(blank)");
    format!("locked={locked} {cursor} cmd={cmd} | {snippet}")
}

/// Dump screen + s3270 debug fields when a live test aborts.
pub fn dump_screen(screen: &Value, label: &str) {
    eprintln!("[poll] --- {label} ---");
    if let Some(debug) = screen.get("debug") {
        eprintln!("[poll] debug: {debug}");
    }
    eprintln!(
        "[poll] keyboard_locked={} cursor=({}, {})",
        screen["keyboard_locked"].as_bool().unwrap_or(true),
        screen["cursor_row"].as_u64().unwrap_or(0),
        screen["cursor_col"].as_u64().unwrap_or(0),
    );
    if let Some(lines) = screen["text"].as_array() {
        for (i, line) in lines.iter().enumerate() {
            let text = line.as_str().unwrap_or("").trim_end();
            if !text.trim().is_empty() {
                eprintln!("[poll] row{:02}: |{text}|", i + 1);
            }
        }
    }
    eprintln!("[poll] --- end {label} ---");
}

/// Poll `screen` route until unlocked or stall/iteration limit.
pub fn poll_route_unlocked(
    fetch: impl Fn() -> Result<Value, String>,
    max_iters: u32,
    sleep_ms: u64,
    stall: &mut StallGuard,
) -> Result<Value, String> {
    for i in 0..max_iters {
        let screen = fetch()?;
        if !screen["keyboard_locked"].as_bool().unwrap_or(true) {
            stall.reset();
            return Ok(screen);
        }
        let reason = screen_stall_reason(&screen);
        if let Err(msg) = stall.check(&reason) {
            dump_screen(&screen, "stall abort");
            return Err(msg);
        }
        if i + 1 == max_iters {
            dump_screen(&screen, "iteration limit");
            return Err(format!(
                "keyboard still locked after {max_iters} polls (~{}ms on localhost)",
                max_iters as u64 * sleep_ms
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(sleep_ms));
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::StallGuard;

    #[test]
    fn stall_guard_trips_on_third_repeat() {
        let mut g = StallGuard::new();
        assert!(g.check("same").is_ok());
        assert!(g.check("same").is_ok());
        assert!(g.check("same").is_err());
    }

    #[test]
    fn stall_guard_resets_on_different_reason() {
        let mut g = StallGuard::new();
        assert!(g.check("a").is_ok());
        assert!(g.check("a").is_ok());
        assert!(g.check("b").is_ok());
        assert!(g.check("b").is_ok());
    }
}
