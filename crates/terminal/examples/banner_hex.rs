use reliq_terminal::Tn3270Client;

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

fn main() {
    let mut client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    let _ = client.drain_inbound(400);
    for (i, rec) in client.raw_records.iter().enumerate() {
        if rec.len() > 20 {
            eprintln!("rec {i} len={} tail ... {}", rec.len(), hex(&rec[rec.len().saturating_sub(80)..]));
        } else {
            eprintln!("rec {i}: {}", hex(rec));
        }
    }
    // find record containing Logon
    for rec in &client.raw_records {
        let s = String::from_utf8_lossy(rec);
        if s.contains("Logon") || rec.windows(5).any(|w| w == [0xD3, 0xD6, 0xC7, 0xD6, 0xD5]) {
            eprintln!("logon record: {}", hex(rec));
        }
    }
}
