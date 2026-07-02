use serde_json::json;

use super::types::{
    aid_name, hex_dump, now_iso, DecodedOrder, DecodedPacket, Direction,
};
use crate::tn3270::screen::{bit6, Color3270, FieldAttr, BUFFER_SIZE};

const CMD_WRITE: u8 = 0xF1;
const CMD_ERASE_WRITE: u8 = 0xF5;
const CMD_ERASE_WRITE_ALT: u8 = 0x0D;
const CMD_WRITE_ALT: u8 = 0x01;
const CMD_WSF: u8 = 0xF3;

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

fn decode_address(b1: u8, b2: u8) -> usize {
    (((b1 & 0x3F) as usize) << 6) | ((b2 & 0x3F) as usize)
}

fn cmd_and_payload(data: &[u8]) -> (Option<u8>, &[u8]) {
    if data.is_empty() {
        return (None, &[]);
    }
    if data[0] == 0xFF && data.len() > 1 {
        (Some(data[1]), &data[2..])
    } else {
        (Some(data[0]), &data[1..])
    }
}

fn packet_type_name(cmd: u8) -> &'static str {
    match cmd {
        CMD_WRITE => "Write",
        CMD_ERASE_WRITE => "Erase Write",
        CMD_ERASE_WRITE_ALT => "Erase Write Alternate",
        CMD_WRITE_ALT => "Write Alternate",
        CMD_WSF => "Write Structured Field",
        _ => "Unknown",
    }
}

fn order_name(byte: u8) -> &'static str {
    match byte {
        ORDER_SBA => "SBA",
        ORDER_SF => "SF",
        ORDER_SFE => "SFE",
        ORDER_MF => "MF",
        ORDER_SA => "SA",
        ORDER_IC => "IC",
        ORDER_PT => "PT",
        ORDER_GE => "GE",
        ORDER_RA => "RA",
        ORDER_EUA => "EUA",
        _ if byte >= 0x40 => "Display",
        _ => "Unknown",
    }
}

fn is_extended_attr_type(attr_type: u8) -> bool {
    matches!(attr_type, 0x41 | 0x42 | 0x43 | 0x45 | 0xC0)
}

fn highlight_name(val: u8) -> String {
    match val {
        0xF2 => "reverse".into(),
        0xF4 => "underscore".into(),
        0xF8 => "intensified".into(),
        other => format!("0x{other:02X}"),
    }
}

/// Decode host→terminal or terminal→host 3270 data stream without mutating screen state.
pub struct PacketDecoder;

impl PacketDecoder {
    pub fn decode(data: &[u8], direction: Direction) -> DecodedPacket {
        let timestamp = now_iso();
        let hex = hex_dump(data);
        let length = data.len();

        if data.is_empty() {
            return DecodedPacket {
                timestamp,
                direction,
                packet_type: "Empty".into(),
                hex_dump: hex,
                length,
                aid: None,
                cursor_addr: None,
                cursor_row: None,
                cursor_col: None,
                orders: vec![],
                fields: vec![],
                structured_fields: None,
                wcc: None,
            };
        }

        // Outbound Read Modified: first byte is AID
        if direction == Direction::Outbound && !data.is_empty() && data[0] >= 0x40 {
            return Self::decode_read_modified(data, direction, timestamp, hex, length);
        }

        let (cmd, payload) = cmd_and_payload(data);
        let Some(cmd) = cmd else {
            return DecodedPacket {
                timestamp,
                direction,
                packet_type: "Unknown".into(),
                hex_dump: hex,
                length,
                aid: None,
                cursor_addr: None,
                cursor_row: None,
                cursor_col: None,
                orders: vec![],
                fields: vec![],
                structured_fields: None,
                wcc: None,
            };
        };

        if cmd == CMD_WSF {
            return Self::decode_wsf(data, direction, timestamp, hex, length);
        }

        let wcc = payload.first().map(|w| format!("0x{w:02X}"));
        let after_wcc = if payload.is_empty() { payload } else { &payload[1..] };
        let orders = Self::decode_orders(after_wcc, 0);

        DecodedPacket {
            timestamp,
            direction,
            packet_type: packet_type_name(cmd).into(),
            hex_dump: hex,
            length,
            aid: None,
            cursor_addr: None,
            cursor_row: None,
            cursor_col: None,
            orders,
            fields: vec![],
            structured_fields: None,
            wcc,
        }
    }

