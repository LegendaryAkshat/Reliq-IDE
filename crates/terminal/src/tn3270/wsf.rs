/// Write Structured Field (WSF) handling — Query Reply for TSO/VTAM logon.
const CMD_WSF: u8 = 0xF3;
const SF_READ_PARTITION: u8 = 0x01;
const SF_RP_QUERY: u8 = 0x02;

/// x3270/tn3270lib-compatible Query Reply (includes CGCSGID 02B90025 for Extended English).
const QUERY_REPLY: &[u8] = &[
    0x88, 0x00, 0x0e, 0x81, 0x80, 0x80, 0x81, 0x84, 0x85, 0x86, 0x87, 0x88, 0x95, 0xa1, 0xa6, 0x00,
    0x17, 0x81, 0x81, 0x01, 0x00, 0x00, 0x50, 0x00, 0x18, 0x01, 0x00, 0x0a, 0x02, 0xe5, 0x00, 0x02,
    0x00, 0x6f, 0x09, 0x0c, 0x07, 0x80, 0x00, 0x08, 0x81, 0x84, 0x00, 0x07, 0x80, 0x00, 0x00, 0x1b,
    0x81, 0x85, 0x82, 0x00, 0x09, 0x0c, 0x00, 0x00, 0x00, 0x00, 0x07, 0x00, 0x10, 0x00, 0x02, 0xb9,
    0x00, 0x25, 0x01, 0x10, 0xf1, 0x03, 0xc3, 0x01, 0x36, 0x00, 0x26, 0x81, 0x86, 0x00, 0x10, 0x00,
    0xf4, 0xf1, 0xf1, 0xf2, 0xf2, 0xf3, 0xf3, 0xf4, 0xf4, 0xf5, 0xf5, 0xf6, 0xf6, 0xf7, 0xf7, 0xf8,
    0xf8, 0xf9, 0xf9, 0xfa, 0xfa, 0xfb, 0xfb, 0xfc, 0xfc, 0xfd, 0xfd, 0xfe, 0xfe, 0xff, 0xff, 0xff,
    0xff, 0x00, 0x0f, 0x81, 0x87, 0x05, 0x00, 0xf0, 0xf1, 0xf1, 0xf2, 0xf2, 0xf4, 0xf4, 0xf8, 0xf8,
    0x00, 0x07, 0x81, 0x88, 0x00, 0x01, 0x02, 0x00, 0x0c, 0x81, 0x95, 0x00, 0x00, 0x10, 0x00, 0x10,
    0x00, 0x01, 0x01, 0x00, 0x12, 0x81, 0xa1, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06,
    0xa3, 0xf3, 0xf2, 0xf7, 0xf0, 0x00, 0x11, 0x81, 0xa6, 0x00, 0x00, 0x0b, 0x01, 0x00, 0x00, 0x50,
    0x00, 0x18, 0x00, 0x50, 0x00, 0x18, 0xff, 0xef,
];

fn cmd_byte(data: &[u8]) -> Option<u8> {
    if data.is_empty() {
        return None;
    }
    if data[0] == 0xFF && data.len() > 1 {
        Some(data[1])
    } else {
        Some(data[0])
    }
}

fn payload_after_cmd(data: &[u8]) -> &[u8] {
    if data.is_empty() {
        return &[];
    }
    if data[0] == 0xFF && data.len() > 1 {
        &data[2..]
    } else {
        &data[1..]
    }
}

/// If `data` is a host WSF Read-Partition Query, return the terminal Query Reply bytes.
pub fn wsf_query_reply(data: &[u8]) -> Option<Vec<u8>> {
    if cmd_byte(data)? != CMD_WSF {
        return None;
    }
    let mut off = 0usize;
    let payload = payload_after_cmd(data);
    while off + 2 < payload.len() {
        let field_len = ((payload[off] as usize) << 8) | payload[off + 1] as usize;
        if field_len < 3 || off + field_len > payload.len() {
            break;
        }
        let sfid = payload[off + 2];
        let sf_data = &payload[off + 3..off + field_len];
        if sfid == SF_READ_PARTITION
            && sf_data.len() >= 2
            && sf_data[0] == 0xFF
            && sf_data[1] == SF_RP_QUERY
        {
            return Some(QUERY_REPLY.to_vec());
        }
        if field_len == 0 {
            break;
        }
        off += field_len;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_read_partition_query() {
        let wsf = [0xF3, 0x00, 0x05, 0x01, 0xFF, 0x02];
        let reply = wsf_query_reply(&wsf).expect("query reply");
        assert_eq!(reply[0], 0x88);
        assert!(reply.windows(4).any(|w| w == [0x02, 0xb9, 0x00, 0x25]));
    }

    #[test]
    fn query_reply_matches_tn3270lib_reference() {
        let hex = concat!(
            "88000e81808081848586878895a1a60017818101000050001801000a0",
            "2e50002006f090c07800008818400078000001b81858200090c000000",
            "000700100002b900250110f103c3013600268186001000f4f1f1f2f2f",
            "3f3f4f4f5f5f6f6f7f7f8f8f9f9fafafbfbfcfcfdfdfefeffffffff00",
            "0f81870500f0f1f1f2f2f4f4f8f800078188000102000c81950000100",
            "010000101001281a1000000000000000006a3f3f2f7f0001181a6000",
            "00b01000050001800500018ffef"
        );
        let reference: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        assert_eq!(QUERY_REPLY.len(), reference.len(), "length mismatch");
        for (i, (a, b)) in QUERY_REPLY.iter().zip(reference.iter()).enumerate() {
            assert_eq!(a, b, "byte {i}: {:02X} vs {:02X}", a, b);
        }
    }
}
