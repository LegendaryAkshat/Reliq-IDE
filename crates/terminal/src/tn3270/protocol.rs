use super::ebcdic;
use super::screen::{bit6, Color3270, FieldAttr, Screen3270, BUFFER_SIZE};

const CMD_WRITE: u8 = 0xF1;
const CMD_ERASE_WRITE: u8 = 0xF5;
const CMD_ERASE_WRITE_ALT: u8 = 0x0D;
const CMD_WRITE_ALT: u8 = 0x01;

const ORDER_SF: u8 = 0x1D;
const ORDER_SBA: u8 = 0x11;
const ORDER_EUA: u8 = 0x12;
const ORDER_IC: u8 = 0x13;
const ORDER_PT: u8 = 0x05;
const ORDER_GE: u8 = 0x08;
const ORDER_SA: u8 = 0x28;
const ORDER_SFE: u8 = 0x29;
const ORDER_MF: u8 = 0x2C;
const ORDER_RA: u8 = 0x3C;
const ORDER_YALE: u8 = 0x2B;

fn decode_address(b1: u8, b2: u8) -> usize {
    (((b1 & 0x3F) as usize) << 6) | ((b2 & 0x3F) as usize)
}

fn encode_address(addr: usize) -> [u8; 2] {
    let a = addr.min(BUFFER_SIZE - 1);
    [(((a >> 6) & 0x3F) as u8) | 0x40, ((a & 0x3F) as u8) | 0x40]
}

fn ebcdic_char(byte: u8) -> char {
    ebcdic::cp037_to_utf8(&[byte]).chars().next().unwrap_or(' ')
}

fn is_extended_attr_type(attr_type: u8) -> bool {
    matches!(attr_type, 0x41 | 0x42 | 0x43 | 0x45 | 0xC0)
}

fn apply_extended_attr(attr: &mut FieldAttr, attr_type: u8, attr_val: u8) {
    match attr_type {
        0xC0 => *attr = FieldAttr::from_fa_byte(bit6(attr_val)),
        0x42 => attr.color = Color3270::from_ebcdic(attr_val),
        0x41 => {
            // Highlighting (IBM 3270E): F2=reverse, F4=underscore, F8=intensified
            if attr_val == 0xF8 || attr_val == 0xF2 {
                attr.intensified = true;
            }
        }
        _ => {}
    }
}

fn process_wcc(screen: &mut Screen3270, wcc: u8) {
    if wcc & 0x01 != 0 {
        screen.reset_mdt();
    }
    if wcc & 0x02 != 0 {
        screen.unlock_keyboard();
    }
}

fn skip_wcc(data: &[u8]) -> &[u8] {
    if data.is_empty() {
        data
    } else {
        &data[1..]
    }
}

/// Host→terminal 3270 data stream commands we understand (ignore telnet noise / status bytes).
fn is_host_screen_command(cmd: u8) -> bool {
    matches!(cmd, CMD_WRITE | CMD_ERASE_WRITE | CMD_ERASE_WRITE_ALT | CMD_WRITE_ALT)
}

pub fn apply_write(screen: &mut Screen3270, data: &[u8]) {
    if data.is_empty() {
        return;
    }

    let (cmd, payload) = if data[0] == 0xFF && data.len() > 1 {
        (data[1], &data[2..])
    } else {
        (data[0], &data[1..])
    };

    if !is_host_screen_command(cmd) {
        return;
    }

    match cmd {
        CMD_ERASE_WRITE | CMD_ERASE_WRITE_ALT => {
            let after_wcc = skip_wcc(payload);
            // Hercules error-recovery stub: SBA@1919 (5D 7F), SF, SBA@0, IC — not a real screen.
            if (after_wcc.len() == 8 || after_wcc.len() == 9)
                && after_wcc[0] == ORDER_SBA
                && after_wcc[1] == 0x5D
                && after_wcc[2] == 0x7F
                && after_wcc.iter().any(|&b| b == ORDER_IC)
            {
                return;
            }
            if !payload.is_empty() {
                process_wcc(screen, payload[0]);
            }
            screen.clear();
            parse_orders(screen, after_wcc);
            screen.snap_cursor_to_input_if_needed();
            screen.unlock_keyboard();
        }
        CMD_WRITE | CMD_WRITE_ALT => {
            if !payload.is_empty() {
                process_wcc(screen, payload[0]);
            }
            parse_orders(screen, skip_wcc(payload));
            screen.snap_cursor_to_input_if_needed();
            screen.unlock_keyboard();
        }
        _ => {}
    }
}

