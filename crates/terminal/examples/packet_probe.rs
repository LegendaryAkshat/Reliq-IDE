use reliq_terminal::tn3270::protocol::apply_write;
use reliq_terminal::require_live_3270;
use reliq_terminal::Tn3270Client;

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

fn screen_has_password(client: &Tn3270Client) -> bool {
    client.screen.text_lines().join("\n").to_uppercase().contains("PASSWORD")
}

fn screen_has_ikt(client: &Tn3270Client) -> bool {
    client.screen.text_lines().join("\n").contains("IKT00405I")
}

fn try_packet(label: &str, pkt: &[u8]) {
    let mut client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    let _ = client.drain_inbound(400);
    client.handle_local_input("HERC01").unwrap();
    eprintln!("=== {label} cursor={} pkt={}", client.screen.cursor_addr, hex(pkt));
    let n = client.raw_records.len();
    client.send_record_raw(pkt).expect("send");
    let _ = client.drain_inbound(3000);
    for rec in client.raw_records.iter().skip(n) {
        eprintln!("  in: {}", hex(rec));
    }
    eprintln!(
        "  PASSWORD={} IKT={} line1={}",
        screen_has_password(&client),
        screen_has_ikt(&client),
        client.screen.text_lines().first().map(|s| s.trim().to_string()).unwrap_or_default()
    );
}

fn main() {
    require_live_3270("packet_probe");
    // One session only — avoids hammering Hercules during packet experiments.
    try_packet("field_start", &[0x7D, 0x5B, 0x6B, 0x11, 0x5B, 0x6B, 0xC8, 0xC5, 0xD9, 0xC3, 0xF0, 0xF1]);
}
