use serde_json::{Value, json};

pub const ROWS: usize = 24;
pub const COLS: usize = 80;

#[derive(Debug, Clone)]
pub struct TerminalScreen {
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub keyboard_locked: bool,
}

impl Default for TerminalScreen {
    fn default() -> Self {
        Self {
            lines: vec![String::new(); ROWS],
            cursor_row: 1,
            cursor_col: 1,
            keyboard_locked: false,
        }
    }
}

impl TerminalScreen {
    pub fn from_ascii_lines(
        rows: Vec<String>,
        cursor_row: usize,
        cursor_col: usize,
        locked: bool,
    ) -> Self {
        let mut lines = rows;
        while lines.len() < ROWS {
            lines.push(String::new());
        }
        lines.truncate(ROWS);
        for line in &mut lines {
            if line.len() < COLS {
                line.push_str(&" ".repeat(COLS - line.len()));
            } else {
                line.truncate(COLS);
            }
        }
        Self {
            lines,
            cursor_row: cursor_row.clamp(1, ROWS),
            cursor_col: cursor_col.clamp(1, COLS),
            keyboard_locked: locked,
        }
    }

    pub fn text_lines(&self) -> Vec<String> {
        self.lines.clone()
    }

    pub fn ansi_lines(&self) -> Vec<String> {
        self.text_lines()
    }

    pub fn joined_text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn can_accept_input(&self) -> bool {
        !self.keyboard_locked
    }

    pub fn input_fields(&self) -> Vec<Value> {
        Vec::new()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "text": self.text_lines(),
            "ansi": self.ansi_lines(),
            "cursor_row": self.cursor_row,
            "cursor_col": self.cursor_col,
            "keyboard_locked": self.keyboard_locked,
            "can_accept_input": self.can_accept_input(),
            "size": [ROWS, COLS],
            "input_fields": self.input_fields(),
            "backend": "s3270",
        })
    }
}
