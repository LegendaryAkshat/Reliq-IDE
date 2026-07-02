use super::inspectors::ScreenInspector;
use super::types::{now_iso, ScreenDiff, ScreenSnapshot, TextChange, FieldChange, MdtChange};
use crate::tn3270::screen::Screen3270;

const MAX_HISTORY: usize = 100;

/// Ring buffer of the last 100 screen snapshots.
pub struct ScreenHistory {
    snapshots: Vec<ScreenSnapshot>,
    next_index: usize,
}

impl ScreenHistory {
    pub fn new() -> Self {
        Self {
            snapshots: Vec::with_capacity(MAX_HISTORY),
            next_index: 0,
        }
    }

    pub fn push(&mut self, screen: &Screen3270) {
        let snap = ScreenInspector::snapshot(screen, self.next_index, now_iso());
        self.next_index += 1;
        if self.snapshots.len() >= MAX_HISTORY {
            self.snapshots.remove(0);
        }
        self.snapshots.push(snap);
    }

    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    pub fn latest(&self) -> Option<&ScreenSnapshot> {
        self.snapshots.last()
    }

    pub fn at(&self, index: usize) -> Option<&ScreenSnapshot> {
        self.snapshots.get(index)
    }

    pub fn all(&self) -> &[ScreenSnapshot] {
        &self.snapshots
    }

    pub fn diff_previous(&self) -> Option<ScreenDiff> {
        if self.snapshots.len() < 2 {
            return None;
        }
        let a = &self.snapshots[self.snapshots.len() - 2];
        let b = &self.snapshots[self.snapshots.len() - 1];
        Some(Self::diff_snapshots(a, b))
    }

    pub fn diff(&self, from: usize, to: usize) -> Option<ScreenDiff> {
        let a = self.snapshots.get(from)?;
        let b = self.snapshots.get(to)?;
        Some(Self::diff_snapshots(a, b))
    }

    fn diff_snapshots(a: &ScreenSnapshot, b: &ScreenSnapshot) -> ScreenDiff {
        let cursor_changed = a.cursor_addr != b.cursor_addr;
        let mut text_changes = Vec::new();
        for row in 0..24 {
            let line_a = a.text.get(row).map(|s| s.as_str()).unwrap_or("");
            let line_b = b.text.get(row).map(|s| s.as_str()).unwrap_or("");
            for col in 0..80 {
                let ca = line_a.chars().nth(col).unwrap_or(' ');
                let cb = line_b.chars().nth(col).unwrap_or(' ');
                if ca != cb {
                    let addr = row * 80 + col;
                    text_changes.push(TextChange {
                        addr,
                        row: row + 1,
                        col: col + 1,
                        from: ca.to_string(),
                        to: cb.to_string(),
                    });
                }
            }
        }

        let mut field_changes = Vec::new();
        let fields_a: std::collections::HashMap<usize, &super::types::DecodedField> =
            a.fields.iter().map(|f| (f.start_addr, f)).collect();
        let fields_b: std::collections::HashMap<usize, &super::types::DecodedField> =
            b.fields.iter().map(|f| (f.start_addr, f)).collect();

        for (addr, fa) in &fields_a {
            match fields_b.get(addr) {
                Some(fb) => {
                    if fa.text != fb.text {
                        field_changes.push(FieldChange {
                            start_addr: *addr,
                            kind: "text".into(),
                            from: Some(fa.text.clone()),
                            to: Some(fb.text.clone()),
                        });
                    }
                    if fa.modified != fb.modified {
                        field_changes.push(FieldChange {
                            start_addr: *addr,
                            kind: "mdt".into(),
                            from: Some(fa.modified.to_string()),
                            to: Some(fb.modified.to_string()),
                        });
                    }
                }
                None => {
                    field_changes.push(FieldChange {
                        start_addr: *addr,
                        kind: "removed".into(),
                        from: Some(fa.text.clone()),
                        to: None,
                    });
                }
            }
        }
        for (addr, fb) in &fields_b {
            if !fields_a.contains_key(addr) {
                field_changes.push(FieldChange {
                    start_addr: *addr,
                    kind: "added".into(),
                    from: None,
                    to: Some(fb.text.clone()),
                });
            }
        }

        let mut mdt_changes = Vec::new();
        for fa in &a.fields {
            if let Some(fb) = fields_b.get(&fa.start_addr) {
                if fa.modified != fb.modified {
                    mdt_changes.push(MdtChange {
                        fa_addr: fa.start_addr.saturating_sub(1),
                        from: fa.modified,
                        to: fb.modified,
                    });
                }
            }
        }

        ScreenDiff {
            cursor_changed,
            cursor_from: if cursor_changed {
                Some(a.cursor_addr)
            } else {
                None
            },
            cursor_to: if cursor_changed {
                Some(b.cursor_addr)
            } else {
                None
            },
            text_changes,
            field_changes,
            mdt_changes,
        }
    }
}

impl Default for ScreenHistory {
    fn default() -> Self {
        Self::new()
    }
}
