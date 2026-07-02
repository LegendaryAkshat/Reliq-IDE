use reliq_terminal::Tn3270Client;

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

fn main() {
    let mut client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    let _ = client.drain_inbound(400);
    for (i, rec) in client.raw_records.iter().enumerate() {
        if rec.first() == Some(&0xF3) {
            eprintln!("rec {i} WSF?: {}", hex(rec));
        }
    }
    client.handle_local_input("HERC01").unwrap();
    client.send_aid("[ENTER]").unwrap();
    let _ = client.drain_inbound(3000);
    for (i, rec) in client.raw_records.iter().enumerate() {
        if rec.first() == Some(&0xF3) {
            eprintln!("after enter rec {i} WSF?: {}", hex(rec));
        }
    }
}
