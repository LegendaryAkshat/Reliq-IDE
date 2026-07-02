use reliq_terminal::tn3270::protocol::build_read_modified;
use reliq_terminal::Tn3270Client;

fn wait(client: &mut Tn3270Client, ms: u64) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    loop {
        let _ = client.poll();
        let _ = client.drain_inbound(50);
        if !client.screen.keyboard_locked {
            break;
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

fn main() {
    let mut client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    let _ = client.drain_inbound(400);
    client.handle_local_input("HERC01").unwrap();
    let pkt = build_read_modified(&client.screen, 0x7D);
    println!("outbound: {:02X?}", pkt);
    let n = client.raw_records.len();
    client.send_aid("[ENTER]").unwrap();
    wait(&mut client, 5000);
    let _ = client.drain_inbound(15000);
    for (i, rec) in client.raw_records.iter().enumerate().skip(n) {
        println!("inbound {i}: len={} first={:02X?}", rec.len(), rec.first());
    }
    let joined = client.screen.text_lines().join("\n");
    println!("has PASSWORD: {}", joined.to_uppercase().contains("PASSWORD"));
    println!("has IKT: {}", joined.contains("IKT00405I"));
    for (i, line) in client.screen.text_lines().iter().enumerate() {
        if line.trim().is_empty() && i > 3 && i < 20 {
            continue;
        }
        println!("{:02}: |{}|", i + 1, line);
    }
}
