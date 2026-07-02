use super::ebcdic;

pub const ROWS: usize = 24;
pub const COLS: usize = 80;
pub const BUFFER_SIZE: usize = ROWS * COLS;

/// Translate 6-bit field attribute to printable EBCDIC FA byte (IBM 3270 DS).
pub fn bit6(control: u8) -> u8 {
    let control_int = control & 0x3F;
    let cc11 = control_int | 0xC0;
    if control_int == 48 {
        return cc11;
    }
    let cc01 = control_int | 0x40;
    if control_int == 33 {
        return cc01;
    }
    if (control_int & 0x0F) > 0 && (control_int & 0x0F) < 10 {
        return cc11;
    }
    cc01
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Color3270 {
    #[default]
    Default,
    Blue,
    Red,
    Pink,
    Green,
    Turquoise,
    Yellow,
    White,
}

impl Color3270 {
    pub fn from_ebcdic(byte: u8) -> Self {
        match byte {
            0xF1 => Self::Blue,
            0xF2 => Self::Red,
            0xF3 => Self::Pink,
            0xF4 => Self::Green,
            0xF5 => Self::Turquoise,
            0xF6 => Self::Yellow,
            0xF7 => Self::White,
            _ => Self::Default,
        }
    }

    pub fn ansi_fg(self, intensified: bool) -> &'static str {
        match (self, intensified) {
            (Self::Default, false) => "\x1b[36m",
            (Self::Default, true) => "\x1b[96m",
            (Self::Blue, false) => "\x1b[34m",
            (Self::Blue, true) => "\x1b[94m",
            (Self::Red, false) => "\x1b[31m",
            (Self::Red, true) => "\x1b[91m",
            (Self::Pink, false) => "\x1b[35m",
            (Self::Pink, true) => "\x1b[95m",
            (Self::Green, false) => "\x1b[32m",
            (Self::Green, true) => "\x1b[92m",
            (Self::Turquoise, false) => "\x1b[36m",
            (Self::Turquoise, true) => "\x1b[96m",
            (Self::Yellow, false) => "\x1b[33m",
            (Self::Yellow, true) => "\x1b[93m",
            (Self::White, false) => "\x1b[37m",
            (Self::White, true) => "\x1b[97m",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldAttr {
    pub protected: bool,
    pub numeric: bool,
    pub hidden: bool,
    pub intensified: bool,
    pub modified: bool,
    pub color: Color3270,
}

impl Default for FieldAttr {
    fn default() -> Self {
        Self {
            protected: true,
            numeric: false,
            hidden: false,
            intensified: false,
            modified: false,
            color: Color3270::Turquoise,
        }
    }
}

impl FieldAttr {
    pub fn from_fa_byte(fa: u8) -> Self {
        let display = fa & 0x0C;
        Self {
            protected: fa & 0x20 != 0,
            numeric: fa & 0x10 != 0,
            hidden: display == 0x0C,
            intensified: display == 0x04,
            modified: fa & 0x01 != 0,
            color: Color3270::Default,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellStyle {
    pub fg: Color3270,
    pub intensified: bool,
    pub hidden: bool,
}

impl Default for CellStyle {
    fn default() -> Self {
        Self {
            fg: Color3270::Turquoise,
            intensified: false,
            hidden: false,
        }
    }
}

impl From<FieldAttr> for CellStyle {
    fn from(attr: FieldAttr) -> Self {
        Self {
            fg: if attr.color == Color3270::Default && !attr.intensified {
                Color3270::Turquoise
            } else {
                attr.color
            },
            intensified: attr.intensified,
            hidden: attr.hidden,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Screen3270 {
    pub chars: Vec<char>,
    /// Raw field-attribute bytes at field-start positions (0 elsewhere).
    pub fa_plane: Vec<u8>,
    pub ebcdic: Vec<u8>,
    pub attrs: Vec<FieldAttr>,
    pub styles: Vec<CellStyle>,
    pub cursor_addr: usize,
    pub keyboard_locked: bool,
}

impl Default for Screen3270 {
    fn default() -> Self {
        Self::new()
    }
}

impl Screen3270 {
    pub fn new() -> Self {
        Self {
            chars: vec![' '; BUFFER_SIZE],
            fa_plane: vec![0u8; BUFFER_SIZE],
            ebcdic: vec![0u8; BUFFER_SIZE],
            attrs: vec![FieldAttr::default(); BUFFER_SIZE],
            styles: vec![CellStyle::default(); BUFFER_SIZE],
            cursor_addr: 0,
            keyboard_locked: false,
        }
    }

    pub fn clear(&mut self) {
        self.chars.fill(' ');
        self.fa_plane.fill(0);
        self.ebcdic.fill(0);
        self.attrs.fill(FieldAttr::default());
        self.styles.fill(CellStyle::default());
    }

    pub fn reset_mdt(&mut self) {
        for fa in &mut self.fa_plane {
            if *fa != 0 {
                *fa = bit6(*fa & !1);
            }
        }
        for attr in &mut self.attrs {
            attr.modified = false;
        }
    }

    pub fn unlock_keyboard(&mut self) {
        self.keyboard_locked = false;
    }

    pub fn lock_keyboard(&mut self) {
        self.keyboard_locked = true;
    }

    pub fn set_field_attr(&mut self, addr: usize, raw_attr: u8, color: Color3270) {
        if addr >= BUFFER_SIZE {
            return;
        }
        let fa = bit6(raw_attr);
        self.fa_plane[addr] = fa;
        let mut attr = FieldAttr::from_fa_byte(fa);
        attr.color = color;
        self.attrs[addr] = attr;
        self.styles[addr] = CellStyle::from(attr);
    }

    pub fn write_display(&mut self, addr: usize, ch: char, ebcdic_byte: u8, attr: &FieldAttr) {
        if addr >= BUFFER_SIZE {
            return;
        }
        self.chars[addr] = ch;
        self.ebcdic[addr] = ebcdic_byte;
        self.attrs[addr] = *attr;
        self.styles[addr] = CellStyle::from(*attr);
    }

    pub fn governing_field(&self, addr: usize) -> Option<(usize, u8)> {
        if addr >= BUFFER_SIZE {
            return None;
        }
        for i in (0..=addr).rev() {
            let fa = self.fa_plane[i];
            if fa != 0 {
                return Some((i, fa));
            }
        }
        None
    }

    pub fn is_on_field_attr(&self, addr: usize) -> bool {
        addr < BUFFER_SIZE && self.fa_plane[addr] != 0
    }

    pub fn is_protected(&self, addr: usize) -> bool {
        if self.is_on_field_attr(addr) {
            return true;
        }
        self.governing_field(addr)
            .map(|(_, fa)| fa & 0x20 != 0)
            .unwrap_or(true)
    }

    pub fn field_data_end(&self, fa_addr: usize) -> usize {
        for i in (fa_addr + 1)..BUFFER_SIZE {
            if self.fa_plane[i] != 0 {
                return i;
            }
        }
        BUFFER_SIZE
    }

    pub fn addr_to_row_col(&self, addr: usize) -> (usize, usize) {
        (addr / COLS + 1, addr % COLS + 1)
    }

    pub fn row_col_to_addr(&self, row: usize, col: usize) -> usize {
        (row.saturating_sub(1)) * COLS + col.saturating_sub(1)
    }

    pub fn text_lines(&self) -> Vec<String> {
        (0..ROWS)
            .map(|row| {
                let start = row * COLS;
                self.chars[start..start + COLS].iter().collect()
            })
            .collect()
    }

    pub fn ansi_lines(&self) -> Vec<String> {
        (0..ROWS)
            .map(|row| {
                let start = row * COLS;
                let end = start + COLS;
                let mut line = String::new();
                let mut current_fg = Color3270::Default;
                let mut current_hi = false;
                for idx in start..end {
                    let style = self.styles[idx];
                    if style.hidden {
                        line.push(' ');
                        continue;
                    }
                    if style.fg != current_fg || style.intensified != current_hi {
                        line.push_str("\x1b[0m");
                        line.push_str(style.fg.ansi_fg(style.intensified));
                        current_fg = style.fg;
                        current_hi = style.intensified;
                    }
                    line.push(self.chars[idx]);
                }
                line.push_str("\x1b[0m");
                line
            })
            .collect()
    }

    pub fn type_char(&mut self, ch: char) {
        if self.keyboard_locked {
            return;
        }
        if !self.can_accept_input() {
            self.snap_cursor_to_input();
        }
        let ch = ch.to_ascii_uppercase();
        let addr = self.cursor_addr;
        if addr >= BUFFER_SIZE || self.is_protected(addr) {
            return;
        }
        let Some((fa_addr, fattr)) = self.governing_field(addr) else {
            return;
        };
        let attr = FieldAttr::from_fa_byte(fattr);
        if attr.numeric && !ch.is_ascii_digit() {
            return;
        }

        let bytes = ebcdic::utf8_to_cp037(&ch.to_string());
        let Some(&byte) = bytes.first() else {
            return;
        };

        self.chars[addr] = ch;
        self.ebcdic[addr] = byte;
        let attr = FieldAttr::from_fa_byte(fattr);
        self.attrs[addr] = attr;
        self.styles[addr] = CellStyle::from(attr);

        let mdt_fa = bit6(fattr | 1);
        self.fa_plane[fa_addr] = mdt_fa;
        self.attrs[fa_addr].modified = true;

        let field_end = self.field_data_end(fa_addr);
        if self.cursor_addr + 1 < field_end.min(BUFFER_SIZE) {
            self.cursor_addr += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor_addr == 0 {
            return;
        }
        let prev = self.cursor_addr - 1;
        if self.is_protected(prev) {
            return;
        }
        self.cursor_addr = prev;
        self.chars[prev] = ' ';
        self.ebcdic[prev] = 0;
    }

    pub fn tab_next_field(&mut self) {
        let start = self.cursor_addr.saturating_add(1);
        for offset in 0..BUFFER_SIZE {
            let idx = (start + offset) % BUFFER_SIZE;
            if self.fa_plane[idx] != 0 {
                let fa = self.fa_plane[idx];
                if fa & 0x20 == 0 {
                    self.cursor_addr = idx + 1;
                    return;
                }
            }
        }
        self.snap_cursor_to_input();
    }

    pub fn tab_prev_field(&mut self) {
        for idx in (0..self.cursor_addr).rev() {
            if self.fa_plane[idx] != 0 {
                let fa = self.fa_plane[idx];
                if fa & 0x20 == 0 {
                    self.cursor_addr = idx + 1;
                    return;
                }
            }
        }
    }

    pub fn cursor_left(&mut self) {
        if self.cursor_addr == 0 {
            return;
        }
        let mut addr = self.cursor_addr - 1;
        while addr > 0 && (self.is_on_field_attr(addr) || self.is_protected(addr)) {
            addr -= 1;
        }
        if !self.is_on_field_attr(addr) && !self.is_protected(addr) {
            self.cursor_addr = addr;
        }
    }

    pub fn cursor_right(&mut self) {
        if self.cursor_addr + 1 >= BUFFER_SIZE {
            return;
        }
        let mut addr = self.cursor_addr + 1;
        while addr + 1 < BUFFER_SIZE && (self.is_on_field_attr(addr) || self.is_protected(addr)) {
            addr += 1;
        }
        if !self.is_on_field_attr(addr) && !self.is_protected(addr) {
            self.cursor_addr = addr;
        }
    }

    pub fn cursor_up(&mut self) {
        if self.cursor_addr < COLS {
            return;
        }
        let addr = self.cursor_addr - COLS;
        if !self.is_on_field_attr(addr) && !self.is_protected(addr) {
            self.cursor_addr = addr;
        }
    }

    pub fn cursor_down(&mut self) {
        if self.cursor_addr + COLS >= BUFFER_SIZE {
            return;
        }
        let addr = self.cursor_addr + COLS;
        if !self.is_on_field_attr(addr) && !self.is_protected(addr) {
            self.cursor_addr = addr;
        }
    }

    pub fn set_cursor(&mut self, addr: usize) {
        if addr < BUFFER_SIZE {
            self.cursor_addr = addr;
        }
    }

    /// Place cursor on an editable cell (skip FA bytes and protected areas).
    pub fn set_cursor_editable(&mut self, mut addr: usize) {
        if addr >= BUFFER_SIZE {
            return;
        }
        if self.is_on_field_attr(addr) {
            addr = addr.saturating_add(1);
        }
        if addr < BUFFER_SIZE && !self.is_protected(addr) && self.governing_field(addr).is_some() {
            self.cursor_addr = addr;
            return;
        }
        self.snap_cursor_to_input();
    }

    /// Move cursor to the first unprotected input position on the screen.
    /// Prefers command lines (`===>`) used by ISPF, TSO, and logon panels.
    pub fn snap_cursor_to_input(&mut self) {
        for row in 0..ROWS {
            let row_start = row * COLS;
            let line: String = self.chars[row_start..row_start + COLS].iter().collect();
            if !line.contains("===>") {
                continue;
            }
            if let Some(marker) = line.find("===>") {
                let mut addr = row_start + marker + 4;
                while addr < row_start + COLS && addr < BUFFER_SIZE {
                    if self.is_on_field_attr(addr) {
                        addr += 1;
                        continue;
                    }
                    if !self.is_protected(addr) && self.governing_field(addr).is_some() {
                        self.cursor_addr = addr;
                        return;
                    }
                    addr += 1;
                }
            }
            for idx in row_start..row_start + COLS {
                let fa = self.fa_plane[idx];
                if fa != 0 && fa & 0x20 == 0 {
                    let pos = idx + 1;
                    if pos < BUFFER_SIZE && !self.is_on_field_attr(pos) {
                        self.cursor_addr = pos;
                        return;
                    }
                }
            }
        }
        for idx in 0..BUFFER_SIZE {
            let fa = self.fa_plane[idx];
            if fa != 0 && fa & 0x20 == 0 {
                let pos = idx + 1;
                if pos < BUFFER_SIZE && !self.is_on_field_attr(pos) {
                    self.cursor_addr = pos;
                    return;
                }
            }
        }
    }

    pub fn snap_cursor_to_input_if_needed(&mut self) {
        if !self.can_accept_input() {
            self.snap_cursor_to_input();
        }
    }

    pub fn can_accept_input(&self) -> bool {
        !self.keyboard_locked
            && self.cursor_addr < BUFFER_SIZE
            && !self.is_on_field_attr(self.cursor_addr)
            && !self.is_protected(self.cursor_addr)
            && self.governing_field(self.cursor_addr).is_some()
    }

    pub fn modified_field_ranges(&self) -> Vec<(usize, usize)> {
        let mut ranges = Vec::new();
        for fa_addr in 0..BUFFER_SIZE {
            let fa = self.fa_plane[fa_addr];
            if fa != 0 && fa & 1 != 0 {
                let start = fa_addr + 1;
                if start >= BUFFER_SIZE {
                    continue;
                }
                let end = self.field_data_end(fa_addr);
                ranges.push((start, end));
            }
        }
        ranges
    }

    pub fn input_fields(&self) -> Vec<serde_json::Value> {
        let mut fields = Vec::new();
        for fa_addr in 0..BUFFER_SIZE {
            let fa = self.fa_plane[fa_addr];
            if fa == 0 {
                continue;
            }
            let attr = FieldAttr::from_fa_byte(fa);
            if attr.protected {
                continue;
            }
            let start = fa_addr + 1;
            if start >= BUFFER_SIZE {
                continue;
            }
            let end = self.field_data_end(fa_addr);
            let value: String = (start..end).map(|i| self.chars[i]).collect();
            let (row, col) = self.addr_to_row_col(start);
            fields.push(serde_json::json!({
                "row": row,
                "col": col,
                "length": (end - start).max(1),
                "value": value.trim_end(),
                "hidden": attr.hidden,
            }));
        }
        fields
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit6_roundtrip_common() {
        assert_eq!(bit6(0x20), 0x60);
        assert_eq!(bit6(0x21), 0x61);
    }

    #[test]
    fn snap_cursor_to_logon_field() {
        let mut s = Screen3270::new();
        let fa_addr = s.row_col_to_addr(23, 11);
        s.set_field_attr(fa_addr, 0x40, Color3270::Default);
        s.set_cursor(0);
        s.snap_cursor_to_input();
        let (row, col) = s.addr_to_row_col(s.cursor_addr);
        assert_eq!(row, 23);
        assert_eq!(col, 12);
    }

    #[test]
    fn snap_cursor_prefers_command_line() {
        let mut s = Screen3270::new();
        let logon_fa = s.row_col_to_addr(23, 11);
        s.set_field_attr(logon_fa, 0x40, Color3270::Default);
        let option_fa = s.row_col_to_addr(3, 55);
        s.set_field_attr(option_fa, 0x40, Color3270::Default);
        let row3 = s.row_col_to_addr(3, 1);
        let marker = " ISPF primary option menu    Option  ===> ";
        for (i, ch) in marker.chars().enumerate() {
            if row3 + i < BUFFER_SIZE {
                s.chars[row3 + i] = ch;
            }
        }
        s.set_cursor(0);
        s.snap_cursor_to_input();
        let (row, col) = s.addr_to_row_col(s.cursor_addr);
        assert_eq!(row, 3);
        assert!(col > 40, "cursor should be in Option field area, got {row}:{col}");
    }

    #[test]
    fn ansi_lines_are_eighty_visible_columns() {
        let mut s = Screen3270::new();
        let stream = [0xF5, 0xC0, 0x11, 0x40, 0x40, 0x28, 0x42, 0xF4, 0xC1, 0x28, 0x42, 0xF5, 0xC2];
        super::super::protocol::apply_write(&mut s, &stream);
        for (i, line) in s.ansi_lines().iter().enumerate() {
            let visible: String = line
                .split('\x1b')
                .flat_map(|part| {
                    if let Some(rest) = part.strip_prefix('[') {
                        rest.find('m').map(|end| &rest[end + 1..])
                    } else {
                        Some(part)
                    }
                })
                .collect();
            assert_eq!(visible.len(), COLS, "row {} visible len", i + 1);
        }
    }

    #[test]
    fn ansi_lines_emit_color_codes() {
        let mut s = Screen3270::new();
        let stream = [0xF5, 0xC0, 0x11, 0x40, 0x40, 0x28, 0x42, 0xF4, 0xC1, 0x28, 0x42, 0xF5, 0xC2];
        super::super::protocol::apply_write(&mut s, &stream);
        let line = &s.ansi_lines()[0];
        assert!(line.contains("\x1b[32m"), "green SGR expected: {line:?}");
        assert!(line.contains("\x1b[36m"), "turquoise SGR expected: {line:?}");
    }
}