fn parse_orders(screen: &mut Screen3270, mut data: &[u8]) {
    let mut addr: usize = 0;
    let mut current_attr = FieldAttr::default();

    while !data.is_empty() {
        let byte = data[0];
        data = &data[1..];

        if byte >= 0x40 {
            write_display(screen, addr, ebcdic_char(byte), byte, &current_attr);
            addr += 1;
            continue;
        }

        match byte {
            ORDER_SBA => {
                if data.len() < 2 {
                    break;
                }
                addr = decode_address(data[0], data[1]);
                data = &data[2..];
            }
            ORDER_EUA => {
                if data.len() < 2 {
                    break;
                }
                addr = decode_address(data[0], data[1]);
                data = &data[2..];
            }
            ORDER_SF => {
                if data.is_empty() {
                    break;
                }
                current_attr = FieldAttr::from_fa_byte(bit6(data[0]));
                screen.set_field_attr(addr, data[0], current_attr.color);
                data = &data[1..];
                addr += 1;
            }
            ORDER_SFE => {
                if data.is_empty() {
                    break;
                }
                let pair_count = data[0] as usize;
                if pair_count == 0 || data.len() < 1 + pair_count * 2 {
                    break;
                }
                for i in 0..pair_count {
                    let attr_type = data[1 + i * 2];
                    let attr_val = data[2 + i * 2];
                    apply_extended_attr(&mut current_attr, attr_type, attr_val);
                }
                let raw = if pair_count > 0 && data[1] == 0xC0 {
                    data[2]
                } else {
                    0x40
                };
                screen.set_field_attr(addr, raw, current_attr.color);
                data = &data[1 + pair_count * 2..];
                addr += 1;
            }
            ORDER_MF => {
                if data.is_empty() {
                    break;
                }
                let pair_count = data[0] as usize;
                if data.len() < 1 + pair_count * 2 {
                    break;
                }
                for i in 0..pair_count {
                    let attr_type = data[1 + i * 2];
                    let attr_val = data[2 + i * 2];
                    apply_extended_attr(&mut current_attr, attr_type, attr_val);
                }
                if addr < BUFFER_SIZE && screen.fa_plane[addr] != 0 {
                    screen.set_field_attr(addr, screen.fa_plane[addr], current_attr.color);
                }
                data = &data[1 + pair_count * 2..];
            }
            ORDER_SA => {
                while data.len() >= 2 && is_extended_attr_type(data[0]) {
                    let attr_type = data[0];
                    let attr_val = data[1];
                    apply_extended_attr(&mut current_attr, attr_type, attr_val);
                    data = &data[2..];
                }
            }
            ORDER_IC => {
                screen.set_cursor_editable(addr);
            }
            ORDER_PT => {}
            ORDER_GE => {
                if data.is_empty() {
                    break;
                }
                let ch_byte = data[0];
                data = &data[1..];
                write_display(screen, addr, ebcdic_char(ch_byte), ch_byte, &current_attr);
                addr += 1;
            }
            ORDER_RA => {
                if data.len() < 3 {
                    break;
                }
                let end = decode_address(data[0], data[1]);
                let ch = ebcdic_char(data[2]);
                let ch_byte = data[2];
                data = &data[3..];
                while addr <= end && addr < BUFFER_SIZE {
                    write_display(screen, addr, ch, ch_byte, &current_attr);
                    addr += 1;
                }
            }
            ORDER_YALE => {
                if data.len() < 2 {
                    break;
                }
                data = &data[2..];
            }
            0x3F => {
                if !data.is_empty() {
                    data = &data[1..];
                }
            }
            0x00 | 0x01 | 0x02 | 0x03 | 0x04 | 0x06 | 0x07 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0E
            | 0x0F | 0x10 | 0x14 | 0x15 | 0x16 | 0x17 | 0x18 | 0x19 | 0x1A | 0x1B | 0x1C | 0x1E
            | 0x1F | 0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x25 | 0x26 | 0x27 | 0x2A | 0x2D | 0x2E
            | 0x2F | 0x30 | 0x31 | 0x32 | 0x33 | 0x34 | 0x35 | 0x36 | 0x37 | 0x38 | 0x39 | 0x3A
            | 0x3B | 0x3D | 0x3E => {}
            _ => {}
        }
    }
}

fn write_display(screen: &mut Screen3270, addr: usize, ch: char, ebcdic_byte: u8, attr: &FieldAttr) {
    if addr < BUFFER_SIZE {
        screen.write_display(addr, ch, ebcdic_byte, attr);
    }
}

