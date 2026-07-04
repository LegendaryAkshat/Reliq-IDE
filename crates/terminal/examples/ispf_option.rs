//! ISPF Option ===> Enter probe. Reach ISPF manually or via logon, then tests option "3".
use reliq_terminal::handle_terminal_route;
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

fn line3(s: &serde_json::Value) -> String {
    s["text"].as_array().unwrap()[2]
        .as_str()
        .unwrap()
        .to_string()
}

fn main() {
    let mut s = poll(5);
    if !line3(&s).contains("Option") {
        eprintln!("Not on ISPF menu — row3: {}", line3(&s));
        eprintln!("Connect and log on to ISPF first, or run ispf_flow_debug test.");
        return;
    }
    eprintln!("row3 before: |{}|", line3(&s));
    handle_terminal_route("cursor", Some(json!({"row": 3, "col": 58}))).unwrap();
    handle_terminal_route("input", Some(json!({"text": "\t"}))).ok();
    let _ = handle_terminal_route("screen", None).unwrap();
    handle_terminal_route("input", Some(json!({"text": "3"}))).unwrap();
    let before = handle_terminal_route("screen", None).unwrap();
    eprintln!(
        "cursor {}:{} accept={} fields={}",
        before["cursor_row"],
        before["cursor_col"],
        before["can_accept_input"],
        before["input_fields"]
    );
    s = handle_terminal_route("aid", Some(json!({"text": "[ENTER]"}))).unwrap();
    eprintln!("row3 after: |{}|", line3(&s));
    if let Some(d) = s.get("debug") {
        eprintln!("{d}");
    }
    poll(30);
    let s2 = handle_terminal_route("screen", None).unwrap();
    eprintln!("final row3: |{}|", line3(&s2));
    eprintln!(
        "UNIDENTIFIED={}",
        line3(&s2).to_uppercase().contains("UNIDENTIFIED")
    );
}
