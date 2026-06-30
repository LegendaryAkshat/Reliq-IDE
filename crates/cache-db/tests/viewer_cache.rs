use std::path::Path;

use reliq_cache_db::CacheDb;
use serde_json::json;

#[test]
fn viewer_cache_roundtrip_and_mtime_invalidation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("job.jcl");
    std::fs::write(&path, "//JOB TEST\n").unwrap();

    let db = CacheDb::new(dir.path());
    let layout = json!({"nodes": [{"id": "n1"}], "edges": []});
    db.put_viewer_cache(
        &path,
        "jcl",
        &layout,
        "<p>summary</p>",
        &json!({}),
        &json!({}),
    );

    let hit = db.get_viewer_cache(&path, "jcl").expect("cache hit");
    assert_eq!(hit.summary_html, "<p>summary</p>");
    assert_eq!(hit.layout.as_ref().unwrap()["nodes"][0]["id"], "n1");

    // Wrong engine → miss
    assert!(db.get_viewer_cache(&path, "cobol").is_none());

    // Touch file → miss until re-cached (size change invalidates mtime+size check)
    std::fs::write(&path, "//JOB TEST\n//STEP1 EXEC PGM=IEFBR14\n").unwrap();
    assert!(db.get_viewer_cache(&path, "jcl").is_none());
}
