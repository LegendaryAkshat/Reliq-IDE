use reliq_terminal::handle_terminal_route;
use reliq_terminal::{poll_route_unlocked, require_live_3270, StallGuard};
use serde_json::json;

fn poll(stall: &mut StallGuard, max: u32) -> serde_json::Value {
    poll_route_unlocked(|| handle_terminal_route("screen", None), max, 100, stall).unwrap_or_else(
        |e| {
            eprintln!("[logon_flow] FATAL: {e}");
            std::process::exit(1);
        },
    )
}

fn text(s: &serde_json::Value) -> String {
    s["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn main() {
    require_live_3270("logon_flow");
    let mut stall = StallGuard::new();
    let _ = handle_terminal_route("disconnect", None);
    handle_terminal_route(
        "connect",
        Some(json!({"host":"127.0.0.1","port":3270,"user":"HERC01","password":"CUL8TR"})),
    )
    .unwrap();
    poll(&mut stall, 15);
    handle_terminal_route(
        "logon",
        Some(json!({"user":"HERC01","password":"CUL8TR"})),
    )
    .unwrap();
    let s4 = poll(&mut stall, 15);
    eprintln!("after logon:\n{}", text(&s4));
    eprintln!("has ISPF: {}", text(&s4).contains("ISPF"));
    eprintln!("has READY: {}", text(&s4).to_uppercase().contains("READY"));
}
