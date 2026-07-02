use reliq_terminal::handle_terminal_route;
use reliq_terminal::require_live_3270;
use serde_json::json;
fn poll(max: u32) -> serde_json::Value {
    for _ in 0..max {
        let s = handle_terminal_route("screen", None).unwrap();
        if !s["keyboard_locked"].as_bool().unwrap_or(true) {
            return s;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    handle_terminal_route("screen", None).unwrap()
}

fn text(s: &serde_json::Value) -> String {
    s["text"].as_array().unwrap().iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join("\n")
}

fn main() {
    require_live_3270("logon_flow");
    let _ = handle_terminal_route("disconnect", None);    handle_terminal_route(
        "connect",
        Some(json!({"host":"127.0.0.1","port":3270,"user":"HERC01","password":"CUL8TR"})),
    )
    .unwrap();
    poll(20);
    handle_terminal_route(
        "logon",
        Some(json!({"user":"HERC01","password":"CUL8TR"})),
    )
    .unwrap();
    let s4 = poll(20);
    eprintln!("after logon:\n{}", text(&s4));
    eprintln!("has ISPF: {}", text(&s4).contains("ISPF"));
    eprintln!("has READY: {}", text(&s4).to_uppercase().contains("READY"));
}
