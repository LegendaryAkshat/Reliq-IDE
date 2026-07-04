//! RC-6 Phase: Release Reproducibility Tests

use chrono::{TimeZone, Utc};

use reliq_core::artifacts::{ArtifactId, ArtifactManifest, ExecutionId};

#[test]
fn test_rc6_manifest_reproducibility() {
    // Ensure manifests don't contain absolute paths or non-deterministic strings
    let id = ArtifactId::new();
    let exec_id = ExecutionId::new();
    let timestamp = Utc.timestamp_opt(1704067200, 0).unwrap();

    let manifest = ArtifactManifest {
        artifact_id: id,
        artifact_type: "test".to_string(),
        schema_version: "1.0".to_string(),
        producer_agent: "agent".to_string(),
        producer_version: "1.0".to_string(),
        execution_id: exec_id,
        created_at: timestamp,
        content_hash: "abcd".to_string(),
        parent_artifacts: vec![],
        execution_fingerprint: None,
    };

    let serialized = serde_json::to_string_pretty(&manifest).unwrap();

    // Reproducibility rule: No absolute Windows/Linux paths should leak into manifest
    assert!(
        !serialized.contains("C:\\"),
        "Manifest contains Windows absolute path leak"
    );
    assert!(
        !serialized.contains("/home/"),
        "Manifest contains Linux absolute path leak"
    );

    let json_value: serde_json::Value = serde_json::from_str(&serialized).unwrap();
    assert_eq!(json_value["created_at"], "2024-01-01T00:00:00Z"); // Should be UTC ISO-8601
}
