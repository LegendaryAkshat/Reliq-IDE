//! COBOL AST builder — regex-driven parser ported from Python `ast_builder.py`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::copy_catalog::CopyCatalog;
use crate::models::{
    ArithmeticStatement, AstRoot, CallStatement, ComputeStatement, Condition88Node, CopyStatement,
    CopybookNode, ErrorHandlerNode, EvaluateStatement, ExecBlock, FileDefinition, GoToStatement,
    IfStatement, IoOperation, LoopConstruct, MoveStatement, NormalizedLine, ParagraphNode,
    PerformTarget, ProgramNode, SectionNode, SourceSpan, VariableNode,
};
use crate::normalize::normalize_source;

macro_rules! re {
    ($pat:expr) => {{
        static R: LazyLock<Regex> = LazyLock::new(|| Regex::new($pat).unwrap());
        &*R
    }};
}

static PARA_EXCLUDED: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "END-IF",
        "END-EVALUATE",
        "END-PERFORM",
        "END-READ",
        "END-WRITE",
        "END-REWRITE",
        "END-DELETE",
        "END-COMPUTE",
        "END-ADD",
        "END-SUBTRACT",
        "END-MULTIPLY",
        "END-DIVIDE",
        "END-SEARCH",
        "END-CALL",
        "END-EXEC",
        "END-STRING",
        "END-UNSTRING",
        "END-SORT",
        "END-MERGE",
        "END-START",
        "END-RECEIVE",
        "END-RETURN",
        "END-SEND",
        "ELSE",
        "WHEN",
        "OTHER",
        "THEN",
        "NEXT",
        "SENTENCE",
        "GOBACK",
        "EXIT",
    ]
    .into_iter()
    .collect()
});

static COBOL_KWORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "AND",
        "OR",
        "NOT",
        "IS",
        "ARE",
        "EQUAL",
        "GREATER",
        "LESS",
        "THAN",
        "SPACES",
        "SPACE",
        "ZEROS",
        "ZEROES",
        "ZERO",
        "HIGH-VALUES",
        "HIGH-VALUE",
        "LOW-VALUES",
        "LOW-VALUE",
        "QUOTES",
        "QUOTE",
        "TRUE",
        "FALSE",
        "NUMERIC",
        "ALPHABETIC",
        "POSITIVE",
        "NEGATIVE",
        "WHEN",
        "UNTIL",
        "TIMES",
        "BY",
        "FROM",
        "INTO",
        "TO",
        "GIVING",
        "OF",
        "IN",
        "ON",
        "AT",
        "AFTER",
        "BEFORE",
        "END",
        "IF",
        "ELSE",
        "THEN",
        "PERFORM",
        "CALL",
        "MOVE",
        "COMPUTE",
        "ADD",
        "SUBTRACT",
        "MULTIPLY",
        "DIVIDE",
        "READ",
        "WRITE",
        "OPEN",
        "CLOSE",
        "STOP",
        "RUN",
        "GOBACK",
        "GO",
        "EXIT",
        "EVALUATE",
        "SEARCH",
        "SET",
        "SORT",
        "MERGE",
        "CORRESPONDING",
        "CORR",
        "ROUNDED",
        "REMAINDER",
        "VARYING",
        "FUNCTION",
        "REFERENCE",
        "CONTENT",
        "VALUE",
        "ALL",
    ]
    .into_iter()
    .collect()
});

fn extract_vars(text: &str) -> Vec<String> {
    re!(r"[A-Z][A-Z0-9-]{1,}")
        .find_iter(&text.to_uppercase())
        .map(|m| m.as_str().to_string())
        .filter(|t| !COBOL_KWORDS.contains(t.as_str()) && t.len() > 1)
        .collect()
}

fn split_items(text: &str) -> Vec<String> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .map(|s| s.trim().trim_end_matches('.').to_string())
        .filter(|it| !it.is_empty() && !matches!(it.as_str(), "BY" | "TO" | "FROM" | "GIVING"))
        .collect()
}

fn section_vars_mut<'a>(
    sec: usize,
    working_storage: &'a mut Vec<VariableNode>,
    linkage_section: &'a mut Vec<VariableNode>,
    local_storage: &'a mut Vec<VariableNode>,
    file_section_vars: &'a mut Vec<VariableNode>,
) -> &'a mut Vec<VariableNode> {
    match sec {
        0 => working_storage,
        1 => linkage_section,
        2 => local_storage,
        _ => file_section_vars,
    }
}

fn section_vars<'a>(
    sec: usize,
    working_storage: &'a [VariableNode],
    linkage_section: &'a [VariableNode],
    local_storage: &'a [VariableNode],
    file_section_vars: &'a [VariableNode],
) -> &'a [VariableNode] {
    match sec {
        0 => working_storage,
        1 => linkage_section,
        2 => local_storage,
        _ => file_section_vars,
    }
}

fn get_var_mut<'a>(
    sec: usize,
    path: &[usize],
    working_storage: &'a mut Vec<VariableNode>,
    linkage_section: &'a mut Vec<VariableNode>,
    local_storage: &'a mut Vec<VariableNode>,
    file_section_vars: &'a mut Vec<VariableNode>,
) -> Option<&'a mut VariableNode> {
    if path.is_empty() {
        return None;
    }
    let roots = section_vars_mut(
        sec,
        working_storage,
        linkage_section,
        local_storage,
        file_section_vars,
    );
    let mut node = roots.get_mut(path[0])?;
    for &idx in &path[1..] {
        node = node.children.get_mut(idx)?;
    }
    Some(node)
}

fn get_var<'a>(
    sec: usize,
    path: &[usize],
    working_storage: &'a [VariableNode],
    linkage_section: &'a [VariableNode],
    local_storage: &'a [VariableNode],
    file_section_vars: &'a [VariableNode],
) -> Option<&'a VariableNode> {
    if path.is_empty() {
        return None;
    }
    let roots = section_vars(
        sec,
        working_storage,
        linkage_section,
        local_storage,
        file_section_vars,
    );
    let mut node = roots.get(path[0])?;
    for &idx in &path[1..] {
        node = node.children.get(idx)?;
    }
    Some(node)
}

