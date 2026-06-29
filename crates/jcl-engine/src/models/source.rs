//! Source location and normalization models.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSpan {
    pub source_file: String,
    pub line: usize,
    pub column: usize,
    pub original_text: String,
    pub normalized_text: String,
    pub member_name: String,
}

impl SourceSpan {
    pub fn new(
        source_file: impl Into<String>,
        line: usize,
        column: usize,
        original_text: impl Into<String>,
    ) -> Self {
        let original_text = original_text.into();
        Self {
            source_file: source_file.into(),
            line,
            column,
            original_text: original_text.clone(),
            normalized_text: original_text,
            member_name: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedLine {
    pub span: SourceSpan,
    /// comment | statement | instream_start | instream_data | instream_end
    pub kind: String,
    pub text: String,
    pub continuation_lines: Vec<usize>,
}
