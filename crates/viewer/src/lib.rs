//! Source viewer — outline symbols, HTML viewer, COBOL/JCL flow graphs.

mod cobol;
mod html;
mod jcl;
mod outline;
mod service;

pub use cobol::{analyze_cobol_viewer, build_cobol_graph_payload};
pub use jcl::{analyze_jcl_viewer, build_jcl_graph_payload};
pub use outline::get_outline_symbols;
pub use html::build_viewer_html;
pub use service::build_viewer_response;

#[cfg(test)]
mod viewer_tests {
    use crate::{
        analyze_cobol_viewer, analyze_jcl_viewer, build_cobol_graph_payload, build_jcl_graph_payload,
        build_viewer_response,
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
        );
        let resp2 = build_viewer_response(
            dir.path(),
            "test.jcl",
            SAMPLE_JCL,
            "test.jcl",
            "jcl",
            "dark",
            None,
        );
        assert_eq!(resp1["kind"], resp2["kind"]);
        assert_eq!(
            resp1["graph"]["nodes"].as_array().map(|a| a.len()),
            resp2["graph"]["nodes"].as_array().map(|a| a.len())
        );
        let db = reliq_cache_db::CacheDb::new(dir.path());
        assert_eq!(
            db.cache_stats().get("viewer_cache").and_then(|v| v.as_i64()),
            Some(1)
        );
    }
}