fn parse_exec_block(lines: &[String], kind: &str, span: SourceSpan) -> ExecBlock {
    let full = lines.join(" ");
    let upper = full.to_uppercase();
    let mut command = None;
    let mut resources = Vec::new();
    let mut tables = Vec::new();
    let mut includes = Vec::new();
    let mut segments = Vec::new();
    let mut pcb_name = None;
    let mut io_area = None;

    if kind == "CICS" {
        if let Some(m) = re!(r"(?i)\b(READ|WRITE|DELETE|SEND|RECEIVE|RETURN|START|REWRITE|LINK|XCTL|ENDBR|STARTBR|READNEXT|READPREV)\b").captures(&upper) {
            command = Some(m.get(1).unwrap().as_str().to_uppercase());
        }
        for cap in re!(r#"(?i)\b(?:FILE|DATASET|MAP|MAPSET|TRANSID|PROGRAM|QUEUE|SYSID)\s*\(\s*['"]?([A-Z0-9_-]+)"#).captures_iter(&full) {
            resources.push(cap.get(1).unwrap().as_str().to_uppercase());
        }
        resources.sort();
        resources.dedup();
    } else if kind == "SQL" {
        for cap in re!(r"(?i)\b(?:FROM|INTO|UPDATE|JOIN|TABLE)\s+([A-Z0-9_.]+)|\bDECLARE\s+([A-Z0-9_.]+)\s+TABLE|\bINSERT\s+INTO\s+([A-Z0-9_.]+)|\bUPDATE\s+([A-Z0-9_.]+)\s+SET").captures_iter(&full) {
            for g in cap.iter().skip(1).flatten() {
                tables.push(g.as_str().to_uppercase().replace('"', ""));
            }
        }
        for cap in re!(r"(?i)\bINCLUDE\s+([A-Z0-9_-]+)").captures_iter(&upper) {
            includes.push(cap.get(1).unwrap().as_str().to_uppercase());
        }
        for kw in [
            "SELECT", "INSERT", "UPDATE", "DELETE", "DECLARE", "INCLUDE", "MERGE", "FETCH",
        ] {
            if upper.contains(kw) {
                command = Some(kw.to_string());
                break;
            }
        }
        tables.sort();
        tables.dedup();
        includes.sort();
        includes.dedup();
    } else if kind == "DLI" {
        if let Some(m) =
            re!(r"(?i)\b(GN|GNP|GU|GHU|ISRT|REPL|DLET|CHKP|PCBCHK|ROLL|ROLLB)\b").captures(&upper)
        {
            command = Some(m.get(1).unwrap().as_str().to_uppercase());
        }
        if let Some(m) = re!(r"(?i)\bUSING\s+([A-Z0-9_-]+)").captures(&full) {
            pcb_name = Some(m.get(1).unwrap().as_str().to_uppercase());
        }
        if let Some(m) = re!(r"(?i)\bSEGM(?:ENT)?\s*\(\s*([A-Z0-9_-]+)\s*\)").captures(&full) {
            segments.push(m.get(1).unwrap().as_str().to_uppercase());
        }
        if let Some(m) = re!(r"(?i)\bIO\s*(?:AREA\s+IS\s+)?([A-Z0-9_-]+)").captures(&full) {
            io_area = Some(m.get(1).unwrap().as_str().to_uppercase());
        }
    }

    ExecBlock {
        kind: kind.to_string(),
        span,
        text: full,
        command,
        resources,
        tables,
        includes,
        segments,
        pcb_name,
        io_area,
    }
}

