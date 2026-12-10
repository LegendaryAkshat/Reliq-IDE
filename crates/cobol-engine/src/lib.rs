//! COBOL static analysis engine — regex-driven parser and property graph builder.
#![allow(
    clippy::unnecessary_unwrap,
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::large_enum_variant,
    clippy::overly_complex_bool_expr,
    clippy::derivable_impls
)]

pub mod adapter;
pub mod analyzers;
pub mod copy_catalog;
pub mod engine;
pub mod graph_builder;
pub mod models;
pub mod normalize;
pub mod output;
pub mod parser;

pub use adapter::{
    AdapterArtifacts, DependencyEdge as EstateDependencyEdge, EstateEntity,
    analyze_cobol_for_estate,
};
pub use copy_catalog::{
    CopyCatalog, CopyDependency, CopyProcedureLink, collect_copybook_dependencies,
    collect_copybook_procedure_links, flatten_variables, resolve_paragraph_for_line,
};
pub use engine::{COBOL_EXTENSIONS, COBOLAnalysisEngine};
pub use graph_builder::{build_copybook_graph, build_graph, merge_graphs};
pub use models::*;
pub use normalize::normalize_source;
pub use output::{AnalysisResult, ProgramSummary};
pub use parser::{build_ast_from_normalized, parse_cobol_source};

#[cfg(test)]
mod tests {
    use super::{COBOLAnalysisEngine, analyze_cobol_for_estate};

    const SAMPLE: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT INFILE ASSIGN TO INFILE.
       DATA DIVISION.
       FILE SECTION.
       FD INFILE.
       01 IN-REC PIC X(80).
       WORKING-STORAGE SECTION.
       01 WS-COUNT PIC 9(4).
       PROCEDURE DIVISION.
       MAIN-PARA.
           OPEN INPUT INFILE
           READ INFILE
           AT END MOVE 1 TO WS-COUNT
           END-READ
           CALL 'SUBPGM' USING WS-COUNT
           EXEC SQL
               SELECT COL1 INTO :WS-COUNT FROM MYTABLE WHERE ID = 1
           END-EXEC
           COPY MYCOPY.
           GOBACK.
"#;

    #[test]
    fn nested_data_hierarchy_does_not_panic() {
        let src = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. NESTED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-REC.
          05 WS-SUB.
             10 WS-FIELD PIC X(5).
          05 WS-OTHER PIC X(3).
       PROCEDURE DIVISION.
       MAIN.
           DISPLAY WS-FIELD
           GOBACK.
"#;
        let engine = COBOLAnalysisEngine::new();
        let result = engine.analyze_source(src, "NESTED.cbl", "NESTED", Some(false));
        assert_eq!(result.programs.len(), 1);
        assert_eq!(result.programs[0].working_storage.len(), 1);
        assert_eq!(result.programs[0].working_storage[0].children.len(), 2);
    }

    #[test]
    fn analyze_source_builds_graph() {
        let engine = COBOLAnalysisEngine::new();
        let result = engine.analyze_source(SAMPLE, "HELLO.cbl", "HELLO", Some(false));
        assert_eq!(result.programs.len(), 1);
        assert_eq!(result.programs[0].program_id, "HELLO");
        assert!(!result.graph.nodes.is_empty());
        assert!(result.graph.nodes.iter().any(|n| n.node_type == "Program"));
        assert!(result.graph.nodes.iter().any(|n| n.node_type == "Copybook"));
        assert!(result.graph.nodes.iter().any(|n| n.node_type == "Db2Table"));
    }

    #[test]
    fn estate_adapter_maps_entities() {
        let dir = std::env::temp_dir().join(format!("reliq_cobol_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("TEST.cbl");
        std::fs::write(&path, SAMPLE).unwrap();

        let artifacts = analyze_cobol_for_estate(&path, None);
        assert_eq!(artifacts.engine, "cobol");
        assert!(!artifacts.entities.is_empty());
        assert!(artifacts.entities.iter().any(|e| e.kind == "program"));
        assert!(
            artifacts
                .edges
                .iter()
                .any(|e| e.rel_type == "USES_COPYBOOK")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