fn is_system_message_field(text: &str) -> bool {
    let t = text.trim();
    t.starts_with("IKT")
        || t.starts_with("ISP")
        || t.contains("SESSION ESTABLISHED")
        || t.eq_ignore_ascii_case("READY")
        || t.starts_with("INVALID COMMAND")
}

/// Cursor address for Read Modified — tnz uses `curadd` as-is (no heuristics).
pub fn read_modified_cursor(screen: &Screen3270) -> usize {
    screen.cursor_addr.min(BUFFER_SIZE - 1)
}

/// Build inbound Read Modified reply (reference: tnz `send_aid`).
pub fn build_read_modified(screen: &Screen3270, aid: u8) -> Vec<u8> {
    if (0x6B..=0x6F).contains(&aid) {
        return vec![aid];
    }

    let mut out = vec![aid];
    out.extend_from_slice(&encode_address(read_modified_cursor(screen)));

    for (start, end) in screen.modified_field_ranges() {
        if start >= BUFFER_SIZE {
            continue;
        }
        let end = end.min(BUFFER_SIZE);
        let mut field_bytes: Vec<u8> = (start..end)
            .map(|addr| screen.ebcdic[addr])
            .collect();
        while matches!(field_bytes.last(), Some(0x40) | Some(0x00)) {
            field_bytes.pop();
        }
        if field_bytes.is_empty() {
            continue;
        }
        let cursor = screen.cursor_addr;
        let cursor_in_field = cursor >= start && cursor < end;
        let field_text: String = (start..end.min(BUFFER_SIZE))
            .map(|addr| screen.chars[addr])
            .collect();
        if is_system_message_field(&field_text) && !cursor_in_field {
            continue;
        }
        out.push(ORDER_SBA);
        out.extend_from_slice(&encode_address(start));
        for b in field_bytes {
            if b != 0 {
                out.push(b);
            }
        }
    }

    out
}

pub fn aid_for_pf(pf: u8) -> Option<u8> {
    match pf {
        1..=9 => Some(0xF0 + pf),
        10 => Some(0x7A),
        11 => Some(0x7B),
        12 => Some(0x7C),
        13..=21 => Some(0xC0 + (pf - 12)),
        22 => Some(0x4A),
        23 => Some(0x4B),
        24 => Some(0x4C),
        _ => None,
    }
}

/// True when `text` is an Attention Identifier (Enter, PF, PA, Clear) that transmits to the host.
pub fn is_aid_key(text: &str) -> bool {
    parse_aid_key(text).is_some()
}

pub fn parse_aid_key(text: &str) -> Option<u8> {
    let upper = text.to_uppercase();
    if upper.contains("[ENTER]") {
        return Some(0x7D);
    }
    if upper.contains("[CLEAR]") {
        return Some(0x6D);
    }
    if upper.contains("[PA1]") {
        return Some(0x6C);
    }
    if upper.contains("[PA2]") {
        return Some(0x6E);
    }
    if upper.contains("[PA3]") {
        return Some(0x6B);
    }
    for pf in 1..=24u8 {
        let token = format!("[PF{pf}]");
        if upper.contains(&token) {
            return aid_for_pf(pf);
        }
    }
    None
}

