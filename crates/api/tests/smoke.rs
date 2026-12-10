#![allow(clippy::unnecessary_unwrap)]
use std::collections::HashMap;
use std::io::Write;
use std::thread;
use std::time::Duration;

use reliq_api::dispatch;
use serde_json::json;

const SAMPLE_JCL: &str = r#"//TESTJOB  JOB (ACCT),'TEST JOB',CLASS=A,MSGCLASS=X
//STEP1    EXEC PGM=IEFBR14
//DD1      DD DSN=HLQ.TEST.DATA,DISP=SHR
"#;

const SAMPLE_PROC: &str = r#"//MYPROC  PROC
//STEP1   EXEC PGM=IEFBR14
//DD1     DD DSN=HLQ.PROC.DATA,DISP=SHR
//PEND
"#;

const SAMPLE_JOB_WITH_PROC: &str = r#"//TESTJOB2 JOB (ACCT),'PROC JOB',CLASS=A,MSGCLASS=X
//RUN1    EXEC PROC=MYPROC
"#;

const SAMPLE_COBOL_INTEREST: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CBINT01C.
       PROCEDURE DIVISION.
           COMPUTE WS-INTEREST = WS-BALANCE * WS-RATE.
           DISPLAY 'INTEREST CALCULATION COMPLETE'.
           GOBACK.
"#;

fn setup_fixture() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().to_string_lossy().into_owned();
    for (name, content) in [
        ("sample.jcl", SAMPLE_JCL),
        ("myproc.prc", SAMPLE_PROC),
        ("procjob.jcl", SAMPLE_JOB_WITH_PROC),
        ("cbint01c.cbl", SAMPLE_COBOL_INTEREST),
    ] {
        let path = dir.path().join(name);
        let mut f = std::fs::File::create(&path).expect("create file");
        f.write_all(content.as_bytes()).expect("write file");
    }
    (dir, root)
}

#[test]
fn health_endpoint_ok() {
    let resp = dispatch("GET".into(), "/health".into(), None, None).expect("health");
    assert_eq!(resp["status"], "ok");
}

#[test]
fn estate_build_and_chat_smoke() {
    let (_dir, root) = setup_fixture();

    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root, "name": "smoke-test" })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().expect("project_id");

    let build = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    )
    .expect("estate build");
    assert!(
        build["status"] == "started" || build["status"] == "ready",
        "unexpected build status: {build}"
    );

    let mut built = build["status"] == "ready";
    for _ in 0..60 {
        if built {
            break;
        }
        thread::sleep(Duration::from_millis(500));
        let status = dispatch(
            "GET".into(),
            format!("/v1/projects/{project_id}/estate/status"),
            None,
            None,
        )
        .expect("estate status");
        if status["built"].as_bool() == Some(true) && status["building"].as_bool() == Some(false) {
            built = true;
            assert!(status["entity_count"].as_u64().unwrap_or(0) > 0);
            break;
        }
        if !status["build_error"].as_str().unwrap_or("").is_empty() {
            panic!("estate build error: {}", status["build_error"]);
        }
    }
    assert!(built, "estate did not finish within timeout");

    let chat = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/chat"),
        None,
        Some(json!({
            "message": "What JCL jobs are in this codebase?",
            "history": [],
            "focus": { "path": "sample.jcl" }
        })),
    )
    .expect("chat");
    let answer = chat["answer"].as_str().unwrap_or("");
    assert!(!answer.is_empty(), "chat answer empty: {chat}");

    let status = dispatch(
        "GET".into(),
        format!("/v1/projects/{project_id}/estate/status"),
        None,
        None,
    )
    .expect("estate status");
    let saved = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/investigations"),
        None,
        Some(json!({
            "title": "Estate investigation",
            "narrative": answer,
            "sources": chat["sources"],
        })),
    )
    .expect("save investigation");
    let id = saved["id"].as_str().expect("saved investigation ID");
    let export = dispatch(
        "GET".into(),
        format!("/v1/projects/{project_id}/investigations/{id}/export"),
        None,
        None,
    )
    .expect("export saved investigation");
    let markdown = export["markdown"].as_str().expect("Markdown dossier");
    let revision = markdown
        .lines()
        .find_map(|line| line.strip_prefix("- **Analyzed index revision:** "))
        .expect("analyzed revision");
    assert_eq!(revision.len(), 32);
    assert!(revision.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let built_at = status["indexed_at"]
        .as_str()
        .expect("index build timestamp");
    assert!(markdown.contains(&format!("- **Index built at:** {built_at}")));
    let unresolved = status["unresolved_dependencies"]
        .as_u64()
        .expect("unresolved dependency count");
    assert!(unresolved > 0, "fixture contains unresolved targets");
    assert!(markdown.contains(&format!("- **Unresolved dependencies:** {unresolved}")));
}