    fn decode_read_modified(
        data: &[u8],
        direction: Direction,
        timestamp: String,
        hex: String,
        length: usize,
    ) -> DecodedPacket {
        let aid_byte = data[0];
        let aid = Some(aid_name(aid_byte));

        if (0x6B..=0x6F).contains(&aid_byte) {
            return DecodedPacket {
                timestamp,
                direction,
                packet_type: "Read Modified (PA)".into(),
                hex_dump: hex,
                length,
                aid,
                cursor_addr: None,
                cursor_row: None,
                cursor_col: None,
                orders: vec![],
                fields: vec![],
                structured_fields: None,
                wcc: None,
            };
        }

        let cursor_addr = if data.len() >= 3 {
            Some(decode_address(data[1], data[2]))
        } else {
            None
        };

        let mut orders = Vec::new();
        let mut fields = Vec::new();
        let mut off = 3usize;
        while off < data.len() {
            if data[off] == ORDER_SBA && off + 2 < data.len() {
                let start = decode_address(data[off + 1], data[off + 2]);
                orders.push(DecodedOrder {
                    name: "SBA".into(),
                    offset: off,
                    address: Some(start),
                    raw: format!(
                        "11 {:02X} {:02X}",
                        data[off + 1],
                        data[off + 2]
                    ),
                    attributes: None,
                });
                off += 3;
                let field_start = off;
                while off < data.len() && data[off] != ORDER_SBA {
                    off += 1;
                }
                let field_bytes = &data[field_start..off];
                let text: String = field_bytes
                    .iter()
                    .filter_map(|&b| {
                        crate::tn3270::ebcdic::cp037_to_utf8(&[b]).chars().next()
                    })
                    .collect();
                fields.push(super::types::DecodedField {
                    start_addr: start,
                    end_addr: start + field_bytes.len(),
                    length: field_bytes.len(),
                    protected: false,
                    numeric: false,
                    hidden: false,
                    modified: true,
                    color: "Default".into(),
                    highlight: "none".into(),
                    text,
                    start_row: start / 80 + 1,
                    start_col: start % 80 + 1,
                });
            } else {
                off += 1;
            }
        }

        DecodedPacket {
            timestamp,
            direction,
            packet_type: "Read Modified".into(),
            hex_dump: hex,
            length,
            aid,
            cursor_addr,
            cursor_row: cursor_addr.map(|a| a / 80 + 1),
            cursor_col: cursor_addr.map(|a| a % 80 + 1),
            orders,
            fields,
            structured_fields: None,
            wcc: None,
        }
    }

    fn decode_wsf(
        data: &[u8],
        direction: Direction,
        timestamp: String,
        hex: String,
        length: usize,
    ) -> DecodedPacket {
        let (_, payload) = cmd_and_payload(data);
        let mut sf_list = Vec::new();
        let mut off = 0usize;
        while off + 2 < payload.len() {
            let field_len = ((payload[off] as usize) << 8) | payload[off + 1] as usize;
            if field_len < 3 || off + field_len > payload.len() {
                break;
            }
            let sfid = payload[off + 2];
            let sf_data = &payload[off + 3..off + field_len];
            let kind = match sfid {
                0x01 => {
                    if sf_data.len() >= 2 && sf_data[0] == 0xFF && sf_data[1] == 0x02 {
                        "Read Partition Query"
                    } else {
                        "Read Partition"
                    }
                }
                0x81 => "Query Reply",
                _ => "Structured Field",
            };
            sf_list.push(json!({
                "sfid": format!("0x{sfid:02X}"),
                "length": field_len,
                "kind": kind,
                "hex": hex_dump(sf_data),
            }));
            if field_len == 0 {
                break;
            }
            off += field_len;
        }

        DecodedPacket {
            timestamp,
            direction,
            packet_type: "Write Structured Field".into(),
            hex_dump: hex,
            length,
            aid: None,
            cursor_addr: None,
            cursor_row: None,
            cursor_col: None,
            orders: vec![],
            fields: vec![],
            structured_fields: Some(json!(sf_list)),
            wcc: None,
        }
    }