pub fn strip_aid_tokens(text: &str) -> String {
    let mut out = text.to_string();
    for token in [
        "[ENTER]", "[enter]", "[CLEAR]", "[clear]", "[PA1]", "[PA2]", "[PA3]",
    ] {
        out = out.replace(token, "");
    }
    for pf in 1..=24 {
        let token = format!("[PF{pf}]");
        out = out.replace(&token, "");
        out = out.replace(&token.to_lowercase(), "");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_address_roundtrip() {
        assert_eq!(decode_address(0x40, 0x40), 0);
        assert_eq!(encode_address(0), [0x40, 0x40]);
    }

    #[test]
    fn renders_ebcdic_erase_write() {
        let mut screen = Screen3270::new();
        let stream = [0xF5, 0xC0, 0x11, 0x40, 0x40, 0x1D, 0x60, 0xC8, 0xC9];
        apply_write(&mut screen, &stream);
        let line = &screen.text_lines()[0];
        assert!(line.contains("HI"), "got: {line:?}");
    }

    #[test]
    fn skips_wcc_before_orders() {
        let mut screen = Screen3270::new();
        let stream = [
            0xF5, 0xE6, 0x11, 0x40, 0x40, 0x1D, 0x60, 0xC8, 0x85, 0x99, 0x83, 0xA4, 0x93, 0x85,
            0xA2,
        ];
        apply_write(&mut screen, &stream);
        let lines = screen.text_lines();
        let line = lines[0].trim();
        assert!(
            line.starts_with("Hercules"),
            "expected Hercules, got: {line:?}"
        );
    }

    #[test]
    fn sa_color_pairs_not_leaked_as_display() {
        let mut screen = Screen3270::new();
        let stream = [0xF5, 0xC0, 0x11, 0x40, 0x40, 0x28, 0x41, 0xF4, 0xC1, 0x28, 0x41, 0xF5, 0xC2];
        apply_write(&mut screen, &stream);
        let lines = screen.text_lines();
        let line = lines[0].trim();
        assert_eq!(line, "AB", "got {line:?}");
        assert!(!line.contains('4'), "green attr 0xF4 leaked as digit");
        assert!(!line.contains('5'), "turquoise attr 0xF5 leaked as digit");
    }

    #[test]
    fn short_aid_is_single_byte() {
        assert_eq!(build_read_modified(&Screen3270::new(), 0x6D), vec![0x6D]);
    }

    #[test]
    fn read_modified_trims_trailing_spaces() {
        let mut screen = Screen3270::new();
        screen.set_field_attr(10, 0x41, Color3270::Default);
        screen.set_cursor(11);
        screen.type_char('X');
        screen.ebcdic[12] = 0x40;
        screen.ebcdic[13] = 0x40;
        let pkt = build_read_modified(&screen, 0x7D);
        assert!(pkt.len() < 12, "should not send trailing spaces: {pkt:?}");
        assert_eq!(pkt[0], 0x7D);
        assert!(pkt.contains(&0xE7), "X in EBCDIC");
    }

    #[test]
    fn ignores_non_screen_status_bytes() {
        let mut screen = Screen3270::new();
        screen.chars[0] = 'H';
        apply_write(&mut screen, &[0xF3, 0x00, 0x05, 0x01]);
        assert_eq!(screen.chars[0], 'H', "status bytes must not paint the screen");
    }

    #[test]
    fn read_modified_cursor_uses_last_typed_char_on_logon_field() {
        let mut screen = Screen3270::new();
        screen.set_field_attr(1770, 0x40, Color3270::Default);
        screen.set_field_attr(1899, 0xE8, Color3270::Default);
        screen.set_cursor(1771);
        for ch in "HERC01".chars() {
            screen.type_char(ch);
        }
        assert_eq!(screen.cursor_addr, 1777);
        let pkt = build_read_modified(&screen, 0x7D);
        let cursor = super::decode_address(pkt[1], pkt[2]);
        assert_eq!(cursor, 1777, "tnz uses curadd as-is for Read Modified");
    }

    #[test]
    fn read_modified_cursor_uses_position_after_char_in_two_char_field() {
        let mut screen = Screen3270::new();
        screen.set_field_attr(200, 0x40, Color3270::Default);
        screen.set_field_attr(203, 0xE8, Color3270::Default);
        screen.set_cursor(201);
        screen.type_char('3');
        assert_eq!(screen.cursor_addr, 202);
        let pkt = build_read_modified(&screen, 0x7D);
        let cursor = super::decode_address(pkt[1], pkt[2]);
        assert_eq!(cursor, 202, "ISPF-style short fields need post-type cursor");
        assert!(pkt.contains(&0xF3), "3 in EBCDIC");
    }

    #[test]
    fn read_modified_cursor_stays_inside_single_char_field() {
        let mut screen = Screen3270::new();
        screen.set_field_attr(100, 0x40, Color3270::Default);
        screen.set_field_attr(102, 0xE8, Color3270::Default);
        screen.set_cursor(101);
        screen.type_char('X');
        assert_eq!(screen.cursor_addr, 101);
        let pkt = build_read_modified(&screen, 0x7D);
        let cursor = super::decode_address(pkt[1], pkt[2]);
        assert_eq!(cursor, 101);
        assert!(pkt.contains(&0xE7), "X in EBCDIC");
    }

    #[test]
    fn enter_includes_cursor_and_mdt_fields() {
        let mut screen = Screen3270::new();
        screen.set_field_attr(10, 0x40, Color3270::Default);
        screen.set_cursor(11);
        screen.type_char('X');
        let pkt = build_read_modified(&screen, 0x7D);
        assert_eq!(pkt[0], 0x7D);
        assert!(pkt.windows(1).any(|w| w[0] == ORDER_SBA));
    }
}
