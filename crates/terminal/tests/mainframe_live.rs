//! Live integration tests against a running Hercules/mainframe emulator.
//! Run with: RELIQ_LIVE_3270=1 cargo test -p reliq-terminal --test mainframe_live -- --ignored --nocapture

use reliq_terminal::handle_terminal_route;
use reliq_terminal::{MainframeConfig, MainframeFtp, get_config, set_mainframe_config};
use serde_json::json;

fn hercules_config() -> MainframeConfig {
    MainframeConfig {
        host: "127.0.0.1".into(),
        tn3270_port: 3270,
        ftp_port: 2121,
        user: "HERC01".into(),
        password: "CUL8TR".into(),
    }
}

fn require_live() -> bool {
    std::env::var("RELIQ_LIVE_3270").ok().as_deref() == Some("1")
}

#[test]
fn live_tn3270_connect_and_screen() {
    if !require_live() {
        return;
    }
    set_mainframe_config(hercules_config());

    let connect = handle_terminal_route(
        "connect",
        Some(json!({
            "host": "127.0.0.1",
            "port": 3270,
            "user": "HERC01",
            "password": "CUL8TR"
        })),
    )
    .expect("connect");

    assert_eq!(connect["status"], "connected");

    let screen = handle_terminal_route("screen", None).expect("screen");
    let lines: Vec<String> = screen["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();

    assert_eq!(lines.len(), 24);
    let joined = lines.join("\n");
    assert!(
        !joined.trim().is_empty(),
        "screen should not be blank: {joined}"
    );
    println!("TN3270 screen:\n{joined}");
}

#[test]
fn live_tn3270_aid_and_input() {
    if !require_live() {
        return;
    }
    set_mainframe_config(hercules_config());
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

    let before: Vec<String> = handle_terminal_route("screen", None).expect("screen")["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();

    let start = std::time::Instant::now();
    let _after_aid = handle_terminal_route("aid", Some(json!({ "text": "[ENTER]" }))).expect("aid");
    let aid_ms = start.elapsed();
    println!("AID HTTP-equivalent took {:?}", aid_ms);
    assert!(
        aid_ms.as_millis() < 500,
        "AID should return quickly (got {:?})",
        aid_ms
    );

    let mut polls = 0u32;
    let poll_start = std::time::Instant::now();
    loop {
        polls += 1;
        let screen = handle_terminal_route("screen", None).expect("screen");
        if screen["keyboard_locked"] == false {
            break;
        }
        if poll_start.elapsed().as_secs() > 30 {
            panic!("timed out waiting for host screen");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    println!(
        "Host screen after {} polls ({:?})",
        polls,
        poll_start.elapsed()
    );

    let after: Vec<String> = handle_terminal_route("screen", None).expect("screen")["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    println!("screen changed after AID: {}", before != after);

    let input = handle_terminal_route("input", Some(json!({ "text": "A" }))).expect("input");
    let lines: Vec<String> = input["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    assert_eq!(lines.len(), 24);
}

#[test]
fn live_tn3270_logon_input() {
    if !require_live() {
        return;
    }
    set_mainframe_config(hercules_config());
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

    let mut screen = handle_terminal_route("screen", None).expect("screen");
    let mut text: Vec<String> = screen["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();

    if !text.iter().any(|l| l.contains("Logon")) {
        for _ in 0..15 {
            let _ = handle_terminal_route("aid", Some(json!({ "text": "[ENTER]" })));
            for _ in 0..30 {
                screen = handle_terminal_route("screen", None).expect("screen");
                if screen["keyboard_locked"] == false {
                    text = screen["text"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect();
                    if text.iter().any(|l| l.contains("Logon")) {
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            if text.iter().any(|l| l.contains("Logon")) {
                break;
            }
        }
    }

    if !text.iter().any(|l| l.contains("Logon")) {
        panic!("never reached logon screen:\n{}", text.join("\n"));
    }

    println!("fields: {}", screen["input_fields"]);
    println!("cursor: {} {}", screen["cursor_row"], screen["cursor_col"]);
    assert_eq!(screen["cursor_row"], 23);

    let typed = handle_terminal_route("input", Some(json!({ "text": "HERC01" }))).expect("input");
    let typed_text: Vec<String> = typed["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    assert!(
        typed_text.iter().any(|l| l.contains("HERC01")),
        "HERC01 should appear: {:?}",
        typed_text
    );
}

#[test]
fn live_logon_screen_content() {
    if !require_live() {
        return;
    }
    set_mainframe_config(hercules_config());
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

    let screen = handle_terminal_route("screen", None).expect("screen");
    let lines: Vec<String> = screen["text"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();

    if !lines.iter().any(|l| l.contains("Logon")) {
        println!("not on logon screen, skipping");
        return;
    }

    for (i, line) in lines.iter().enumerate() {
        assert_eq!(
            line.chars().count(),
            80,
            "row {} len {}",
            i + 1,
            line.chars().count()
        );
    }
    println!("row1: {}", lines[0]);
    println!("row4: {}", lines[3]);
    println!("row19: {}", lines[18]);
    println!("row24: {}", lines[23]);
    assert!(
        lines[0].contains("Date") && lines[0].contains("02."),
        "row1: {}",
        lines[0]
    );
    assert!(
        lines[1].contains("Time") && lines[1].contains(":"),
        "row2: {}",
        lines[1]
    );
    assert!(
        lines[3].contains("|||") || lines[3].contains("___"),
        "row4 art: {}",
        lines[3]
    );
    assert!(
        lines.iter().any(|l| l.contains("pebble-beach")),
        "missing pebble-beach line"
    );
    assert!(lines[23].contains("TK5"), "row24: {}", lines[23]);
}

#[test]
fn live_ftp_list_datasets() {
    if !require_live() {
        return;
    }
    let cfg = hercules_config();
    set_mainframe_config(cfg.clone());
    let mut ftp = MainframeFtp::connect(&cfg).expect("ftp connect");
    let names = ftp.list_datasets("*").expect("list");
    println!("FTP datasets: {names:?}");
    assert!(!names.is_empty());
}

#[test]
fn default_config_matches_hercules() {
    let cfg = get_config();
    assert_eq!(cfg.tn3270_port, 3270);
    assert_eq!(cfg.ftp_port, 2121);
    assert_eq!(cfg.user, "HERC01");
}