#[test]
fn estate_build_force_rebuild() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let mut q = HashMap::new();
    q.insert("force".into(), "true".into());
    let build = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        Some(q),
        None,
    )
    .expect("force build");
    assert_eq!(build["status"], "started");
}

#[test]
fn reindex_persists_index_and_viewer_cache_survives() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let viewer1 = dispatch(
        "GET".into(),
        format!("/v1/projects/{project_id}/viewer"),
        Some(HashMap::from([
            ("path".into(), "sample.jcl".into()),
            ("theme".into(), "dark".into()),
        ])),
        None,
    )
    .expect("viewer");
    assert_eq!(viewer1["kind"], "jcl");
    assert!(
        viewer1["graph"]["nodes"]
            .as_array()
            .map(|a| !a.is_empty())
            .unwrap_or(false)
    );

    let reindex = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/reindex"),
        None,
        Some(json!({ "extra_ignore": [] })),
    )
    .expect("reindex");
    assert!(reindex["file_count"].as_u64().unwrap_or(0) >= 3);

    // Second viewer call should still return graph (re-cached or stale-hit by mtime)
    let viewer2 = dispatch(
        "GET".into(),
        format!("/v1/projects/{project_id}/viewer"),
        Some(HashMap::from([
            ("path".into(), "sample.jcl".into()),
            ("theme".into(), "dark".into()),
        ])),
        None,
    )
    .expect("viewer2");
    assert_eq!(viewer2["kind"], "jcl");

    let ws = dispatch(
        "GET".into(),
        format!("/v1/projects/{project_id}/workspace"),
        None,
        None,
    )
    .expect("workspace");
    let cache = &ws["cache"];
    assert!(cache["indexed_files"].as_i64().unwrap_or(0) >= 3);
}

#[test]
fn ai_settings_roundtrip() {
    let _ = dispatch(
        "PUT".into(),
        "/v1/settings/ai".into(),
        None,
        Some(json!({ "clear_key": true })),
    );

    let get =
        dispatch("GET".into(), "/v1/settings/ai".into(), None, None).expect("get ai settings");
    assert!(get["provider"].is_string());
    if std::env::var("OPENAI_API_KEY").is_err() && std::env::var("OPENAI_KEY").is_err() {
        assert_eq!(get["configured"].as_bool(), Some(false));
    }

    let put = dispatch(
        "PUT".into(),
        "/v1/settings/ai".into(),
        None,
        Some(json!({
            "provider": "openai",
            "api_key": "",
            "chat_model": "gpt-4o-mini",
            "embedding_model": "text-embedding-3-small"
        })),
    )
    .expect("put ai settings");
    assert_eq!(put["chat_model"], "gpt-4o-mini");
}

#[test]
fn chat_stream_without_key_uses_graph_fallback() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );

    let stream = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/chat/stream"),
        None,
        Some(json!({ "message": "hello", "history": [] })),
    )
    .expect("chat stream");
    let events = stream["events"].as_array().expect("events");
    let combined: String = events.iter().filter_map(|e| e["token"].as_str()).collect();
    assert!(
        !combined.contains("OPENAI_KEY") && !combined.contains("OPENAI_API_KEY"),
        "stream should not hard-fail with env message: {combined}"
    );
    assert!(!combined.is_empty());
}

#[test]
fn health_reports_ai_fields() {
    let resp = dispatch("GET".into(), "/health".into(), None, None).expect("health");
    assert_eq!(resp["status"], "ok");
    assert!(resp.get("ai_configured").is_some());
    assert!(resp.get("embeddings_available").is_some());
}

