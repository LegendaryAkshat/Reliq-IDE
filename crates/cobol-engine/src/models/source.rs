use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSpan {
    pub source_file: String,
    pub line: usize,
    pub column: usize,
    pub original_text: String,
    #[serde(default)]
    pub normalized_text: String,
    #[serde(default)]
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

    pub fn with_member(mut self, member_name: impl Into<String>) -> Self {
        self.member_name = member_name.into();
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedLine {
    pub span: SourceSpan,
    pub kind: String,
    pub text: String,
    #[serde(default)]
    pub area_a: String,
    #[serde(default)]
    pub area_b: String,
    #[serde(default)]
    pub indicator: String,
    #[serde(default)]
    pub continuation_lines: Vec<usize>,
}
