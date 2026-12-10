//! cargo test -p reliq-terminal --test ispf_flow_debug -- --ignored --nocapture

#![allow(unused_assignments)]
use reliq_terminal::handle_terminal_route;
use serde_json::json;

fn poll_screen(max: u32) -> serde_json::Value {
    for _ in 0..max {
        let s = handle_terminal_route("screen", None).expect("screen");
        if s["keyboard_locked"] == false {
            return s;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    handle_terminal_route("screen", None).expect("screen")
}

fn aid(text: &str) -> serde_json::Value {
    let r = handle_terminal_route("aid", Some(json!({ "text": text })));
    match &r {
        Ok(v) => eprintln!("aid {text} ok locked={}", v["keyboard_locked"]),
        Err(e) => eprintln!("aid {text} ERR: {e}"),
    }
    r.expect("aid");
    poll_screen(80)
}

fn input(text: &str) -> serde_json::Value {
    let v = handle_terminal_route("input", Some(json!({ "text": text }))).expect("input");
    eprintln!(
        "input {text:?} cursor={}:{} accept={} fields={}",
        v["cursor_row"], v["cursor_col"], v["can_accept_input"], v["input_fields"]
    );
    v
}

fn dump_row3(screen: &serde_json::Value) {
    let lines: Vec<String> = screen["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    eprintln!("row3: |{}|", lines[2]);
    if let Some(d) = screen.get("debug") {
        eprintln!("debug: {d}");
    }
}

fn require_live() -> bool {
    std::env::var("RELIQ_LIVE_3270").ok().as_deref() == Some("1")
}

#[test]
fn ispf_option_x_flow_via_api() {
    if !require_live() {
        return;
    }
    let _ = handle_terminal_route("disconnect", None);
    handle_terminal_route(
        "connect",
        Some(json!({
            "host": "127.0.0.1",
            "port": 3270,
            "user": "HERC01",
            "password": "CUL8TR"
        })),
    )
    .expect("connect");

    let mut screen = poll_screen(10);
    eprintln!("connected row23: {}", screen["text"][22]);

    input("HERC01");
    screen = aid("[ENTER]");
    eprintln!("after userid row23: {}", screen["text"][22]);

    input("CUL8TR");
    screen = aid("[ENTER]");
    eprintln!(
        "after password: {:?}",
        screen["text"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|l| l.as_str())
            .find(|l| !l.trim().is_empty())
    );

    input("ISP");
    screen = aid("[ENTER]");
    dump_row3(&screen);

    if !screen["text"].as_array().unwrap()[2]
        .as_str()
        .unwrap()
        .contains("Option")
    {
        eprintln!("SKIP: not on ISPF menu");
        return;
    }

    let _ = input("\t");
    screen = handle_terminal_route("screen", None).unwrap();
    input("X");
    screen = handle_terminal_route("screen", None).unwrap();
    dump_row3(&screen);
    screen = aid("[ENTER]");
    dump_row3(&screen);
    let row3 = screen["text"][2].as_str().unwrap();
    assert!(
        !row3.contains("UNIDENTIFIED"),
        "ISPF should accept option X, got: {row3}"
    );
}
