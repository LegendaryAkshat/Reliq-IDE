//! Source viewer — outline symbols, HTML viewer, COBOL/JCL flow graphs.
#![allow(
    dead_code,
    clippy::if_same_then_else,
    clippy::too_many_arguments,
    clippy::unnecessary_unwrap
)]

mod cobol;
mod html;
mod jcl;
mod outline;
mod service;

pub use cobol::{analyze_cobol_viewer, build_cobol_graph_payload};
pub use html::build_viewer_html;
pub use jcl::{analyze_jcl_viewer, build_jcl_graph_payload};
pub use outline::get_outline_symbols;
pub use service::build_viewer_response;

#[cfg(test)]
mod viewer_tests {
    use crate::{
        analyze_cobol_viewer, analyze_jcl_viewer, build_cobol_graph_payload,
        build_jcl_graph_payload, build_viewer_response,
    };

    const SAMPLE_JCL: &str = r#"//TESTJOB  JOB (ACCT),'TEST JOB',CLASS=A,MSGCLASS=X
//STEP1    EXEC PGM=IEFBR14
//DD1      DD DSN=HLQ.TEST.DATA,DISP=SHR
"#;

    const SAMPLE_COBOL: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       PROCEDURE DIVISION.
       MAIN-PARA.
           DISPLAY 'HELLO'
           GOBACK.
"#;

    #[test]
    fn jcl_viewer_returns_graph_nodes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.jcl");
        std::fs::write(&path, SAMPLE_JCL).unwrap();
        let (_result, _related, nodes, edges, _panels, summary) =
            analyze_jcl_viewer(SAMPLE_JCL, &path, dir.path(), None);
        assert!(!nodes.is_empty(), "expected JCL layout nodes");
        let graph = build_jcl_graph_payload(
            &nodes,
            &edges,
            &std::collections::HashMap::new(),
            &summary,
            Some("dark"),
        );
        assert!(
            graph
                .get("nodes")
                .and_then(|v: &serde_json::Value| v.as_array())
                .is_some_and(|a| !a.is_empty())
        );
    }

    #[test]
    fn jcl_procedure_body_only_file_returns_graph_nodes() {
        let proc_jcl = r#"//STEP1   EXEC PGM=IKJEFT01
//SYSTSIN  DD *
  DSN SYSTEM(DB2G)
  RUN PROGRAM(BLDCIDB2) PLAN(CICDBAT)
//SYSPRINT DD SYSOUT=*
//SYSUDUMP DD SYSOUT=*
"#;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("BLDCIDB2.prc");
        std::fs::write(&path, proc_jcl).unwrap();
        let (_result, _related, nodes, _edges, _panels, summary) =
            analyze_jcl_viewer(proc_jcl, &path, dir.path(), None);
        assert!(
            !nodes.is_empty(),
            "expected body-only procedure layout nodes"
        );
        assert!(!summary.is_empty());
    }

    #[test]
    fn jcl_procedure_viewer_returns_graph_nodes() {
        let proc_jcl = r#"//MYPROC  PROC
//STEP1   EXEC PGM=IEFBR14
//DD1     DD DSN=HLQ.PROC.DATA,DISP=SHR
//PEND
"#;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("myproc.prc");
        std::fs::write(&path, proc_jcl).unwrap();
        let (_result, _related, nodes, edges, _panels, summary) =
            analyze_jcl_viewer(proc_jcl, &path, dir.path(), None);
        assert!(!nodes.is_empty(), "expected procedure layout nodes");
        assert!(
            nodes
                .iter()
                .any(|n| n.get("type").and_then(|t| t.as_str()) == Some("Proc")),
            "expected Proc root node"
        );
        let graph = build_jcl_graph_payload(
            &nodes,
            &edges,
            &std::collections::HashMap::new(),
            &summary,
            Some("dark"),
        );
        assert!(
            graph
                .get("nodes")
                .and_then(|v: &serde_json::Value| v.as_array())
                .is_some_and(|a| !a.is_empty())
        );
    }

    #[test]
    fn cobol_viewer_handles_single_paragraph_program() {
        let src = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. ONEPARA.
       PROCEDURE DIVISION.
       MAIN.
           DISPLAY 'ONLY'
           GOBACK.
"#;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("onepara.cbl");
        std::fs::write(&path, src).unwrap();
        let (_result, layout, _summary) = analyze_cobol_viewer(src, &path, dir.path());
        let graph = build_cobol_graph_payload(&layout, "dark");
        let nodes = graph
            .get("nodes")
            .and_then(|v: &serde_json::Value| v.as_array())
            .unwrap();
        assert!(
            !nodes.is_empty(),
            "expected COBOL graph nodes for single-paragraph program"
        );
    }

    #[test]
    fn cobol_viewer_returns_graph_payload() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.cbl");
        std::fs::write(&path, SAMPLE_COBOL).unwrap();
        let (_result, layout, _summary) = analyze_cobol_viewer(SAMPLE_COBOL, &path, dir.path());
        let graph = build_cobol_graph_payload(&layout, "dark");
        let nodes = graph
            .get("nodes")
            .and_then(|v: &serde_json::Value| v.as_array())
            .unwrap();
        assert!(!nodes.is_empty(), "expected COBOL graph nodes");
    }

    #[test]
    fn build_viewer_response_uses_cache_on_second_call() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.jcl");
        std::fs::write(&path, SAMPLE_JCL).unwrap();
        let resp1 = build_viewer_response(
            dir.path(),
            "test.jcl",
            SAMPLE_JCL,
            "test.jcl",
            "jcl",
            "dark",
            None,
            false,
        );
        let resp2 = build_viewer_response(
            dir.path(),
            "test.jcl",
            SAMPLE_JCL,
            "test.jcl",
            "jcl",
            "dark",
            None,
            false,
        );
        assert_eq!(resp1["kind"], resp2["kind"]);
        assert_eq!(
            resp1["graph"]["nodes"].as_array().map(|a| a.len()),
            resp2["graph"]["nodes"].as_array().map(|a| a.len())
        );
        let db = reliq_cache_db::CacheDb::new(dir.path());
        assert_eq!(
            db.cache_stats()
                .get("viewer_cache")
                .and_then(|v| v.as_i64()),
            Some(1)
        );
    }
}
