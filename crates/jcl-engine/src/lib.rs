//! JCL static analysis engine.
#![allow(
    clippy::manual_strip,
    clippy::large_enum_variant,
    clippy::if_same_then_else,
    clippy::module_inception
)]
//! — parser, AST, dependency graph, and estate adapter.

pub mod adapter;
pub mod analyzers;
pub mod engine;
pub mod graph_builder;
pub mod include_catalog;
pub mod include_expander;
pub mod models;
pub mod normalize;
pub mod parser;
pub mod proc_catalog;
pub mod proc_expander;
pub mod symbolic;

pub use adapter::{AdapterArtifacts, analyze_jcl_for_estate, artifacts_from_jcl_analysis};
pub use engine::JCLAnalysisEngine;
pub use models::{
    ast::{DDNode, ExecNode, JobNode, ProcNode, StepNode},
    graph::{GraphEdge, GraphNode, JCLGraph},
    output::AnalysisResult,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::ast_builder::AstRoot;

    const SAMPLE_JCL: &str = r#"//TESTJOB  JOB (ACCT),'TEST JOB',CLASS=A,MSGCLASS=X
//STEP1    EXEC PGM=IEFBR14
//DD1      DD DSN=HLQ.TEST.DATA,DISP=SHR
"#;

    #[test]
    fn parses_job_and_builds_graph() {
        let mut engine = JCLAnalysisEngine::new();
        let result = engine.analyze_source(SAMPLE_JCL, "test.jcl", "TESTJOB");
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.jobs.len(), 1);
        assert_eq!(result.jobs[0].name, "TESTJOB");
        assert!(!result.graph.nodes.is_empty());
        assert!(result.graph.nodes.iter().any(|n| n.node_type == "Job"));
        assert!(
            result
                .graph
                .nodes
                .iter()
                .any(|n| n.node_type == "Program" || n.node_type == "Utility"),
            "nodes: {:?}",
            result
                .graph
                .nodes
                .iter()
                .map(|n| &n.node_type)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn adapter_produces_estate_entities() {
        use std::io::Write;
        let dir = std::env::temp_dir().join("reliq-jcl-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("sample.jcl");
        {
            let mut f = std::fs::File::create(&path).unwrap();
            f.write_all(SAMPLE_JCL.as_bytes()).unwrap();
        }
        let artifacts = analyze_jcl_for_estate(&path, None);
        assert_eq!(artifacts.engine, "jcl");
        assert!(artifacts.is_entry_point);
        assert!(!artifacts.entities.is_empty());
        assert!(artifacts.entities.iter().any(|e| e.kind == "jcl_job"));
    }

    #[test]
    fn proc_body_without_proc_card_parses_steps() {
        let body_only = r#"//STEP1   EXEC PGM=IEFBR14
//DD1     DD DSN=HLQ.PROC.DATA,DISP=SHR
"#;
        let mut engine = JCLAnalysisEngine::new();
        let r = engine.analyze_source(body_only, "BLDCIDB2.prc", "BLDCIDB2");
        assert_eq!(r.procs.len(), 1, "errors: {:?}", r.errors);
        assert_eq!(r.procs[0].name, "BLDCIDB2");
        assert_eq!(r.procs[0].steps.len(), 1);
    }

    #[test]
    fn proc_catalog_registers_inner_steps() {
        let proc_jcl = r#"//MYPROC  PROC
//STEP1   EXEC PGM=IEFBR14
//PEND
"#;
        let mut engine = JCLAnalysisEngine::new();
        let r = engine.analyze_source(proc_jcl, "myproc.prc", "MYPROC");
        assert_eq!(r.procs.len(), 1, "errors: {:?}", r.errors);
        assert_eq!(r.procs[0].steps.len(), 1);
        let p = engine.catalog.get("MYPROC").expect("MYPROC in catalog");
        assert_eq!(p.steps.len(), 1);
        assert_eq!(p.steps[0].exec_node.pgm.as_deref(), Some("IEFBR14"));
    }

    #[test]
    fn expands_proc_invocation_into_steps() {
        let proc_jcl = r#"//MYPROC  PROC
//STEP1   EXEC PGM=IEFBR14
//DD1     DD DSN=HLQ.PROC.DATA,DISP=SHR
//PEND
"#;
        let job_jcl = r#"//TESTJOB  JOB (ACCT),'TEST JOB',CLASS=A,MSGCLASS=X
//RUN1    EXEC PROC=MYPROC
"#;
        let mut engine = JCLAnalysisEngine::new();
        engine.analyze_source(proc_jcl, "myproc.prc", "MYPROC");
        let result = engine.analyze_source(job_jcl, "test.jcl", "TESTJOB");
        assert_eq!(result.jobs.len(), 1);
        let job = &result.jobs[0];
        assert!(
            job.steps
                .iter()
                .any(|s| s.expanded && s.exec_node.pgm.as_deref() == Some("IEFBR14")),
            "expected expanded step with PGM=IEFBR14, got {:?}",
            job.steps
                .iter()
                .map(|s| (&s.name, s.expanded, &s.exec_node.pgm))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn parse_jcl_source_returns_job() {
        let (root, errors) = parser::parse_jcl_source(SAMPLE_JCL, "", "", None);
        assert!(errors.is_empty());
        match root {
            Some(AstRoot::Job(job)) => {
                assert_eq!(job.name, "TESTJOB");
                assert_eq!(job.steps.len(), 1);
            }
            _ => panic!("expected Job root"),
        }
    }
}
