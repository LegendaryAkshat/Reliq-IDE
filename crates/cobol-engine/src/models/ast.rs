use serde::{Deserialize, Serialize};

use super::source::SourceSpan;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyStatement {
    pub name: String,
    pub library: Option<String>,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacing: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallStatement {
    pub program: String,
    pub span: SourceSpan,
    #[serde(default)]
    pub using: Vec<String>,
    #[serde(default)]
    pub is_dynamic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecBlock {
    pub kind: String,
    pub span: SourceSpan,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default)]
    pub resources: Vec<String>,
    #[serde(default)]
    pub tables: Vec<String>,
    #[serde(default)]
    pub includes: Vec<String>,
    #[serde(default)]
    pub segments: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcb_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_area: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDefinition {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assign_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fd_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<SourceSpan>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IoOperation {
    pub operation: String,
    pub file_name: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformTarget {
    pub target: String,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thru: Option<String>,
    #[serde(default)]
    pub is_goto: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition88Node {
    pub name: String,
    pub values: Vec<String>,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_variable: Option<String>,
    #[serde(default)]
    pub thru_values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableNode {
    pub level: u8,
    pub name: String,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redefines: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurs: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurs_max: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurs_depending: Option<String>,
    #[serde(default)]
    pub indexed_by: Vec<String>,
    #[serde(default)]
    pub conditions: Vec<Condition88Node>,
    #[serde(default)]
    pub children: Vec<VariableNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveStatement {
    pub sources: Vec<String>,
    pub targets: Vec<String>,
    pub span: SourceSpan,
    #[serde(default)]
    pub is_corresponding: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComputeStatement {
    pub target: String,
    pub expression: String,
    pub operands: Vec<String>,
    pub span: SourceSpan,
    #[serde(default)]
    pub on_size_error: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArithmeticStatement {
    pub operation: String,
    pub operands: Vec<String>,
    pub targets: Vec<String>,
    pub span: SourceSpan,
    #[serde(default)]
    pub on_size_error: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IfStatement {
    pub condition: String,
    pub condition_variables: Vec<String>,
    pub span: SourceSpan,
    #[serde(default)]
    pub has_else: bool,
    #[serde(default)]
    pub line_end: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluateStatement {
    pub subject: String,
    pub subject_variables: Vec<String>,
    pub when_clauses: Vec<String>,
    pub span: SourceSpan,
    #[serde(default)]
    pub line_end: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoToStatement {
    pub target: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoopConstruct {
    pub loop_type: String,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thru: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    #[serde(default)]
    pub condition_variables: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub varying_variable: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub times_count: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorHandlerNode {
    pub handler_type: String,
    pub context: String,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handler_paragraph: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParagraphNode {
    pub name: String,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    #[serde(default)]
    pub performs: Vec<PerformTarget>,
    #[serde(default)]
    pub calls: Vec<CallStatement>,
    #[serde(default)]
    pub io_ops: Vec<IoOperation>,
    #[serde(default)]
    pub exec_blocks: Vec<ExecBlock>,
    #[serde(default)]
    pub moves: Vec<MoveStatement>,
    #[serde(default)]
    pub computes: Vec<ComputeStatement>,
    #[serde(default)]
    pub arithmetic: Vec<ArithmeticStatement>,
    #[serde(default)]
    pub if_statements: Vec<IfStatement>,
    #[serde(default)]
    pub evaluate_statements: Vec<EvaluateStatement>,
    #[serde(default)]
    pub gotos: Vec<GoToStatement>,
    #[serde(default)]
    pub loops: Vec<LoopConstruct>,
    #[serde(default)]
    pub error_handlers: Vec<ErrorHandlerNode>,
    #[serde(default)]
    pub line_end: usize,
    #[serde(default)]
    pub stop_run: bool,
    #[serde(default)]
    pub goback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionNode {
    pub name: String,
    pub span: SourceSpan,
    #[serde(default)]
    pub paragraphs: Vec<ParagraphNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramNode {
    pub program_id: String,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_type: Option<String>,
    #[serde(default)]
    pub copies: Vec<CopyStatement>,
    #[serde(default)]
    pub files: Vec<FileDefinition>,
    #[serde(default)]
    pub sections: Vec<SectionNode>,
    #[serde(default)]
    pub paragraphs: Vec<ParagraphNode>,
    #[serde(default)]
    pub calls: Vec<CallStatement>,
    #[serde(default)]
    pub exec_blocks: Vec<ExecBlock>,
    #[serde(default)]
    pub io_ops: Vec<IoOperation>,
    #[serde(default)]
    pub working_storage: Vec<VariableNode>,
    #[serde(default)]
    pub linkage_section: Vec<VariableNode>,
    #[serde(default)]
    pub local_storage: Vec<VariableNode>,
    #[serde(default)]
    pub file_section_vars: Vec<VariableNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopybookNode {
    pub name: String,
    pub span: SourceSpan,
    #[serde(default)]
    pub copies: Vec<CopyStatement>,
    #[serde(default)]
    pub is_copybook: bool,
}

#[derive(Debug, Clone)]
pub enum AstRoot {
    Program(ProgramNode),
    Copybook(CopybookNode),
}