#[test]
fn chat_domain_interest_returns_program_hits() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );

    let mut built = false;
    for _ in 0..60 {
        thread::sleep(Duration::from_millis(500));
        let status = dispatch(
            "GET".into(),
            format!("/v1/projects/{project_id}/estate/status"),
            None,
            None,
        )
        .expect("estate status");
        if status["built"].as_bool() == Some(true) && status["building"].as_bool() == Some(false) {
            built = true;
            break;
        }
    }
    assert!(built, "estate did not finish within timeout");

    let chat = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/chat"),
        None,
        Some(json!({
            "message": "Which programs implement interest calculation?",
            "history": []
        })),
    )
    .expect("chat");
    let answer = chat["answer"].as_str().unwrap_or("");
    assert!(
        answer.contains("CBINT01C") || answer.contains("Programs related to"),
        "expected domain search hits, got: {answer}"
    );
    assert!(
        !answer.contains("329 files") && !answer.contains("entity/entities indexed"),
        "should not be generic fallback only: {answer}"
    );
    assert!(
        chat.get("rag_mode").is_some(),
        "chat should include rag_mode: {chat}"
    );

    let blocks = chat["answer_blocks"]
        .as_array()
        .expect("chat should include answer_blocks");
    assert!(!blocks.is_empty(), "answer_blocks should not be empty");
    let programs: Vec<String> = blocks
        .iter()
        .filter_map(|b| b["program"].as_str().map(|s| s.to_uppercase()))
        .collect();
    let cbint_pos = programs.iter().position(|p| p == "CBINT01C");
    if cbint_pos.is_some() {
        assert!(
            cbint_pos.unwrap() < 3,
            "CBINT01C should rank in top 3 when present, got order: {programs:?}"
        );
    }
}

#[test]
fn health_includes_rag_modes() {
    let resp = dispatch("GET".into(), "/health".into(), None, None).expect("health");
    assert!(resp.get("rag_modes").is_some());
    assert_eq!(resp["rag_modes"]["graph"], true);
    assert_eq!(resp["rag_modes"]["vector_lexical"], true);
}

#[test]
fn rag_ensure_respects_embeddings_config() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );

    let mut built = false;
    for _ in 0..60 {
        thread::sleep(Duration::from_millis(500));
        let status = dispatch(
            "GET".into(),
            format!("/v1/projects/{project_id}/estate/status"),
            None,
            None,
        )
        .expect("estate status");
        if status["built"].as_bool() == Some(true) && status["building"].as_bool() == Some(false) {
            built = true;
            break;
        }
    }
    assert!(built, "estate did not finish within timeout");

    let rag_status = dispatch(
        "GET".into(),
        format!("/v1/projects/{project_id}/rag/status"),
        None,
        None,
    )
    .expect("rag status");
    assert_eq!(rag_status["graph_ready"], true);

    let health = dispatch("GET".into(), "/health".into(), None, None).expect("health");
    let embeddings = health["embeddings_available"].as_bool().unwrap_or(false);

    let ensure = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/rag/ensure"),
        None,
        None,
    )
    .expect("rag ensure");

    if embeddings {
        assert!(
            matches!(ensure["status"].as_str(), Some("building") | Some("ready")),
            "unexpected ensure status with embeddings: {ensure}"
        );
    } else {
        assert!(
            matches!(ensure["status"].as_str(), Some("building") | Some("ready")),
            "lexical ensure should run without embeddings, got: {ensure}"
        );
    }
}

fn wait_for_estate_built(project_id: &str) {
    let mut built = false;
    for _ in 0..60 {
        thread::sleep(Duration::from_millis(500));
        let status = dispatch(
            "GET".into(),
            format!("/v1/projects/{project_id}/estate/status"),
            None,
            None,
        )
        .expect("estate status");
        if status["built"].as_bool() == Some(true) && status["building"].as_bool() == Some(false) {
            built = true;
            break;
        }
    }
    assert!(built, "estate did not finish within timeout");
}

fn wait_for_lexical_index(project_id: &str) {
    let mut ready = false;
    for _ in 0..60 {
        thread::sleep(Duration::from_millis(500));
        let rag_status = dispatch(
            "GET".into(),
            format!("/v1/projects/{project_id}/rag/status"),
            None,
            None,
        )
        .expect("rag status");
        if rag_status["lexical_index_built"].as_bool() == Some(true)
            && rag_status["building"].as_bool() == Some(false)
        {
            ready = true;
            break;
        }
    }
    assert!(ready, "lexical index did not finish within timeout");
}

