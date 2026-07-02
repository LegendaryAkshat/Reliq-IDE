//! Dumps raw TN3270 records from Hercules for parser debugging.

use reliq_terminal::Tn3270Client;

#[test]
#[ignore]
fn dump_first_records() {
    let client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    for (i, rec) in client.raw_records.iter().enumerate() {
        println!("record {i} ({} bytes):", rec.len());
        for chunk in rec.chunks(32) {
            let hex: String = chunk.iter().map(|b| format!("{b:02X} ")).collect();
            println!("  {hex}");
        }
        if i >= 0 {
            break;
        }
    }
    let lines = client.screen.text_lines();
    for (i, line) in lines.iter().enumerate() {
        if i < 5 || i >= 20 {
            println!("row {:02}: |{}|", i + 1, line);
        }
    }
}