    fn decode_orders(data: &[u8], base_offset: usize) -> Vec<DecodedOrder> {
        let mut orders = Vec::new();
        let mut off = 0usize;
        let mut addr: usize = 0;

        while off < data.len() {
            let byte = data[off];
            let abs_off = base_offset + off;

            if byte >= 0x40 {
                orders.push(DecodedOrder {
                    name: "Display".into(),
                    offset: abs_off,
                    address: Some(addr),
                    raw: format!("{byte:02X}"),
                    attributes: None,
                });
                addr += 1;
                off += 1;
                continue;
            }

            match byte {
                ORDER_SBA | ORDER_EUA => {
                    if off + 2 < data.len() {
                        addr = decode_address(data[off + 1], data[off + 2]);
                        orders.push(DecodedOrder {
                            name: order_name(byte).into(),
                            offset: abs_off,
                            address: Some(addr),
                            raw: format!("{byte:02X} {:02X} {:02X}", data[off + 1], data[off + 2]),
                            attributes: None,
                        });
                        off += 3;
                    } else {
                        break;
                    }
                }
                ORDER_SF => {
                    if off + 1 < data.len() {
                        let fa = data[off + 1];
                        let attr = FieldAttr::from_fa_byte(bit6(fa));
                        orders.push(DecodedOrder {
                            name: "SF".into(),
                            offset: abs_off,
                            address: Some(addr),
                            raw: format!("1D {fa:02X}"),
                            attributes: Some(json!({
                                "protected": attr.protected,
                                "numeric": attr.numeric,
                                "hidden": attr.hidden,
                                "intensified": attr.intensified,
                                "modified": attr.modified,
                            })),
                        });
                        addr += 1;
                        off += 2;
                    } else {
                        break;
                    }
                }
                ORDER_SFE | ORDER_MF => {
                    if off + 1 < data.len() {
                        let pair_count = data[off + 1] as usize;
                        let mut attrs = Vec::new();
                        for i in 0..pair_count {
                            let idx = off + 2 + i * 2;
                            if idx + 1 < data.len() {
                                let attr_type = data[idx];
                                let attr_val = data[idx + 1];
                                let name = match attr_type {
                                    0xC0 => "field_attribute",
                                    0x42 => "color",
                                    0x41 => "highlight",
                                    _ => "extended",
                                };
                                let val = if attr_type == 0x42 {
                                    format!("{:?}", Color3270::from_ebcdic(attr_val))
                                } else if attr_type == 0x41 {
                                    highlight_name(attr_val)
                                } else {
                                    format!("0x{attr_val:02X}")
                                };
                                attrs.push(json!({ "type": name, "value": val }));
                            }
                        }
                        let slice_end = (off + 2 + pair_count * 2).min(data.len());
                        orders.push(DecodedOrder {
                            name: order_name(byte).into(),
                            offset: abs_off,
                            address: Some(addr),
                            raw: hex_dump(&data[off..slice_end]),
                            attributes: Some(json!(attrs)),
                        });
                        off += 2 + pair_count * 2;
                        if byte == ORDER_SFE {
                            addr += 1;
                        }
                    } else {
                        break;
                    }
                }
                ORDER_SA => {
                    let start = off;
                    off += 1;
                    while off + 1 < data.len() && is_extended_attr_type(data[off]) {
                        off += 2;
                    }
                    orders.push(DecodedOrder {
                        name: "SA".into(),
                        offset: abs_off,
                        address: None,
                        raw: hex_dump(&data[start..off]),
                        attributes: None,
                    });
                }
                ORDER_IC => {
                    orders.push(DecodedOrder {
                        name: "IC".into(),
                        offset: abs_off,
                        address: Some(addr),
                        raw: "13".into(),
                        attributes: None,
                    });
                    off += 1;
                }
                ORDER_GE => {
                    if off + 1 < data.len() {
                        orders.push(DecodedOrder {
                            name: "GE".into(),
                            offset: abs_off,
                            address: Some(addr),
                            raw: format!("08 {:02X}", data[off + 1]),
                            attributes: None,
                        });
                        addr += 1;
                        off += 2;
                    } else {
                        break;
                    }
                }
                ORDER_RA => {
                    if off + 3 < data.len() {
                        let end = decode_address(data[off + 1], data[off + 2]);
                        orders.push(DecodedOrder {
                            name: "RA".into(),
                            offset: abs_off,
                            address: Some(addr),
                            raw: format!(
                                "3C {:02X} {:02X} {:02X}",
                                data[off + 1],
                                data[off + 2],
                                data[off + 3]
                            ),
                            attributes: Some(json!({ "end_addr": end, "char": format!("{:02X}", data[off + 3]) })),
                        });
                        while addr <= end && addr < BUFFER_SIZE {
                            addr += 1;
                        }
                        off += 4;
                    } else {
                        break;
                    }
                }
                ORDER_PT => {
                    orders.push(DecodedOrder {
                        name: "PT".into(),
                        offset: abs_off,
                        address: None,
                        raw: "05".into(),
                        attributes: None,
                    });
                    off += 1;
                }
                _ => {
                    orders.push(DecodedOrder {
                        name: order_name(byte).into(),
                        offset: abs_off,
                        address: None,
                        raw: format!("{byte:02X}"),
                        attributes: None,
                    });
                    off += 1;
                }
            }
        }
        orders
    }
}

/// High-level packet analysis utilities.
pub struct PacketAnalyzer;

impl PacketAnalyzer {
    pub fn diff_packets(a: &DecodedPacket, b: &DecodedPacket) -> serde_json::Value {
        json!({
            "type_changed": a.packet_type != b.packet_type,
            "length_delta": b.length as i64 - a.length as i64,
            "aid_from": a.aid,
            "aid_to": b.aid,
            "cursor_from": a.cursor_addr,
            "cursor_to": b.cursor_addr,
            "orders_from": a.orders.len(),
            "orders_to": b.orders.len(),
            "fields_from": a.fields.len(),
            "fields_to": b.fields.len(),
        })
    }
}