#[test]
fn rag_lexical_built_after_estate_no_key() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );
    wait_for_estate_built(project_id);
    wait_for_lexical_index(project_id);
}

#[test]
fn domain_search_returns_answer_blocks() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );
    wait_for_estate_built(project_id);
    wait_for_lexical_index(project_id);

    let search = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/search_business_logic"),
        None,
        Some(json!({ "query": "interest calculation", "max_results": 10 })),
    )
    .expect("search");
    let blocks = search["answer_blocks"]
        .as_array()
        .expect("search should include answer_blocks");
    assert!(!blocks.is_empty(), "answer_blocks should not be empty");
    assert!(search.get("rag_mode").is_some());
}

#[test]
fn chat_hybrid_mode_without_key() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );
    wait_for_estate_built(project_id);
    wait_for_lexical_index(project_id);

    let health = dispatch("GET".into(), "/health".into(), None, None).expect("health");
    if health["embeddings_available"].as_bool() == Some(true) {
        return;
    }

    let chat = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/chat"),
        None,
        Some(json!({
            "message": "Which programs implement interest calculation?",
            "history": []
        })),
    )
    .expect("chat");
    assert_eq!(
        chat["rag_mode"].as_str(),
        Some("hybrid+evidence"),
        "expected evidence-backed hybrid retrieval without API key when lexical index exists: {chat}"
    );
}

#[test]
fn chat_open_ended_returns_retrieval_hits() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );

    let mut built = false;
    for _ in 0..60 {
        thread::sleep(Duration::from_millis(500));
        let status = dispatch(
            "GET".into(),
            format!("/v1/projects/{project_id}/estate/status"),
            None,
            None,
        )
        .expect("estate status");
        if status["built"].as_bool() == Some(true) && status["building"].as_bool() == Some(false) {
            built = true;
            break;
        }
    }
    assert!(built, "estate did not finish within timeout");

    let chat = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/chat"),
        None,
        Some(json!({
            "message": "What JCL jobs are defined in this project?",
            "history": []
        })),
    )
    .expect("chat");
    let answer = chat["answer"].as_str().unwrap_or("");
    assert!(
        answer.contains("Based on the estate knowledge graph")
            || answer.contains("Programs related to"),
        "expected retrieval-formatted answer, got: {answer}"
    );
    assert!(
        !answer.contains("entity/entities indexed"),
        "should not be generic fallback: {answer}"
    );
    let sources = chat["sources"].as_array();
    assert!(
        sources.map(|s| !s.is_empty()).unwrap_or(false),
        "expected cited sources: {chat}"
    );
}

#[test]
fn chat_overview_returns_estate_summary_not_regex_noise() {
    let (_dir, root) = setup_fixture();
    let reg = dispatch(
        "POST".into(),
        "/v1/projects/register".into(),
        None,
        Some(json!({ "root_path": root })),
    )
    .expect("register");
    let project_id = reg["project_id"].as_str().unwrap();

    let _ = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/estate/build"),
        None,
        None,
    );

    let mut built = false;
    for _ in 0..60 {
        thread::sleep(Duration::from_millis(500));
        let status = dispatch(
            "GET".into(),
            format!("/v1/projects/{project_id}/estate/status"),
            None,
            None,
        )
        .expect("estate status");
        if status["built"].as_bool() == Some(true) && status["building"].as_bool() == Some(false) {
            built = true;
            break;
        }
    }
    assert!(built, "estate did not finish within timeout");

    let chat = dispatch(
        "POST".into(),
        format!("/v1/projects/{project_id}/chat"),
        None,
        Some(json!({
            "message": "tell me about this project",
            "history": []
        })),
    )
    .expect("chat");
    let answer = chat["answer"].as_str().unwrap_or("");
    assert!(
        answer.contains("Project overview") || answer.contains("programs"),
        "expected structured overview, got: {answer}"
    );
    assert!(
        !answer.contains("git-addSrcVersionInfo")
            && !answer.contains("You may not use this file except in compliance"),
        "should not include regex noise: {answer}"
    );
    assert!(
        chat.get("rag_mode").is_some(),
        "chat should include rag_mode: {chat}"
    );
}
