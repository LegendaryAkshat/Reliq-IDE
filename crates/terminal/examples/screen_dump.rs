use reliq_terminal::Tn3270Client;

fn main() {
    let mut client = Tn3270Client::connect("127.0.0.1", 3270).expect("connect");
    let _ = client.drain_inbound(400);
    let cursor0 = client.screen.cursor_addr;
    let (r0, c0) = client.screen.addr_to_row_col(cursor0);
    println!("cursor after connect: {cursor0} (row {r0} col {c0})");
    for row in 20..=24 {
        let rs = client.screen.row_col_to_addr(row, 1);
        let line: String = client.screen.chars[rs..rs + 80].iter().collect();
        if line.trim().is_empty() {
            continue;
        }
        println!("row {row}: |{line}|");
        for col in 1..=80 {
            let a = client.screen.row_col_to_addr(row, col);
            if client.screen.fa_plane[a] != 0 {
                println!("  FA at {row}:{col} addr={a} raw=0x{:02X}", client.screen.fa_plane[a]);
            }
        }
    }
    client.handle_local_input("HERC01").unwrap();
    let s = &client.screen;
    println!(
        "cursor after type: {} (row {} col {})",
        s.cursor_addr,
        s.addr_to_row_col(s.cursor_addr).0,
        s.addr_to_row_col(s.cursor_addr).1
    );
    println!("modified_fields: {:?}", s.modified_field_ranges());
}
