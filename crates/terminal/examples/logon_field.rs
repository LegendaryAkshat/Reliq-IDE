use reliq_terminal::Tn3270Client;

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

fn decode(b1: u8, b2: u8) -> usize {
    (((b1 & 0x3F) as usize) << 6) | ((b2 & 0x3F) as usize)
}

fn main() {
    let mut client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    let _ = client.drain_inbound(400);
    for rec in &client.raw_records {
        if let Some(pos) = rec.windows(5).position(|w| w == [0xD3, 0xD6, 0xC7, 0xD6, 0xD5]) {
            let start = pos.saturating_sub(30);
            let end = (pos + 80).min(rec.len());
            eprintln!("LOGON context: {}", hex(&rec[start..end]));
            // find nearest SBA before LOGON
            for i in (0..pos).rev() {
                if rec[i] == 0x11 && i + 2 < rec.len() {
                    let addr = decode(rec[i + 1], rec[i + 2]);
                    let (r, c) = (addr / 80 + 1, addr % 80 + 1);
                    eprintln!("  SBA before LOGON at offset {i}: addr={addr} row={r} col={c}");
                }
                if pos - i > 40 {
                    break;
                }
            }
            // find SF after logon marker
            for i in pos..end.saturating_sub(2) {
                if rec[i] == 0x1D {
                    eprintln!("  SF at offset {i}: fa=0x{:02X}", rec[i + 1]);
                }
                if rec[i] == 0x11 && i + 2 < rec.len() {
                    let addr = decode(rec[i + 1], rec[i + 2]);
                    let (r, c) = (addr / 80 + 1, addr % 80 + 1);
                    eprintln!("  SBA at offset {i}: addr={addr} row={r} col={c}");
                }
            }
        }
    }
}