fn apply_var_clauses(var: &mut VariableNode, clause_text: &str) {
    let upper = clause_text.to_uppercase();
    if var.pic.is_none()
        && let Some(m) = re!(r"(?i)\bPIC(?:TURE)?\s+(?:IS\s+)?([^\s.]+(?:\([^)]+\))?[^\s.]*)")
            .captures(clause_text)
        {
            var.pic = Some(m.get(1).unwrap().as_str().to_string());
        }
    if var.value.is_none()
        && let Some(m) = re!(r"(?i)\bVALUE\s+(?:IS\s+)?(.+?)\.?\s*$").captures(clause_text) {
            var.value = Some(
                m.get(1)
                    .unwrap()
                    .as_str()
                    .trim()
                    .trim_matches(['\'', '"'])
                    .to_string(),
            );
        }
    if var.redefines.is_none()
        && let Some(m) = re!(r"(?i)\bREDEFINES\s+([A-Z0-9_-]+)").captures(&upper) {
            var.redefines = Some(m.get(1).unwrap().as_str().to_uppercase());
        }
    if var.occurs.is_none()
        && let Some(m) = re!(r"(?i)\bOCCURS\s+(\d+)(?:\s+TO\s+(\d+))?\s+TIMES?").captures(&upper) {
            var.occurs = m.get(1).and_then(|g| g.as_str().parse().ok());
            var.occurs_max = m.get(2).and_then(|g| g.as_str().parse().ok());
        }
    if var.occurs_depending.is_none()
        && let Some(m) = re!(r"(?i)\bDEPENDING\s+ON\s+([A-Z0-9_-]+)").captures(&upper) {
            var.occurs_depending = Some(m.get(1).unwrap().as_str().to_uppercase());
        }
    if var.indexed_by.is_empty()
        && let Some(m) = re!(r"(?i)\bINDEXED\s+BY\s+([A-Z0-9_,\s-]+?)\.?\s*$").captures(&upper) {
            var.indexed_by = m
                .get(1)
                .unwrap()
                .as_str()
                .split(|c: char| c == ',' || c.is_whitespace())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    if var.usage.is_none()
        && let Some(m) = re!(r"(?i)\bUSAGE\s+(?:IS\s+)?([A-Z0-9-]+)").captures(&upper) {
            var.usage = Some(m.get(1).unwrap().as_str().to_uppercase());
        }
}

fn infer_program_type(program: &ProgramNode) -> Option<String> {
    let mut has_cics = false;
    let mut has_sql = false;
    let mut has_dli = false;

    for e in program
        .exec_blocks
        .iter()
        .chain(program.paragraphs.iter().flat_map(|p| &p.exec_blocks))
    {
        has_cics |= e.kind == "CICS";
        has_sql |= e.kind == "SQL";
        has_dli |= e.kind == "DLI";
    }

    if has_dli {
        return Some("IMS".to_string());
    }
    if has_cics && has_sql {
        return Some("CICS+DB2".to_string());
    }
    if has_cics {
        return Some("CICS".to_string());
    }
    if has_sql {
        return Some("DB2".to_string());
    }
    if !program.files.is_empty() {
        return Some("BATCH".to_string());
    }
    None
}

/// Walk normalized lines into a typed AST.
pub fn build_ast_from_normalized(
    lines: &[NormalizedLine],
    source_file: &str,
    member_name: &str,
    is_copybook: bool,
) -> AstRoot {
    let mut program_id = if member_name.is_empty() {
        "UNKNOWN".to_string()
    } else {
        member_name.to_uppercase()
    };
    let mut author: Option<String> = None;
    let mut copies: Vec<CopyStatement> = Vec::new();
    let mut files: Vec<FileDefinition> = Vec::new();
    let mut sections: Vec<SectionNode> = Vec::new();
    let mut paragraphs: Vec<ParagraphNode> = Vec::new();
    let mut current_section: Option<SectionNode> = None;
    let mut current_para: Option<ParagraphNode> = None;
    let mut current_division: Option<String> = None;
    let mut current_data_section: Option<String> = None;
    let mut pending_file: Option<usize> = None;
    let mut exec_buffer: Vec<String> = Vec::new();
    let mut exec_kind: Option<String> = None;
    let mut exec_span: Option<SourceSpan> = None;
    let mut program_exec_blocks: Vec<ExecBlock> = Vec::new();
    let mut pending_program_id = false;

    let mut working_storage: Vec<VariableNode> = Vec::new();
    let mut linkage_section: Vec<VariableNode> = Vec::new();
    let mut local_storage: Vec<VariableNode> = Vec::new();
    let mut file_section_vars: Vec<VariableNode> = Vec::new();
    let mut pending_var: Option<(usize, Vec<usize>)> = None;
    let mut last_non88_var: Option<(usize, Vec<usize>)> = None;
    let mut var_stack: Vec<(usize, Vec<usize>)> = Vec::new();

    let mut if_stack: Vec<usize> = Vec::new();
    let mut evaluate_stack: Vec<usize> = Vec::new();
    let mut current_when: Option<String> = None;
    let mut pending_perform_thru: Option<usize> = None;
    let mut in_procedure_using = false;

    let mut first_span = lines
        .first()
        .map(|l| l.span.clone())
        .unwrap_or_else(|| SourceSpan::new(source_file, 1, 8, ""));

    fn current_vars<'a>(
        section: &Option<String>,
        ws: &'a mut Vec<VariableNode>,
        ls: &'a mut Vec<VariableNode>,
        loc: &'a mut Vec<VariableNode>,
        fs: &'a mut Vec<VariableNode>,
    ) -> &'a mut Vec<VariableNode> {
        match section.as_deref() {
            Some("WORKING-STORAGE") => ws,
            Some("LINKAGE") => ls,
            Some("LOCAL-STORAGE") => loc,
            Some("FILE") => fs,
            Some(_) => ws,
            None => ws,
        }
    }

    let store_exec = |block: ExecBlock,
                      current_para: &mut Option<ParagraphNode>,
                      program_exec_blocks: &mut Vec<ExecBlock>| {
        if let Some(para) = current_para.as_mut() {
            para.exec_blocks.push(block);
        } else {
            program_exec_blocks.push(block);
        }
    };

    for line in lines {
        if line.kind != "code" {
            continue;
        }
        let text = &line.text;
        let upper = text.to_uppercase();
        let span = line.span.clone();

        if let Some(m) = re!(r"(?i)\bPROGRAM-ID\s*\.?\s*([A-Z0-9_-]+)").captures(&upper) {
            program_id = m.get(1).unwrap().as_str().to_uppercase();
            first_span = span.clone();
            pending_program_id = false;
            continue;
        }

        if pending_program_id {
            if let Some(m) = re!(r"(?i)^\s*([A-Z0-9_-]+)\s*\.?\s*$").captures(text.trim()) {
                program_id = m.get(1).unwrap().as_str().to_uppercase();
                first_span = span.clone();
            }
            pending_program_id = false;
            continue;
        }

        if re!(r"(?i)\bPROGRAM-ID\s*\.?\s*$").is_match(&upper) {
            pending_program_id = true;
            continue;
        }

        if let Some(m) = re!(r"(?i)\bAUTHOR\s*\.?\s*(.+)").captures(text) {
            author = Some(
                m.get(1)
                    .unwrap()
                    .as_str()
                    .trim()
                    .trim_end_matches('.')
                    .to_string(),
            );
            continue;
        }

        if let Some(dm) = re!(r"(?i)^(IDENTIFICATION|ENVIRONMENT|DATA|PROCEDURE)\s+DIVISION\b")
            .captures(text.trim())
        {
            current_division = Some(dm.get(1).unwrap().as_str().to_uppercase());
            current_para = None;
            current_data_section = None;
            pending_var = None;
            var_stack.clear();
            in_procedure_using = false;
            if current_division.as_deref() == Some("PROCEDURE") && upper.contains("USING") {
                let after = upper.split("USING").nth(1).unwrap_or("").trim();
                in_procedure_using = !after.is_empty() && !after.ends_with('.');
            }
            continue;
        }

        if let Some(sm) =
            re!(r"(?i)^([A-Z0-9][A-Z0-9-]*)\s+SECTION\s*\.?\s*$").captures(text.trim())
        {
            let sname = sm.get(1).unwrap().as_str().to_uppercase();
            if current_division.as_deref() == Some("DATA") {
                current_data_section = Some(
                    if sname.contains("WORKING-STORAGE") || sname == "WORKING-STORAGE" {
                        "WORKING-STORAGE".to_string()
                    } else if sname.contains("LINKAGE") {
                        "LINKAGE".to_string()
                    } else if sname.contains("LOCAL-STORAGE") {
                        "LOCAL-STORAGE".to_string()
                    } else if sname.contains("FILE") {
                        "FILE".to_string()
                    } else {
                        sname.clone()
                    },
                );
                pending_var = None;
                var_stack.clear();
            } else {
                current_section = Some(SectionNode {
                    name: sname,
                    span: span.clone(),
                    paragraphs: Vec::new(),
                });
                if let Some(sec) = current_section.take() {
                    sections.push(sec);
                    current_section = sections.last().cloned();
                }
                current_para = None;
            }
            continue;
        }

        if re!(r"(?i)\bEND-IF\b").is_match(&upper)
            && let Some(&idx) = if_stack.last() {
                if let Some(para) = current_para.as_mut()
                    && idx < para.if_statements.len() {
                        para.if_statements[idx].line_end = span.line;
                    }
                if_stack.pop();
            }
        if re!(r"(?i)\bEND-EVALUATE\b").is_match(&upper) {
            if let Some(&idx) = evaluate_stack.last() {
                if let Some(para) = current_para.as_mut()
                    && idx < para.evaluate_statements.len() {
                        para.evaluate_statements[idx].line_end = span.line;
                    }
                evaluate_stack.pop();
            }
            current_when = None;
        }

        if let Some(pm) = re!(r"(?i)^([A-Z0-9][A-Z0-9-]*)\s*\.\s*$").captures(text.trim()) {
            let pname = pm.get(1).unwrap().as_str().to_uppercase();
            if current_division.as_deref() == Some("PROCEDURE")
                && !PARA_EXCLUDED.contains(pname.as_str())
            {
                if in_procedure_using {
                    in_procedure_using = false;
                    continue;
                }
                if let Some(mut para) = current_para.take() {
                    para.line_end = span.line.saturating_sub(1);
                    paragraphs.push(para);
                    if let Some(sec) = current_section.as_mut()
                        && let Some(last) = paragraphs.last() {
                            sec.paragraphs.push(last.clone());
                        }
                }
                current_para = Some(ParagraphNode {
                    name: pname,
                    span: span.clone(),
                    section: current_section.as_ref().map(|s| s.name.clone()),
                    ..Default::default()
                });
                if_stack.clear();
                evaluate_stack.clear();
                pending_perform_thru = None;
                continue;
            }
        }

        if current_division.as_deref() == Some("PROCEDURE")
            && let Some(pt_idx) = pending_perform_thru {
                if let Some(m) = re!(r"(?i)^\s*(?:THRU|THROUGH)\s+([A-Z0-9][A-Z0-9-]*)\s*\.?\s*$")
                    .captures(text.trim())
                {
                    if let Some(para) = current_para.as_mut()
                        && pt_idx < para.performs.len() {
                            para.performs[pt_idx].thru =
                                Some(m.get(1).unwrap().as_str().to_uppercase());
                        }
                    pending_perform_thru = None;
                    continue;
                }
                pending_perform_thru = None;
            }

        if let Some(cm) = re!(r#"(?i)\bCOPY\s+(?:'([^']+)'|"([^"]+)"|([A-Z0-9_-]+))(?:\s+OF\s+([A-Z0-9_-]+))?(?:\s+REPLACING\s+(.+?))?\.?"#).captures(&upper) {
            let cname = cm
                .get(1)
                .or_else(|| cm.get(2))
                .or_else(|| cm.get(3))
                .map(|m| m.as_str().to_uppercase())
                .unwrap_or_default();
            if !cname.is_empty() {
                copies.push(CopyStatement {
                    name: cname,
                    library: cm.get(4).map(|m| m.as_str().to_uppercase()),
                    span: span.clone(),
                    replacing: cm.get(5).map(|m| m.as_str().trim().to_string()),
                    resolved_path: None,
                });
            }
            continue;
        }

        if exec_kind.is_some() {
            exec_buffer.push(text.clone());
            if re!(r"(?i)\bEND-EXEC\b").is_match(&upper) {
                let kind = exec_kind.take().unwrap();
                let block = parse_exec_block(
                    &exec_buffer,
                    &kind,
                    exec_span.clone().unwrap_or(span.clone()),
                );
                store_exec(block, &mut current_para, &mut program_exec_blocks);
                exec_buffer.clear();
                exec_span = None;
            }
            continue;
        }

        if let Some(em) = re!(r"(?i)\bEXEC\s+(CICS|SQL|DLI)\b").captures(&upper) {
            exec_kind = Some(em.get(1).unwrap().as_str().to_uppercase());
            exec_span = Some(span.clone());
            exec_buffer = vec![text.clone()];
            if re!(r"(?i)\bEND-EXEC\b").is_match(&upper) {
                let kind = exec_kind.take().unwrap();
                let block = parse_exec_block(
                    &exec_buffer,
                    &kind,
                    exec_span.clone().unwrap_or(span.clone()),
                );
                store_exec(block, &mut current_para, &mut program_exec_blocks);
                exec_buffer.clear();
                exec_span = None;
            }
            continue;
        }

        if current_division.as_deref() == Some("DATA") && current_data_section.is_some() {
            if let Some(lm) = re!(r"(?i)^\s*(\d{1,2})\s+([A-Z0-9][A-Z0-9-]*|FILLER)\s*(.*?)\.?\s*$")
                .captures(text)
            {
                let level: u8 = lm.get(1).unwrap().as_str().parse().unwrap_or(0);
                let vname = lm.get(2).unwrap().as_str().to_uppercase();
                let clauses = lm.get(3).map(|m| m.as_str().trim()).unwrap_or("");

                if level == 88 {
                    let vm = re!(r"(?i)\bVALUES?\s+(?:ARE\s+)?(.+?)\.?\s*$")
                        .captures(clauses)
                        .or_else(|| re!(r"(?i)\bVALUE\s+(?:IS\s+)?(.+?)\.?\s*$").captures(clauses));
                    let raw_vals = vm.map(|m| m.get(1).unwrap().as_str().trim()).unwrap_or("");
                    let parts: Vec<&str> =
                        raw_vals.trim_end_matches('.').split_whitespace().collect();
                    let mut vals = Vec::new();
                    let mut thru_vals = Vec::new();
                    let mut i = 0;
                    while i < parts.len() {
                        if parts[i].eq_ignore_ascii_case("THRU") && i + 1 < parts.len() {
                            thru_vals.push(parts[i + 1].trim_matches(['\'', '"']).to_string());
                            i += 2;
                        } else {
                            let cleaned = parts[i].trim_matches(['\'', '"']);
                            if !cleaned.is_empty() {
                                vals.push(cleaned.to_string());
                            }
                            i += 1;
                        }
                    }
                    let parent = last_non88_var.as_ref().and_then(|(sec, path)| {
                        get_var(
                            *sec,
                            path,
                            &working_storage,
                            &linkage_section,
                            &local_storage,
                            &file_section_vars,
                        )
                        .map(|v| v.name.clone())
                    });
                    let cond = Condition88Node {
                        name: vname.clone(),
                        values: vals,
                        span: span.clone(),
                        parent_variable: parent.clone(),
                        thru_values: thru_vals,
                    };
                    if let Some((sec, path)) = last_non88_var.clone() {
                        if let Some(v) = get_var_mut(
                            sec,
                            &path,
                            &mut working_storage,
                            &mut linkage_section,
                            &mut local_storage,
                            &mut file_section_vars,
                        ) {
                            v.conditions.push(cond);
                        }
                    } else {
                        let section = current_data_section.clone();
                        current_vars(
                            &section,
                            &mut working_storage,
                            &mut linkage_section,
                            &mut local_storage,
                            &mut file_section_vars,
                        )
                        .push(VariableNode {
                            level: 88,
                            name: vname,
                            span: span.clone(),
                            section,
                            ..Default::default()
                        });
                    }
                    continue;
                }

                let section = current_data_section.clone();
                let mut var = VariableNode {
                    level,
                    name: vname,
                    span: span.clone(),
                    section: section.clone(),
                    ..Default::default()
                };
                apply_var_clauses(&mut var, clauses);

                while let Some((sec, path)) = var_stack.last() {
                    let parent_level = get_var(
                        *sec,
                        path,
                        &working_storage,
                        &linkage_section,
                        &local_storage,
                        &file_section_vars,
                    )
                    .map(|v| v.level);
                    if parent_level.map(|l| l >= level).unwrap_or(false) {
                        var_stack.pop();
                    } else {
                        break;
                    }
                }

                let sec_code = match section.as_deref() {
                    Some("WORKING-STORAGE") => 0,
                    Some("LINKAGE") => 1,
                    Some("LOCAL-STORAGE") => 2,
                    Some("FILE") => 3,
                    _ => 0,
                };

                if var_stack.is_empty() {
                    let vars = current_vars(
                        &section,
                        &mut working_storage,
                        &mut linkage_section,
                        &mut local_storage,
                        &mut file_section_vars,
                    );
                    let idx = vars.len();
                    vars.push(var);
                    let path = vec![idx];
                    var_stack.push((sec_code, path.clone()));
                    last_non88_var = Some((sec_code, path.clone()));
                    pending_var = Some((sec_code, path));
                } else {
                    let (psec, parent_path) = var_stack.last().cloned().unwrap();
                    if let Some(parent) = get_var_mut(
                        psec,
                        &parent_path,
                        &mut working_storage,
                        &mut linkage_section,
                        &mut local_storage,
                        &mut file_section_vars,
                    ) {
                        parent.children.push(var);
                        let mut child_path = parent_path;
                        child_path.push(parent.children.len() - 1);
                        var_stack.push((psec, child_path.clone()));
                        last_non88_var = Some((psec, child_path.clone()));
                        pending_var = Some((psec, child_path));
                    }
                }
                continue;
            }

            if pending_var.is_some() && !re!(r"(?i)^\s*(\d{1,2})\s+").is_match(text) {
                if let Some((sec, path)) = pending_var.clone()
                    && let Some(v) = get_var_mut(
                        sec,
                        &path,
                        &mut working_storage,
                        &mut linkage_section,
                        &mut local_storage,
                        &mut file_section_vars,
                    ) {
                        apply_var_clauses(v, text);
                    }
                continue;
            }
        }

        if let Some(callm) =
            re!(r#"(?i)\bCALL\s+(?:['"]([^'"]+)['"]|([A-Z0-9_-]+))(?:\s+USING\s+(.+))?"#)
                .captures(text)
        {
            let prog = callm
                .get(1)
                .or_else(|| callm.get(2))
                .map(|m| m.as_str().to_uppercase())
                .unwrap_or_default();
            let using: Vec<String> = callm
                .get(3)
                .map(|m| {
                    m.as_str()
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let cs = CallStatement {
                program: prog,
                span: span.clone(),
                using,
                is_dynamic: callm.get(2).is_some(),
            };
            if let Some(para) = current_para.as_mut() {
                para.calls.push(cs);
            }
            continue;
        }

        if let Some(gm) = re!(r"(?i)\bGO\s*TO\s+([A-Z0-9][A-Z0-9-]*)").captures(&upper) {
            let gt = GoToStatement {
                target: gm.get(1).unwrap().as_str().to_uppercase(),
                span: span.clone(),
            };
            if let Some(para) = current_para.as_mut() {
                para.gotos.push(gt);
            }
            pending_perform_thru = None;
            continue;
        }

        if re!(r"(?i)\bSTOP\s+RUN\b").is_match(&upper) {
            if let Some(para) = current_para.as_mut() {
                para.stop_run = true;
            }
            continue;
        }

        if re!(r"(?i)\bGOBACK\b").is_match(&upper)
            || re!(r"(?i)\bEXIT\s+PROGRAM\b").is_match(&upper)
        {
            if let Some(para) = current_para.as_mut() {
                para.goback = true;
            }
            continue;
        }

        if let Some(ifm) = re!(r"(?i)^\s*IF\s+(.+?)(?:\s+THEN)?\s*\.?\s*$").captures(text.trim()) {
            let cond_text = ifm.get(1).unwrap().as_str().trim().to_string();
            let ifs = IfStatement {
                condition: cond_text.clone(),
                condition_variables: extract_vars(&cond_text),
                span: span.clone(),
                ..Default::default()
            };
            if let Some(para) = current_para.as_mut() {
                let idx = para.if_statements.len();
                para.if_statements.push(ifs);
                if_stack.push(idx);
            }
            continue;
        }

        if !if_stack.is_empty() && re!(r"(?i)^\s*ELSE\b").is_match(text.trim()) {
            if let Some(para) = current_para.as_mut()
                && let Some(&idx) = if_stack.last()
                    && idx < para.if_statements.len() {
                        para.if_statements[idx].has_else = true;
                    }
            continue;
        }

        if let Some(evm) = re!(r"(?i)^\s*EVALUATE\s+(.+?)\s*\.?\s*$").captures(text.trim()) {
            let subj = evm.get(1).unwrap().as_str().trim().to_string();
            let evs = EvaluateStatement {
                subject: subj.clone(),
                subject_variables: extract_vars(&subj),
                when_clauses: Vec::new(),
                span: span.clone(),
                ..Default::default()
            };
            if let Some(para) = current_para.as_mut() {
                let idx = para.evaluate_statements.len();
                para.evaluate_statements.push(evs);
                evaluate_stack.push(idx);
            }
            continue;
        }

        if let Some(wm) = re!(r"(?i)^\s*WHEN\s+(.+?)\s*$").captures(text.trim()) {
            if !evaluate_stack.is_empty() {
                current_when = Some(wm.get(1).unwrap().as_str().trim().to_string());
                if let Some(para) = current_para.as_mut()
                    && let Some(&idx) = evaluate_stack.last()
                        && idx < para.evaluate_statements.len() {
                            para.evaluate_statements[idx]
                                .when_clauses
                                .push(current_when.clone().unwrap());
                        }
            }
            continue;
        }

        if re!(r"(?i)\bON\s+SIZE\s+ERROR\b").is_match(&upper)
            && let Some(para) = current_para.as_mut() {
                let ctx = if upper.contains("READ") {
                    "READ"
                } else if upper.contains("WRITE") {
                    "WRITE"
                } else {
                    "COMPUTE"
                };
                para.error_handlers.push(ErrorHandlerNode {
                    handler_type: "SIZE_ERROR".to_string(),
                    context: ctx.to_string(),
                    span: span.clone(),
                    handler_paragraph: None,
                });
            }

        if re!(r"(?i)\bINVALID\s+KEY\b").is_match(&upper)
            && let Some(para) = current_para.as_mut() {
                let ctx = para
                    .io_ops
                    .last()
                    .map(|o| o.operation.as_str())
                    .unwrap_or("IO");
                para.error_handlers.push(ErrorHandlerNode {
                    handler_type: "INVALID_KEY".to_string(),
                    context: ctx.to_string(),
                    span: span.clone(),
                    handler_paragraph: None,
                });
            }

        if re!(r"(?i)\bAT\s+END\b").is_match(&upper)
            && !re!(r"(?i)\bAT\s+END\s+PERFORM\b").is_match(&upper)
            && !upper.contains("SEARCH")
            && let Some(para) = current_para.as_mut() {
                para.error_handlers.push(ErrorHandlerNode {
                    handler_type: "AT_END".to_string(),
                    context: "READ".to_string(),
                    span: span.clone(),
                    handler_paragraph: None,
                });
            }

        if let Some(iom) =
            re!(r"(?i)\b(OPEN|CLOSE|READ|WRITE|REWRITE|DELETE|START)\s+([A-Z0-9_-]+)")
                .captures(&upper)
        {
            let op = IoOperation {
                operation: iom.get(1).unwrap().as_str().to_uppercase(),
                file_name: iom.get(2).unwrap().as_str().to_uppercase(),
                span: span.clone(),
            };
            if let Some(para) = current_para.as_mut() {
                para.io_ops.push(op);
            }
            continue;
        }

        if let Some(lpm) = re!(r"(?i)\bPERFORM\b(?:\s+([A-Z0-9][A-Z0-9-]*)(?:\s+(?:THRU|THROUGH)\s+([A-Z0-9][A-Z0-9-]*))?)?\s+(UNTIL|TIMES|VARYING)\s+(.+)").captures(&upper) {
            let loop_target = lpm.get(1).map(|m| m.as_str().to_uppercase());
            let loop_thru = lpm.get(2).map(|m| m.as_str().to_uppercase());
            let loop_kw = lpm.get(3).unwrap().as_str().to_uppercase();
            let loop_cond = lpm.get(4).map(|m| m.as_str().trim().to_string());
            let varying = if loop_kw == "VARYING" {
                loop_cond.as_ref().and_then(|c| c.split_whitespace().next()).map(|s| s.to_uppercase())
            } else {
                None
            };
            let times_count = if loop_kw == "TIMES" { loop_cond.clone() } else { None };
            let loop_c = LoopConstruct {
                loop_type: loop_kw,
                span: span.clone(),
                target: loop_target.clone(),
                thru: loop_thru.clone(),
                condition: loop_cond.clone(),
                condition_variables: loop_cond.as_ref().map(|c| extract_vars(c)).unwrap_or_default(),
                varying_variable: varying,
                times_count,
            };
            if let Some(para) = current_para.as_mut() {
                para.loops.push(loop_c);
                if let Some(tgt) = loop_target {
                    let idx = para.performs.len();
                    para.performs.push(PerformTarget {
                        target: tgt,
                        span: span.clone(),
                        thru: loop_thru,
                        condition: current_when.clone(),
                        is_goto: false,
                    });
                    let _ = idx;
                }
            }
            pending_perform_thru = None;
            continue;
        }

        if let Some(pf) = re!(
            r"(?i)\bPERFORM\s+([A-Z0-9][A-Z0-9-]*)(?:\s+(?:THRU|THROUGH)\s+([A-Z0-9][A-Z0-9-]*))?"
        )
        .captures(&upper)
        {
            let thru_val = pf.get(2).map(|m| m.as_str().to_uppercase());
            if let Some(para) = current_para.as_mut() {
                let idx = para.performs.len();
                para.performs.push(PerformTarget {
                    target: pf.get(1).unwrap().as_str().to_uppercase(),
                    span: span.clone(),
                    thru: thru_val.clone(),
                    condition: current_when.clone(),
                    is_goto: false,
                });
                pending_perform_thru = if thru_val.is_some() { None } else { Some(idx) };
            }
            continue;
        }

        if let Some(movm) =
            re!(r"(?i)\bMOVE\s+(CORRESPONDING\s+)?(.+?)\s+TO\s+(.+?)(?:\s+END-MOVE|\.?\s*)$")
                .captures(text)
        {
            if let Some(para) = current_para.as_mut() {
                para.moves.push(MoveStatement {
                    sources: split_items(movm.get(2).unwrap().as_str()),
                    targets: split_items(movm.get(3).unwrap().as_str()),
                    span: span.clone(),
                    is_corresponding: movm.get(1).is_some(),
                });
            }
            continue;
        }

        if let Some(cpm) = re!(r"(?i)\bCOMPUTE\s+([A-Z0-9_()-]+(?:\s*\([^)]*\))?)\s*(?:ROUNDED\s*)?=\s*(.+?)(?:\s+ON\s+SIZE\s+ERROR|END-COMPUTE|\.?\s*)$").captures(text) {
            if let Some(para) = current_para.as_mut() {
                let tgt = cpm.get(1).unwrap().as_str().trim().to_uppercase();
                let expr = cpm.get(2).unwrap().as_str().trim().to_string();
                para.computes.push(ComputeStatement {
                    target: tgt,
                    expression: expr.clone(),
                    operands: extract_vars(&expr),
                    span: span.clone(),
                    on_size_error: re!(r"(?i)\bON\s+SIZE\s+ERROR\b").is_match(&upper),
                });
            }
            continue;
        }

        if let Some(am) = re!(r"(?i)\bADD\s+(.+?)\s+TO\s+([A-Z0-9_()-]+(?:\s+[A-Z0-9_()-]+)*)(?:\s+GIVING\s+(.+?))?(?:\s+ON\s+SIZE|END-ADD|\.?\s*)$").captures(text) {
            if let Some(para) = current_para.as_mut() {
                let mut tgts = split_items(am.get(2).unwrap().as_str());
                if let Some(g) = am.get(3) {
                    tgts = split_items(g.as_str());
                }
                para.arithmetic.push(ArithmeticStatement {
                    operation: "ADD".to_string(),
                    operands: split_items(am.get(1).unwrap().as_str()),
                    targets: tgts,
                    span: span.clone(),
                    on_size_error: re!(r"(?i)\bON\s+SIZE\s+ERROR\b").is_match(&upper),
                });
            }
            continue;
        }

        if let Some(sbm) = re!(r"(?i)\bSUBTRACT\s+(.+?)\s+FROM\s+([A-Z0-9_()-]+)(?:\s+GIVING\s+(.+?))?(?:\s+ON\s+SIZE|END-SUBTRACT|\.?\s*)$").captures(text) {
            if let Some(para) = current_para.as_mut() {
                let mut tgts = split_items(sbm.get(2).unwrap().as_str());
                if let Some(g) = sbm.get(3) {
                    tgts = split_items(g.as_str());
                }
                para.arithmetic.push(ArithmeticStatement {
                    operation: "SUBTRACT".to_string(),
                    operands: split_items(sbm.get(1).unwrap().as_str()),
                    targets: tgts,
                    span: span.clone(),
                    on_size_error: re!(r"(?i)\bON\s+SIZE\s+ERROR\b").is_match(&upper),
                });
            }
            continue;
        }

        if let Some(mlm) = re!(r"(?i)\bMULTIPLY\s+([A-Z0-9_()-]+)\s+BY\s+([A-Z0-9_()-]+)(?:\s+GIVING\s+(.+?))?(?:\s+ON\s+SIZE|END-MULTIPLY|\.?\s*)$").captures(text) {
            if let Some(para) = current_para.as_mut() {
                let op1 = mlm.get(1).unwrap().as_str().to_uppercase();
                let op2 = mlm.get(2).unwrap().as_str().to_uppercase();
                let tgts = mlm
                    .get(3)
                    .map(|g| split_items(g.as_str()))
                    .unwrap_or_else(|| vec![op2.clone()]);
                para.arithmetic.push(ArithmeticStatement {
                    operation: "MULTIPLY".to_string(),
                    operands: vec![op1, op2],
                    targets: tgts,
                    span: span.clone(),
                    on_size_error: re!(r"(?i)\bON\s+SIZE\s+ERROR\b").is_match(&upper),
                });
            }
            continue;
        }

        if let Some(dvm) = re!(r"(?i)\bDIVIDE\s+([A-Z0-9_()-]+)\s+(?:INTO|BY)\s+([A-Z0-9_()-]+)(?:\s+GIVING\s+(.+?))?(?:\s+ON\s+SIZE|END-DIVIDE|\.?\s*)$").captures(text) {
            if let Some(para) = current_para.as_mut() {
                let op1 = dvm.get(1).unwrap().as_str().to_uppercase();
                let op2 = dvm.get(2).unwrap().as_str().to_uppercase();
                let tgts = dvm
                    .get(3)
                    .map(|g| split_items(g.as_str()))
                    .unwrap_or_else(|| vec![op2.clone()]);
                para.arithmetic.push(ArithmeticStatement {
                    operation: "DIVIDE".to_string(),
                    operands: vec![op1, op2],
                    targets: tgts,
                    span: span.clone(),
                    on_size_error: re!(r"(?i)\bON\s+SIZE\s+ERROR\b").is_match(&upper),
                });
            }
            continue;
        }

        if (current_division.as_deref() == Some("ENVIRONMENT") || upper.contains("FILE-CONTROL"))
            && let Some(sel) =
                re!(r"(?i)\bSELECT\s+([A-Z0-9_-]+)\s+ASSIGN\s+TO\s+([A-Z0-9_-]+)").captures(&upper)
            {
                files.push(FileDefinition {
                    name: sel.get(1).unwrap().as_str().to_uppercase(),
                    assign_to: Some(sel.get(2).unwrap().as_str().to_uppercase()),
                    span: Some(span.clone()),
                    ..Default::default()
                });
                pending_file = Some(files.len() - 1);
                continue;
            }

        if current_division.as_deref() == Some("DATA") || pending_file.is_some() {
            if let Some(fd) = re!(r"(?i)\bFD\s+([A-Z0-9_-]+)").captures(&upper) {
                let fname = fd.get(1).unwrap().as_str().to_uppercase();
                if let Some(idx) = files
                    .iter()
                    .position(|f| f.name == fname || f.fd_name.as_deref() == Some(&fname))
                {
                    files[idx].fd_name = Some(fname);
                } else {
                    files.push(FileDefinition {
                        name: fname.clone(),
                        fd_name: Some(fname),
                        span: Some(span.clone()),
                        ..Default::default()
                    });
                    pending_file = Some(files.len() - 1);
                }
                continue;
            }
            if let Some(pf_idx) = pending_file {
                if let Some(org) = re!(r"(?i)\bORGANIZATION\s+IS\s+(\w+)").captures(&upper) {
                    files[pf_idx].organization = Some(org.get(1).unwrap().as_str().to_uppercase());
                }
                if let Some(acc) = re!(r"(?i)\bACCESS\s+MODE\s+IS\s+(\w+)").captures(&upper) {
                    files[pf_idx].access_mode = Some(acc.get(1).unwrap().as_str().to_uppercase());
                }
                if let Some(rk) = re!(r"(?i)\bRECORD\s+KEY\s+IS\s+([A-Z0-9_-]+)").captures(&upper) {
                    files[pf_idx].record_key = Some(rk.get(1).unwrap().as_str().to_uppercase());
                }
            }
        }
    }

    if let Some(mut para) = current_para.take() {
        if let Some(last) = lines.last() {
            para.line_end = last.span.line;
        }
        paragraphs.push(para);
    }

    let mut prog_calls = Vec::new();
    let mut prog_exec = program_exec_blocks;
    let mut prog_io = Vec::new();
    for para in &paragraphs {
        prog_calls.extend(para.calls.clone());
        prog_exec.extend(para.exec_blocks.clone());
        prog_io.extend(para.io_ops.clone());
    }

    let has_program_id = lines
        .iter()
        .filter(|l| l.kind == "code")
        .any(|l| re!(r"(?i)\bPROGRAM-ID\b").is_match(&l.text.to_uppercase()));

    if is_copybook || (!has_program_id && !copies.is_empty() && paragraphs.is_empty()) {
        let cb_name = if member_name.is_empty() {
            copies
                .first()
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "COPYBOOK".to_string())
        } else {
            member_name.to_uppercase()
        };
        return AstRoot::Copybook(CopybookNode {
            name: cb_name,
            span: first_span,
            copies,
            is_copybook: true,
        });
    }

    let mut program = ProgramNode {
        program_id,
        span: first_span,
        author,
        copies,
        files,
        sections,
        paragraphs,
        calls: prog_calls,
        exec_blocks: prog_exec,
        io_ops: prog_io,
        working_storage,
        linkage_section,
        local_storage,
        file_section_vars,
        program_type: None,
    };
    program.program_type = infer_program_type(&program);
    AstRoot::Program(program)
}

pub fn parse_cobol_source(
    content: &str,
    source_file: &str,
    member_name: &str,
    copy_catalog: Option<&CopyCatalog>,
    is_copybook: bool,
) -> (AstRoot, Vec<String>) {
    let mut errors = Vec::new();
    let is_cb = is_copybook
        || member_name
            .rsplit('.')
            .next()
            .map(|e| e.eq_ignore_ascii_case("cpy"))
            .unwrap_or(false);

    let lines = normalize_source(content, source_file, member_name);
    if lines.is_empty() {
        errors.push("Empty COBOL source".to_string());
        return (
            AstRoot::Copybook(CopybookNode {
                name: if member_name.is_empty() {
                    "EMPTY".to_string()
                } else {
                    member_name.to_uppercase()
                },
                span: SourceSpan::new(source_file, 1, 8, ""),
                is_copybook: true,
                ..Default::default()
            }),
            errors,
        );
    }

    let mut root = build_ast_from_normalized(&lines, source_file, member_name, is_cb);

    if let Some(catalog) = copy_catalog {
        if let AstRoot::Program(ref mut prog) = root {
            for copy in &mut prog.copies {
                if let Some(resolved) = catalog.resolve(&copy.name) {
                    copy.resolved_path = Some(resolved.to_string());
                }
            }
        } else if let AstRoot::Copybook(ref mut cb) = root {
            for copy in &mut cb.copies {
                if let Some(resolved) = catalog.resolve(&copy.name) {
                    copy.resolved_path = Some(resolved.to_string());
                }
            }
        }
    }

    if let AstRoot::Program(ref prog) = root
        && prog.paragraphs.is_empty() && prog.copies.is_empty() && prog.files.is_empty() {
            errors.push(format!(
                "No COBOL structure detected in {}",
                if member_name.is_empty() {
                    source_file
                } else {
                    member_name
                }
            ));
        }

    (root, errors)
}

// Default implementations for AST nodes used with `..Default::default()`
impl Default for ParagraphNode {
    fn default() -> Self {
        Self {
            name: String::new(),
            span: SourceSpan::new("", 0, 0, ""),
            section: None,
            performs: Vec::new(),
            calls: Vec::new(),
            io_ops: Vec::new(),
            exec_blocks: Vec::new(),
            moves: Vec::new(),
            computes: Vec::new(),
            arithmetic: Vec::new(),
            if_statements: Vec::new(),
            evaluate_statements: Vec::new(),
            gotos: Vec::new(),
            loops: Vec::new(),
            error_handlers: Vec::new(),
            line_end: 0,
            stop_run: false,
            goback: false,
        }
    }
}

impl Default for VariableNode {
    fn default() -> Self {
        Self {
            level: 0,
            name: String::new(),
            span: SourceSpan::new("", 0, 0, ""),
            pic: None,
            value: None,
            redefines: None,
            occurs: None,
            occurs_max: None,
            occurs_depending: None,
            indexed_by: Vec::new(),
            conditions: Vec::new(),
            children: Vec::new(),
            usage: None,
            section: None,
        }
    }
}

impl Default for IfStatement {
    fn default() -> Self {
        Self {
            condition: String::new(),
            condition_variables: Vec::new(),
            span: SourceSpan::new("", 0, 0, ""),
            has_else: false,
            line_end: 0,
        }
    }
}

impl Default for EvaluateStatement {
    fn default() -> Self {
        Self {
            subject: String::new(),
            subject_variables: Vec::new(),
            when_clauses: Vec::new(),
            span: SourceSpan::new("", 0, 0, ""),
            line_end: 0,
        }
    }
}

impl Default for FileDefinition {
    fn default() -> Self {
        Self {
            name: String::new(),
            assign_to: None,
            organization: None,
            access_mode: None,
            record_key: None,
            fd_name: None,
            span: None,
        }
    }
}

impl Default for CopybookNode {
    fn default() -> Self {
        Self {
            name: String::new(),
            span: SourceSpan::new("", 0, 0, ""),
            copies: Vec::new(),
            is_copybook: true,
        }
    }
}
