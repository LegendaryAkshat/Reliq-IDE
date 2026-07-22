//! File analysis router — mirrors `estate_engine/adapters/__init__.py`.

mod lightweight;
mod middleware;

use std::path::Path;

use reliq_cobol_engine::{COBOLAnalysisEngine, analyze_cobol_for_estate};
use reliq_jcl_engine::models::output::AnalysisResult;
use reliq_jcl_engine::{JCLAnalysisEngine, analyze_jcl_for_estate, artifacts_from_jcl_analysis};

use crate::registry::engine_for_extension;
use reliq_workspace::{AdapterArtifacts, DependencyEdge, EstateEntity};

pub use lightweight::*;
pub use middleware::*;

pub struct EngineContext<'a> {
    pub cobol: &'a COBOLAnalysisEngine,
    pub jcl: &'a mut JCLAnalysisEngine,
}

pub fn analyze_file_for_estate(path: &Path, ctx: &mut EngineContext<'_>) -> AdapterArtifacts {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match engine_for_extension(&ext) {
        "cobol" => {
            let mut art = from_cobol(analyze_cobol_for_estate(path, Some(ctx.cobol)));
            if let Ok(content) = std::fs::read_to_string(path) {
                enrich_cobol_middleware(&mut art, path, &content);
            }
            art
        }
        "jcl" => {
            let mut art = from_jcl(analyze_jcl_for_estate(path, Some(ctx.jcl)));
            if let Ok(content) = std::fs::read_to_string(path) {
                if content.to_uppercase().contains("DEFINE CLUSTER") {
                    let idcams = analyze_idcams_for_estate(path, &content);
                    merge_adapter(&mut art, idcams);
                }
            }
            art
        }
        "sql" => analyze_sql_for_estate(path),
        "shell" => analyze_shell_for_estate(path),
        "python" => analyze_python_for_estate(path),
        "config" => analyze_config_for_estate(path),
        "script" => analyze_script_for_estate(path),
        "bms" => analyze_bms_for_estate(path),
        "ims" => analyze_ims_for_estate(path),
        "csd" => analyze_csd_for_estate(path),
        "idcams" => {
            let content = std::fs::read_to_string(path).unwrap_or_default();
            analyze_idcams_for_estate(path, &content)
        }
        _ => analyze_generic_for_estate(path),
    }
}

/// JCL estate artifacts from an existing analysis result (single parse).
pub fn jcl_estate_artifacts_from_analysis(
    path: &Path,
    result: &AnalysisResult,
) -> AdapterArtifacts {
    let mut art = from_jcl(artifacts_from_jcl_analysis(path, result));
    if let Ok(content) = std::fs::read_to_string(path)
        && content.to_uppercase().contains("DEFINE CLUSTER")
    {
        let idcams = analyze_idcams_for_estate(path, &content);
        merge_adapter(&mut art, idcams);
    }
    art
}

fn merge_adapter(into: &mut AdapterArtifacts, extra: AdapterArtifacts) {
    for e in extra.entities {
        if !into.entities.iter().any(|x| x.id == e.id) {
            into.entities.push(e);
        }
    }
    for edge in extra.edges {
        if !into.edges.iter().any(|e| {
            e.from_id == edge.from_id && e.to_id == edge.to_id && e.rel_type == edge.rel_type
        }) {
            into.edges.push(edge);
        }
    }
    into.errors.extend(extra.errors);
    into.parse_warnings.extend(extra.parse_warnings);
}

fn from_cobol(art: reliq_cobol_engine::AdapterArtifacts) -> AdapterArtifacts {
    AdapterArtifacts {
        source_file: art.source_file,
        extension: art.extension,
        engine: art.engine,
        line_count: art.line_count,
        byte_size: art.byte_size,
        is_entry_point: art.is_entry_point,
        errors: art.errors,
        parse_warnings: art.parse_warnings,
        entities: art
            .entities
            .into_iter()
            .map(|e| EstateEntity {
                id: e.id,
                kind: e.kind,
                name: e.name,
                properties: e.properties,
                source_files: e.source_files,
                line_count: 0,
            })
            .collect(),
        edges: art
            .edges
            .into_iter()
            .map(|e| DependencyEdge {
                from_id: e.from_id,
                to_id: e.to_id,
                rel_type: e.rel_type,
                source_file: e.source_file,
                line: e.line,
                properties: e.properties,
                user_asserted: false,
            })
            .collect(),
    }
}

fn from_jcl(art: reliq_jcl_engine::AdapterArtifacts) -> AdapterArtifacts {
    AdapterArtifacts {
        source_file: art.source_file,
        extension: art.extension,
        engine: art.engine,
        line_count: art.line_count,
        byte_size: art.byte_size,
        is_entry_point: art.is_entry_point,
        errors: art.errors,
        parse_warnings: art.parse_warnings,
        entities: art.entities,
        edges: art.edges,
    }
}
