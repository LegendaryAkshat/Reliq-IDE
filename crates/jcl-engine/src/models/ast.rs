//! Strongly typed JCL AST node definitions.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::source::SourceSpan;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterNode {
    pub name: Option<String>,
    pub value: String,
    pub raw: String,
    pub span: SourceSpan,
    pub resolved_value: Option<String>,
    pub resolution_source: Option<String>,
    pub is_symbolic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentNode {
    pub text: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstreamDataNode {
    pub dd_name: String,
    pub lines: Vec<String>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DDNode {
    pub name: String,
    pub parameters: Vec<ParameterNode>,
    pub span: SourceSpan,
    pub concat_group: u32,
    pub instream: Option<InstreamDataNode>,
    pub dsn: Option<String>,
    pub disposition: Option<String>,
    pub is_dummy: bool,
    pub is_sysout: bool,
    pub is_temp: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecNode {
    pub name: String,
    pub parameters: Vec<ParameterNode>,
    pub span: SourceSpan,
    pub pgm: Option<String>,
    pub proc: Option<String>,
    pub proc_params: HashMap<String, String>,
    pub parm: Option<String>,
    pub region: Option<String>,
    pub cond: Option<String>,
    pub dds: Vec<DDNode>,
    pub expanded_from: Option<String>,
    pub is_proc_invocation: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepNode {
    pub name: String,
    pub exec_node: ExecNode,
    pub span: SourceSpan,
    pub original_proc: Option<String>,
    pub expanded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcNode {
    pub name: String,
    pub parameters: Vec<ParameterNode>,
    pub defaults: HashMap<String, String>,
    pub steps: Vec<StepNode>,
    pub span: SourceSpan,
    pub symbolics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlStatementNode {
    pub operation: String,
    pub parameters: Vec<ParameterNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobNode {
    pub name: String,
    pub parameters: Vec<ParameterNode>,
    pub span: SourceSpan,
    pub job_class: Option<String>,
    pub msgclass: Option<String>,
    pub msglevel: Option<String>,
    pub region: Option<String>,
    pub time_limit: Option<String>,
    pub notify: Option<String>,
    pub accounting: Option<String>,
    pub steps: Vec<StepNode>,
    pub procs: Vec<ProcNode>,
    pub jcllib: Vec<String>,
    pub set_vars: HashMap<String, String>,
    pub comments: Vec<CommentNode>,
    pub control_statements: Vec<ControlStatementNode>,
}

impl JobNode {
    pub fn new(name: impl Into<String>, parameters: Vec<ParameterNode>, span: SourceSpan) -> Self {
        Self {
            name: name.into(),
            parameters,
            span,
            job_class: None,
            msgclass: None,
            msglevel: None,
            region: None,
            time_limit: None,
            notify: None,
            accounting: None,
            steps: Vec::new(),
            procs: Vec::new(),
            jcllib: Vec::new(),
            set_vars: HashMap::new(),
            comments: Vec::new(),
            control_statements: Vec::new(),
        }
    }
}

impl ProcNode {
    pub fn new(name: impl Into<String>, parameters: Vec<ParameterNode>, span: SourceSpan) -> Self {
        Self {
            name: name.into(),
            parameters,
            defaults: HashMap::new(),
            steps: Vec::new(),
            span,
            symbolics: Vec::new(),
        }
    }
}

impl ExecNode {
    pub fn new(name: impl Into<String>, parameters: Vec<ParameterNode>, span: SourceSpan) -> Self {
        Self {
            name: name.into(),
            parameters,
            span,
            pgm: None,
            proc: None,
            proc_params: HashMap::new(),
            parm: None,
            region: None,
            cond: None,
            dds: Vec::new(),
            expanded_from: None,
            is_proc_invocation: false,
        }
    }
}

impl DDNode {
    pub fn new(name: impl Into<String>, parameters: Vec<ParameterNode>, span: SourceSpan) -> Self {
        Self {
            name: name.into(),
            parameters,
            span,
            concat_group: 0,
            instream: None,
            dsn: None,
            disposition: None,
            is_dummy: false,
            is_sysout: false,
            is_temp: false,
        }
    }
}
