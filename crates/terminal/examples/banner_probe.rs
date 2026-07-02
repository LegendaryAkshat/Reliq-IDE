use reliq_terminal::Tn3270Client;

fn dump(client: &Tn3270Client, label: &str) {
    let text = client.screen.text_lines().join("\n");
    let has_logon = text.contains("Logon") || text.to_uppercase().contains("LOGON ===>");
    println!("--- {label} logon_panel={has_logon} cursor={} fields={} ---",
        client.screen.cursor_addr, client.screen.input_fields().len());
    for (i, line) in client.screen.text_lines().iter().enumerate() {
        if line.trim().is_empty() { continue; }
        if line.contains("Logon") || line.contains("LOGON") || line.contains("TK5") || line.contains("===>") {
            println!("  row {}: |{}|", i + 1, line);
        }
    }
}

fn main() {
    let mut client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    dump(&client, "after connect");

    let _ = client.drain_inbound(2000);
    dump(&client, "after 2s drain");

    let _ = client.drain_inbound(5000);
    dump(&client, "after 7s drain");

    if !client.screen.text_lines().join("\n").contains("Logon") {
        println!("sending Enter to clear banner…");
        client.send_aid("[ENTER]").ok();
        let _ = client.drain_inbound(5000);
        dump(&client, "after Enter");
    }
}
