//! Full ISPF Option ===> diagnostic — logon (with RECONNECT), dump fields, test Enter with "3".
use reliq_terminal::handle_terminal_route;
use reliq_terminal::require_live_3270;
use reliq_terminal::TsoLogon;
use serde_json::json;

fn step(msg: &str) {
    eprintln!("[ispf_diag] {msg}");
}

fn poll(max: u32) -> serde_json::Value {
    for i in 0..max {
        let s = handle_terminal_route("screen", None).unwrap();
        if !s["keyboard_locked"].as_bool().unwrap_or(true) {
            return s;
        }
        if i > 0 && i % 20 == 0 {
            step("still waiting for host unlock…");
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    handle_terminal_route("screen", None).unwrap()
}

fn aid(text: &str) -> serde_json::Value {
    step(&format!("AID {text}"));
    handle_terminal_route("aid", Some(json!({ "text": text }))).expect("aid");
    poll(80)
}

fn line(screen: &serde_json::Value, row: usize) -> String {
    screen["text"].as_array().unwrap()[row - 1].as_str().unwrap().to_string()
}

fn screen_text(screen: &serde_json::Value) -> String {
    screen["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn main() {
    require_live_3270("ispf_diag");
    step("disconnecting any prior session");
    let _ = handle_terminal_route("disconnect", None);

    step("connecting to 127.0.0.1:3270");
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

    handle_terminal_route("debug/enable", None).ok();

    poll(5);
    step("running TSO logon");
    handle_terminal_route(
        "logon",
        Some(json!({ "user": "HERC01", "password": "CUL8TR" })),
    )
    .expect("logon");

    let mut screen = poll(5);
    let mut text = screen_text(&screen);
    println!(
        "After logon: {}",
        if text.contains("SESSION ESTABLISHED") {
            "SESSION ESTABLISHED"
        } else if text.contains("ISPF") {
            "ISPF"
        } else if text.contains("READY") {
            "READY"
        } else {
            "other"
        }
    );

    let mut invoked_ispf = false;

    for attempt in 0..6 {
        text = screen_text(&screen);
        let row1 = line(&screen, 1).to_uppercase();
        let row2 = line(&screen, 2);

        if row2.contains("Option") && row2.contains("===>") && !row1.contains("UNIDENTIFIED") {
            step("on ISPF primary menu");
            break;
        }

        if row1.contains("UNIDENTIFIED") {
            eprintln!("UNIDENTIFIED on attempt {attempt}, PF3...");
            screen = aid("[PF3]");
            invoked_ispf = false;
            continue;
        }

        if !text.contains("ISPF") && !invoked_ispf {
            if text.contains("SESSION ESTABLISHED") && text.matches("READY").count() <= 1 {
                step("pressing Enter to invoke ISPF");
                screen = aid("[ENTER]");
                invoked_ispf = true;
                continue;
            }
        }

        if TsoLogon::is_user_in_use(&text) {
            step("HERC01 in use — retry logon with RECONNECT");
            handle_terminal_route(
                "logon",
                Some(json!({ "user": "HERC01", "password": "CUL8TR" })),
            )
            .expect("reconnect logon");
            screen = poll(5);
            if screen_text(&screen).contains("SESSION ESTABLISHED") {
                screen = aid("[ENTER]");
            }
            continue;
        }

        std::thread::sleep(std::time::Duration::from_millis(200));
        screen = poll(3);
    }

    println!("\nRow2: |{}|", line(&screen, 2));
    if !line(&screen, 2).contains("Option") {
        eprintln!("Not on ISPF menu — aborting");
        for r in 1..=24 {
            let l = line(&screen, r);
            if !l.trim().is_empty() {
                eprintln!("  row{r}: |{l}|");
            }
        }
        return;
    }

    let dbg_screen = handle_terminal_route("debug/screen", None).unwrap();
    println!("\nAll fields on row 2 (Option ===>):");
    if let Some(fields) = dbg_screen["fields"].as_array() {
        for f in fields {
            if f["start_row"].as_u64() == Some(2) {
                println!(
                    "  start={} col={} end={} len={} prot={} mdt={} text='{}'",
                    f["start_addr"],
                    f["start_col"],
                    f["end_addr"],
                    f["length"],
                    f["protected"],
                    f["modified"],
                    f["text"].as_str().unwrap_or("").trim()
                );
            }
        }
    }

    step("send-fields option 3 + Enter");
    handle_terminal_route(
        "send-fields",
        Some(json!({
            "fields": [{ "row": 2, "col": 15, "value": "3" }],
            "aid": "[ENTER]",
            "cursor_row": 2,
            "cursor_col": 16
        })),
    )
    .expect("send-fields option 3");
    screen = poll(80);
    println!("\nAfter Enter row1: |{}|", line(&screen, 1));
    println!("After Enter row2: |{}|", line(&screen, 2));

    let unidentified = screen_text(&screen).to_uppercase().contains("UNIDENTIFIED");
    println!("\nUNIDENTIFIED INPUT FIELD = {unidentified}");
}
