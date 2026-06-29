use regex::Regex;
use std::sync::LazyLock;

use crate::models::ProgramNode;

static ABEND_PARA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(ABEND|ERROR|ERR|ABORT|FATAL|FAIL)").unwrap());

#[derive(Debug, Clone, Default)]
pub struct ErrorFlowGraph {
    pub abend_paragraphs: Vec<String>,
}

pub fn build_error_flow(program: &ProgramNode) -> ErrorFlowGraph {
    let mut efg = ErrorFlowGraph::default();

    for para in &program.paragraphs {
        if ABEND_PARA.is_match(&para.name) {
            efg.abend_paragraphs.push(para.name.clone());
        }
    }

    efg
}
