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

fn setup_fixture() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().to_string_lossy().into_owned();
    for (name, content) in [
        ("sample.jcl", SAMPLE_JCL),
        ("myproc.prc", SAMPLE_PROC),
        ("procjob.jcl", SAMPLE_JOB_WITH_PROC),
    ] {
        let path = dir.path().join(name);
        let mut f = std::fs::File::create(&path).expect("create file");
        f.write_all(content.as_bytes()).expect("write file");
    }
    (dir, root)
}

#[test]
fn health_endpoint_ok() {
    let resp = dispatch(
        "GET".into(),
        "/health".into(),
        None,
        None,
    )
    .expect("health");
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
    assert!(cache["viewer_cache"].as_i64().unwrap_or(0) >= 1);
}
