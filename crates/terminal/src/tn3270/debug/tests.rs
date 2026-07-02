#[cfg(test)]
mod tests {
    use super::super::packet::PacketDecoder;
    use super::super::types::Direction;
    use super::super::validation::ValidationEngine;
    use crate::tn3270::protocol::build_read_modified;
    use crate::tn3270::screen::{Color3270, Screen3270};

    #[test]
    fn decodes_erase_write_with_sf() {
        let stream = [0xF5, 0xC0, 0x11, 0x40, 0x40, 0x1D, 0x60, 0xC8, 0xC9];
        let pkt = PacketDecoder::decode(&stream, Direction::Inbound);
        assert_eq!(pkt.packet_type, "Erase Write");
        assert!(!pkt.orders.is_empty());
        assert!(pkt.orders.iter().any(|o| o.name == "SF"));
    }

    #[test]
    fn decodes_read_modified_enter() {
        let mut screen = Screen3270::new();
        screen.set_field_attr(10, 0x40, Color3270::Default);
        screen.set_cursor(11);
        screen.type_char('X');
        let rm = build_read_modified(&screen, 0x7D);
        let pkt = PacketDecoder::decode(&rm, Direction::Outbound);
        assert_eq!(pkt.aid.as_deref(), Some("ENTER"));
        assert!(pkt.cursor_addr.is_some());
        assert!(!pkt.fields.is_empty());
    }

    #[test]
    fn validation_catches_cursor_not_in_input() {
        let screen = Screen3270::new();
        let report = ValidationEngine::validate_before_transmit(&screen, 0x7D);
        assert!(!report.valid);
        assert!(report.issues.iter().any(|i| i.code == "CURSOR_NOT_IN_INPUT"));
    }

    #[test]
    fn validation_passes_for_typed_field() {
        let mut screen = Screen3270::new();
        screen.set_field_attr(100, 0x40, Color3270::Default);
        screen.set_cursor(101);
        screen.type_char('3');
        let report = ValidationEngine::validate_before_transmit(&screen, 0x7D);
        assert!(report.valid, "issues: {:?}", report.issues);
    }
}
