//! DD statement semantic classification and DSN parsing (ported from jcl_engine analyzers).

use reliq_jcl_engine::models::ast::{DDNode, StepNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DdType {
    Input,
    Output,
    Control,
    Log,
    Dump,
    Library,
    Delete,
}

#[derive(Debug, Clone)]
pub struct DsnInfo {
    pub raw: String,
    pub normalized: String,
    pub base_name: String,
    pub is_gdg: bool,
    pub gdg_generation: Option<String>,
    pub member: Option<String>,
    pub is_temp: bool,
    pub is_pds_member: bool,
}

const CONTROL_DD: &[&str] = &["SYSIN", "SYSTSIN", "SYSPUNCH", "SYSUT1", "SYSUT2"];
const LOG_DD: &[&str] = &["SYSPRINT", "SYSTSPRT", "SYSOUT"];
const DUMP_DD: &[&str] = &["SYSUDUMP", "SYSABEND", "CEEDUMP"];
const LIBRARY_DD: &[&str] = &["STEPLIB", "JOBLIB", "APFELIB", "SYSLIB", "SYSLMOD", "SYSLIN"];

pub fn normalize_dsn(dsn: &str) -> String {
    let mut d = dsn.trim().to_uppercase();
    while d.contains("..") {
        d = d.replace("..", ".");
    }
    d
}

pub fn parse_dsn(dsn: Option<&str>) -> Option<DsnInfo> {
    let dsn = dsn?;
    let raw = dsn.trim();
    if raw.is_empty() || raw == "*" || raw.eq_ignore_ascii_case("DUMMY") {
        return None;
    }

    let is_temp = raw.starts_with("&&");
    let normalized = normalize_dsn(raw);

    let mut is_gdg = false;
    let mut gdg_gen: Option<String> = None;
    let mut base = normalized.clone();

    if let Some(idx) = normalized.rfind('(') {
        if normalized.ends_with(')') {
            let inner = &normalized[idx + 1..normalized.len() - 1];
            let digits_only = inner.trim_start_matches(['+', '-']);
            if !digits_only.is_empty() && digits_only.chars().all(|c| c.is_ascii_digit()) {
                is_gdg = true;
                let generation = inner.to_uppercase();
                gdg_gen = Some(if generation.starts_with(['+', '-']) {
                    generation
                } else if generation == "0" {
                    "+0".to_string()
                } else {
                    format!("+{generation}")
                });
                base = normalized[..idx].trim_end_matches('.').to_string();
            }
        }
    }

    let mut member: Option<String> = None;
    let mut is_pds_member = false;
    if !is_gdg {
        if let Some(idx) = base.rfind('(') {
            if base.ends_with(')') {
                let inner = &base[idx + 1..base.len() - 1];
                let digits_only = inner.trim_start_matches(['+', '-']);
                if !digits_only.is_empty() && !digits_only.chars().all(|c| c.is_ascii_digit()) {
                    member = Some(inner.to_uppercase());
                    is_pds_member = true;
                    base = base[..idx].trim_end_matches('.').to_string();
                }
            }
        }
    }

    Some(DsnInfo {
        raw: raw.to_string(),
        normalized,
        base_name: base,
        is_gdg,
        gdg_generation: gdg_gen,
        member,
        is_temp,
        is_pds_member,
    })
}

pub fn is_delete_disposition(disp: Option<&str>) -> bool {
    let disp = match disp {
        Some(d) => d,
        None => return false,
    };
    let parts: Vec<&str> = disp
        .trim()
        .trim_matches(|c| c == '(' || c == ')')
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        return false;
    }
    let status = parts[0].to_uppercase();
    if status == "OLD" && parts.len() == 2 && parts[1].eq_ignore_ascii_case("DELETE") {
        return false;
    }
    (status == "MOD" || status == "OLD") && parts[1..].iter().any(|p| p.eq_ignore_ascii_case("DELETE"))
}

fn is_load_library(dsn: &str) -> bool {
    let info = match parse_dsn(Some(dsn)) {
        Some(i) => i,
        None => return false,
    };
    let u = info.base_name;
    u.contains("LOADLIB")
        || u.contains("LINKLIB")
        || u.ends_with(".LOAD")
        || u.contains("SDSNLOAD")
}

pub fn classify_dd(dd: &DDNode, _step: Option<&StepNode>) -> DdType {
    let name = dd.name.to_uppercase();
    if dd.is_dummy && dd.instream.is_none() {
        return DdType::Control;
    }
    if is_delete_disposition(dd.disposition.as_deref()) {
        return DdType::Delete;
    }
    if dd.is_sysout || LOG_DD.contains(&name.as_str()) {
        return DdType::Log;
    }
    if DUMP_DD.contains(&name.as_str()) {
        return DdType::Dump;
    }
    if LIBRARY_DD.contains(&name.as_str()) || dd.dsn.as_deref().is_some_and(is_load_library) {
        return DdType::Library;
    }
    if dd.instream.is_some() && matches!(name.as_str(), "SYSIN" | "SYSTSIN") {
        return DdType::Control;
    }
    let disp = dd.disposition.as_deref().unwrap_or("").to_uppercase();
    if dd.dsn.is_some() {
        if (disp.contains("SHR") || disp.contains("OLD")) && !disp.contains("DELETE") {
            return DdType::Input;
        }
        if disp.contains("NEW")
            || disp.contains("MOD")
            || disp.contains("CATLG")
            || disp.contains("PASS")
        {
            return DdType::Output;
        }
    }
    if CONTROL_DD.contains(&name.as_str()) {
        return DdType::Control;
    }
    if dd.dsn.is_some() {
        DdType::Input
    } else {
        DdType::Control
    }
}

pub fn edge_label_for_dd_type(dd_type: DdType) -> &'static str {
    match dd_type {
        DdType::Input => "INPUT",
        DdType::Output => "OUTPUT",
        DdType::Control => "CONTROL",
        DdType::Log | DdType::Dump => "LOG",
        DdType::Library => "INPUT",
        DdType::Delete => "DELETE",
    }
}
