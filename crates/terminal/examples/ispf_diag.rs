//! Full ISPF Option ===> diagnostic — logon (with RECONNECT), dump fields, test Enter with "3".
use reliq_terminal::handle_terminal_route;
use reliq_terminal::{StallGuard, TsoLogon, poll_route_unlocked, require_live_3270};
use serde_json::json;

fn step(msg: &str) {
    eprintln!("[ispf_diag] {msg}");
}

fn fetch_screen() -> Result<serde_json::Value, String> {
    handle_terminal_route("screen", None)
}

fn poll(stall: &mut StallGuard, max: u32) -> serde_json::Value {
    poll_route_unlocked(fetch_screen, max, 150, stall).unwrap_or_else(|e| {
        eprintln!("[ispf_diag] FATAL: {e}");
        std::process::exit(1);
    })
}

fn aid(stall: &mut StallGuard, text: &str) -> serde_json::Value {
    step(&format!("AID {text}"));
    handle_terminal_route("aid", Some(json!({ "text": text }))).expect("aid");
    stall.reset();
    poll(stall, 40)
}

fn line(screen: &serde_json::Value, row: usize) -> String {
    screen["text"].as_array().unwrap()[row - 1]
        .as_str()
        .unwrap()
        .to_string()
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
    let mut poll_stall = StallGuard::new();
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

    poll(&mut poll_stall, 10);
    step("running TSO logon");
    handle_terminal_route(
        "logon",
        Some(json!({ "user": "HERC01", "password": "CUL8TR" })),
    )
    .expect("logon");

    let mut screen = poll(&mut poll_stall, 10);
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
    let mut menu_stall = StallGuard::new();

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
            screen = aid(&mut poll_stall, "[PF3]");
            invoked_ispf = false;
            menu_stall.reset();
            continue;
        }

        if !text.contains("ISPF")
            && !invoked_ispf
            && text.contains("SESSION ESTABLISHED")
            && text.matches("READY").count() <= 1
        {
            step("pressing Enter to invoke ISPF");
            screen = aid(&mut poll_stall, "[ENTER]");
            invoked_ispf = true;
            continue;
        }

        if TsoLogon::is_user_in_use(&text) {
            step("HERC01 in use — retry logon with RECONNECT");
            handle_terminal_route(
                "logon",
                Some(json!({ "user": "HERC01", "password": "CUL8TR" })),
            )
            .expect("reconnect logon");
            screen = poll(&mut poll_stall, 10);
            if screen_text(&screen).contains("SESSION ESTABLISHED") {
                screen = aid(&mut poll_stall, "[ENTER]");
            }
            menu_stall.reset();
            continue;
        }

        let reason = format!("ISPF menu attempt {attempt} | row2=|{row2}|");
        if menu_stall.check(&reason).is_err() {
            eprintln!("[ispf_diag] stuck reaching ISPF menu — dumping screen");
            for r in 1..=24 {
                let l = line(&screen, r);
                if !l.trim().is_empty() {
                    eprintln!("  row{r}: |{l}|");
                }
            }
            std::process::exit(1);
        }

        std::thread::sleep(std::time::Duration::from_millis(200));
        screen = poll(&mut poll_stall, 5);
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
        std::process::exit(1);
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
    screen = poll(&mut poll_stall, 40);
    println!("\nAfter Enter row1: |{}|", line(&screen, 1));
    println!("After Enter row2: |{}|", line(&screen, 2));

    let unidentified = screen_text(&screen).to_uppercase().contains("UNIDENTIFIED");
    println!("\nUNIDENTIFIED INPUT FIELD = {unidentified}");
    if unidentified {
        std::process::exit(1);
    }
}
