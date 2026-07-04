use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};

use reliq_agents::config::RuntimeConfig;
use reliq_agents::context::ExecutionContext;
use reliq_agents::executor::StageExecutor;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::ExecutionRuntime;
use reliq_agents::specialists::explain::agent::ExplainProgramAgent;
use reliq_ai::provider::{
    CompletionRequest, CompletionResponse, LlmProvider, ProviderCapabilities, TokenUsage,
};

struct ReplayMockProvider {
    canned_response: String,
}

#[async_trait::async_trait]
impl LlmProvider for ReplayMockProvider {
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities::default()
    }

    async fn chat(
        &self,
        request: CompletionRequest,
    ) -> Result<CompletionResponse, reliq_ai::error::AiError> {
        let content = if let Some(schema) = &request.schema {
            if schema["name"] == "ProgramExplanation" {
                json!({
                    "summary": "Mock summary",
                    "purpose": "A mock program purpose",
                    "inputs": ["InputA"],
                    "outputs": ["OutputA"],
                    "dependencies": ["DepA"],
                    "business_processes": ["ProcessA"]
                })
                .to_string()
            } else if schema["name"] == "BusinessRuleExtraction" {
                json!({
                    "rules": [
                        {
                            "rule_id": "R1",
                            "description": "Desc",
                            "condition": "Cond",
                            "action": "Action"
                        }
                    ],
                    "assumptions": ["Assump1"],
                    "confidence": 9500,
                    "evidence": ["Ev1"]
                })
                .to_string()
            } else if schema["name"] == "RequirementTrace" {
                json!({
                    "requirement_id": "REQ-001",
                    "programs": ["PROG-1"],
                    "paragraphs": ["PARA-1"],
                    "copybooks": ["COPY-1"],
                    "business_rules": ["RULE-1"],
                    "evidence": [
                        {
                            "evidence_id": "00000000-0000-0000-0000-000000000001",
                            "artifact": { "Node": "node-1" },
                            "confidence_bps": 9900
                        }
                    ],
                    "trace_confidence_bps": 9800
                })
                .to_string()
            } else if schema["name"] == "DependencyAnalysis" {
                json!({
                    "target_id": "PROG-1",
                    "dependencies": [
                        {
                            "source": "PROG-1",
                            "target": "DB-1",
                            "kind": "Database",
                            "confidence_bps": 10000
                        }
                    ],
                    "trace_confidence_bps": 9500
                })
                .to_string()
            } else if schema["name"] == "RootCauseAnalysis" {
                json!({
                    "target_id": "PROG-1",
                    "ranked_hypotheses": [
                        {
                            "hypothesis_id": "H1",
                            "description": "Database connection timeout",
                            "confidence_bps": 9250,
                            "source_breakdown": {
                                "explain_bps": 9800,
                                "rules_bps": 9400,
                                "trace_bps": 9000,
                                "dependency_bps": 8700
                            },
                            "supporting_evidence": [
                                {
                                    "evidence_id": "00000000-0000-0000-0000-000000000002",
                                    "artifact": { "Node": "node-2" },
                                    "confidence_bps": 9500
                                }
                            ],
                            "contradicting_evidence": [],
                            "source_capabilities": ["Explain", "DependencyAnalysis"]
                        }
                    ],
                    "eliminated_hypotheses": [
                        {
                            "hypothesis_id": "H2",
                            "description": "Data format mismatch",
                            "elimination_reason": "Input validation passes all tests",
                            "contradicting_evidence": [
                                {
                                    "evidence_id": "00000000-0000-0000-0000-000000000003",
                                    "artifact": { "Node": "node-3" },
                                    "confidence_bps": 9800
                                }
                            ]
                        }
                    ],
                    "conclusion": "Root cause is database connection timeout during peak load.",
                    "overall_confidence_bps": 9250
                })
                .to_string()
            } else if schema["name"] == "ImpactAnalysis" {
                json!({
                    "target_id": "PROG-1",
                    "affected_programs": [
                        {
                            "artifact_id": "PROG-2",
                            "artifact_type": "Program",
                            "impact_severity": "High",
                            "impact_description": "Calls PROG-1 via CALL statement",
                            "confidence_bps": 9500,
                            "propagation_path": [
                                {
                                    "artifact_id": "PROG-1",
                                    "artifact_type": "Program",
                                    "reason": "Source of change"
                                },
                                {
                                    "artifact_id": "COPY-A",
                                    "artifact_type": "Copybook",
                                    "reason": "Shared data definition modified"
                                },
                                {
                                    "artifact_id": "PROG-2",
                                    "artifact_type": "Program",
                                    "reason": "Includes COPY-A"
                                }
                            ]
                        }
                    ],
                    "affected_copybooks": [
                        {
                            "artifact_id": "COPY-A",
                            "artifact_type": "Copybook",
                            "impact_severity": "Critical",
                            "impact_description": "Data layout changed",
                            "confidence_bps": 10000,
                            "propagation_path": [
                                {
                                    "artifact_id": "PROG-1",
                                    "artifact_type": "Program",
                                    "reason": "Source of change"
                                },
                                {
                                    "artifact_id": "COPY-A",
                                    "artifact_type": "Copybook",
                                    "reason": "Direct dependency"
                                }
                            ]
                        }
                    ],
                    "affected_db2_tables": [],
                    "affected_jobs": [
                        {
                            "artifact_id": "JOB-NIGHTLY",
                            "artifact_type": "Job",
                            "impact_severity": "Medium",
                            "impact_description": "Executes PROG-2 in step 3",
                            "confidence_bps": 8500,
                            "propagation_path": [
                                {
                                    "artifact_id": "PROG-1",
                                    "artifact_type": "Program",
                                    "reason": "Source of change"
                                },
                                {
                                    "artifact_id": "PROG-2",
                                    "artifact_type": "Program",
                                    "reason": "Transitively affected"
                                },
                                {
                                    "artifact_id": "JOB-NIGHTLY",
                                    "artifact_type": "Job",
                                    "reason": "Executes affected program"
                                }
                            ]
                        }
                    ],
                    "total_impact_radius": 4,
                    "overall_risk_bps": 8800
                })
                .to_string()
            } else {
                self.canned_response.clone()
            }
        } else {
            self.canned_response.clone()
        };

        Ok(CompletionResponse {
            content,
            usage: TokenUsage {
                prompt_tokens: 10,
                completion_tokens: 20,
                total_tokens: 30,
            },
            model: "replay-mock-v1".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: Some("req-123".to_string()),
            latency_ms: 42,
        })
    }

    async fn structured(
        &self,
        request: CompletionRequest,
    ) -> Result<CompletionResponse, reliq_ai::error::AiError> {
        self.chat(request).await
    }
}

/// Build the full 7-node DAG pipeline exercising all agents.
///
/// ```text
/// Explain ──┐
///           ├── Rules ──┐
///           │           ├── Trace ──┐
///           │           │           ├── DepAnalysis ──┐
///           │           │           │                 ├── RCA
///           │           │           │                 ├── Impact
/// ```
async fn run_full_pipeline() -> reliq_agents::runtime::ExecutionResult {
    let mut graph = DependencyGraph::new();
    let explain_node = NodeId::from("ExplainTask");
    let rules_node = NodeId::from("RulesTask");
    let trace_node = NodeId::from("TraceTask");
    let dep_node = NodeId::from("DepTask");
    let rca_node = NodeId::from("RcaTask");
    let impact_node = NodeId::from("ImpactTask");

    graph.nodes.insert(explain_node.clone());
    graph.nodes.insert(rules_node.clone());
    graph.nodes.insert(trace_node.clone());
    graph.nodes.insert(dep_node.clone());
    graph.nodes.insert(rca_node.clone());
    graph.nodes.insert(impact_node.clone());

    // Linear chain: Explain -> Rules -> Trace -> Dep
    graph.edges.push((explain_node.clone(), rules_node.clone()));
    graph.edges.push((rules_node.clone(), trace_node.clone()));
    graph.edges.push((trace_node.clone(), dep_node.clone()));

    // RCA depends on Dep (and transitively all upstream)
    graph.edges.push((dep_node.clone(), rca_node.clone()));

    // Impact depends on Dep (and transitively all upstream)
    graph.edges.push((dep_node.clone(), impact_node.clone()));

    let schedule = graph.topological_sort().unwrap();

    let mut tasks = BTreeMap::new();
    tasks.insert(
        explain_node.clone(),
        PlannedTask {
            task_id: explain_node.clone(),
            task: ExecutionTask {
                name: "Explain".to_string(),
                description: None,
            },
            capability: AgentCapability::Explain,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    tasks.insert(
        rules_node.clone(),
        PlannedTask {
            task_id: NodeId::from("1"),
            task: ExecutionTask {
                name: "Extract COBOL Rules".into(),
                description: None,
            },
            capability: AgentCapability::BusinessRuleExtraction,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    tasks.insert(
        trace_node.clone(),
        PlannedTask {
            task_id: NodeId::from("2"),
            task: ExecutionTask {
                name: "Trace Requirements".into(),
                description: None,
            },
            capability: AgentCapability::Trace,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    tasks.insert(
        dep_node.clone(),
        PlannedTask {
            task_id: dep_node.clone(),
            task: ExecutionTask {
                name: "Dep Analysis".to_string(),
                description: None,
            },
            capability: AgentCapability::DependencyAnalysis,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    tasks.insert(
        rca_node.clone(),
        PlannedTask {
            task_id: rca_node.clone(),
            task: ExecutionTask {
                name: "Root Cause Analysis".to_string(),
                description: None,
            },
            capability: AgentCapability::RootCause,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    tasks.insert(
        impact_node.clone(),
        PlannedTask {
            task_id: impact_node.clone(),
            task: ExecutionTask {
                name: "Impact Analysis".to_string(),
                description: None,
            },
            capability: AgentCapability::Impact,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );

    let plan = ExecutionPlan::new(graph, schedule, tasks);
    let context = ExecutionContext::new(plan);

    // Input includes upstream artifacts for synthesis agents (ADR-0039)
    let input = json!({
        "code": "fn main() {}",
        "explain_output": {"summary": "test"},
        "business_rules": {"rules": []},
        "requirement_traces": {"traces": []},
        "dependency_graph": {"edges": []},
        "symptom_description": "Batch job NIGHTLY fails intermittently"
    });

    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();

    let provider = Arc::new(ReplayMockProvider {
        canned_response: "{}".to_string(),
    });

    let executor = StageExecutor::new(Arc::new(registry), provider);
    let runtime = ExecutionRuntime::new(RuntimeConfig::default(), executor);

    let res = runtime.execute(context, &input).await;
    if res.state != reliq_agents::runtime::ExecutionState::Completed {
        panic!("Pipeline failed! State: {:?}", res.state);
    }
    res
}

// =============================================================================
// Positive Tests
// =============================================================================

#[tokio::test]
async fn test_golden_snapshots_and_replay() {
    let result1 = run_full_pipeline().await;
    let result2 = run_full_pipeline().await;

    assert_eq!(
        result1.state,
        reliq_agents::runtime::ExecutionState::Completed
    );
    assert_eq!(
        result2.state,
        reliq_agents::runtime::ExecutionState::Completed
    );

    // Normalize execution_id for snapshot and replay comparison determinism
    let mut manifest1 = result1.manifest.clone();
    let mut manifest2 = result2.manifest.clone();
    manifest1.execution_id = reliq_agents::manifest::ExecutionId::nil();
    manifest2.execution_id = reliq_agents::manifest::ExecutionId::nil();

    // Canonical bytes assertion for replay safety
    let bytes1 = serde_json::to_vec(&manifest1).unwrap();
    let bytes2 = serde_json::to_vec(&manifest2).unwrap();

    assert_eq!(
        bytes1, bytes2,
        "Replay determinism failed! Serialization is not byte-for-byte identical."
    );

    insta::assert_json_snapshot!(manifest1);
}

#[tokio::test]
async fn test_schema_evolution() {
    let explain_agent = ExplainProgramAgent::default();
    use reliq_agents::agent::Agent;
    let manifest = explain_agent.manifest();
    assert_eq!(manifest.schema_version, "1.0.0");
    assert_eq!(manifest.prompt_version, "1.0.0");
}

#[tokio::test]
async fn test_artifact_immutability() {
    let result = run_full_pipeline().await;
    assert_eq!(
        result.state,
        reliq_agents::runtime::ExecutionState::Completed
    );

    // Verify existing agents' artifacts
    let art = result
        .artifacts
        .get_content("ExplainTask:explanation")
        .expect("Explain artifact missing");
    assert_eq!(art["summary"], "Mock summary");

    // Verify Explain artifact manifest fields
    let explain_art = result
        .artifacts
        .get("ExplainTask:explanation")
        .expect("Explain artifact manifest missing");
    assert_ne!(
        explain_art.manifest.artifact_id,
        reliq_agents::manifest::ArtifactId::nil()
    );
    assert_eq!(explain_art.manifest.artifact_type, "explanation");
    assert_eq!(explain_art.manifest.producer_agent, "explain_program_agent");
    assert_eq!(explain_art.manifest.producer_version, "1.0.0");
    assert_eq!(
        explain_art.manifest.execution_id,
        result.manifest.execution_id
    );
    assert!(!explain_art.manifest.content_hash.is_empty());
    assert!(explain_art.manifest.parent_artifacts.is_empty()); // Explain is root node

    // Verify RCA artifact
    let rca = result
        .artifacts
        .get_content("RcaTask:root_cause_analysis")
        .expect("RCA artifact missing");
    assert_eq!(rca["target_id"], "PROG-1");
    assert_eq!(rca["overall_confidence_bps"], 9250);
    assert_eq!(rca["ranked_hypotheses"][0]["hypothesis_id"], "H1");
    assert_eq!(
        rca["ranked_hypotheses"][0]["source_breakdown"]["explain_bps"],
        9800
    );

    // Verify RCA artifact manifest fields
    let rca_art = result
        .artifacts
        .get("RcaTask:root_cause_analysis")
        .expect("RCA artifact manifest missing");
    assert_ne!(
        rca_art.manifest.artifact_id,
        reliq_agents::manifest::ArtifactId::nil()
    );
    assert_eq!(rca_art.manifest.artifact_type, "root_cause_analysis");
    assert_eq!(rca_art.manifest.producer_agent, "reliq_root_cause_analysis");
    assert_eq!(rca_art.manifest.producer_version, "1.0.0");
    assert_eq!(rca_art.manifest.execution_id, result.manifest.execution_id);
    assert!(!rca_art.manifest.content_hash.is_empty());

    // Check parent artifacts (RCA depends on DepTask in the test graph)
    assert!(
        rca_art
            .manifest
            .parent_artifacts
            .contains(&"DepTask:analysis".to_string())
    );

    // Verify Impact artifact
    let impact = result
        .artifacts
        .get_content("ImpactTask:impact_analysis")
        .expect("Impact artifact missing");
    assert_eq!(impact["target_id"], "PROG-1");
    assert_eq!(impact["total_impact_radius"], 4);
    assert_eq!(impact["overall_risk_bps"], 8800);
    assert_eq!(
        impact["affected_programs"][0]["propagation_path"][1]["artifact_type"],
        "Copybook"
    );
}

#[tokio::test]
async fn test_sdk_version_in_traces() {
    let result = run_full_pipeline().await;
    for trace in &result.manifest.traces {
        assert_eq!(
            trace.sdk_version,
            reliq_agents::manifest::SDK_VERSION,
            "All traces must record the SDK version"
        );
    }
}

#[tokio::test]
async fn test_manifest_trace_count() {
    let result = run_full_pipeline().await;
    // 6 agents in the pipeline: Explain, Rules, Trace, Dep, RCA, Impact
    assert_eq!(
        result.manifest.traces.len(),
        6,
        "Expected 6 traces (one per agent in the DAG)"
    );
}

// =============================================================================
// Capability Routing Tests
// =============================================================================

#[tokio::test]
async fn test_every_active_capability_has_exactly_one_builtin() {
    use reliq_agents::capability_matrix::{CAPABILITY_MATRIX, CapabilityStatus};

    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();

    for entry in CAPABILITY_MATRIX {
        if entry.status == CapabilityStatus::Active {
            let agents = registry.resolve(&entry.capability);
            assert_eq!(
                agents.len(),
                1,
                "Capability {:?} should have exactly one builtin implementation, found {}",
                entry.capability,
                agents.len()
            );
        }
    }
}

// =============================================================================
// Negative Tests
// =============================================================================

#[tokio::test]
async fn test_rca_rejects_missing_upstream_artifact() {
    use reliq_agents::agent::ContextBuilder;
    use reliq_agents::specialists::root_cause::context::RcaContextBuilder;

    let builder = RcaContextBuilder;

    // Missing all required upstream artifacts
    let input = json!({"code": "fn main() {}"});
    let result = builder.build_context(&input).await;
    assert!(
        result.is_err(),
        "RCA context builder must reject input missing required upstream artifacts"
    );
    let err_msg = result.unwrap_err().to_string();
    assert!(
        err_msg.contains("Missing required upstream artifact"),
        "Error message should identify the missing artifact: {err_msg}"
    );
}

#[tokio::test]
async fn test_rca_rejects_schema_version_mismatch() {
    use reliq_agents::agent::ContextBuilder;
    use reliq_agents::specialists::root_cause::context::RcaContextBuilder;

    let builder = RcaContextBuilder;

    // All artifacts present, but incompatible schema version
    let input = json!({
        "explain_output": {},
        "business_rules": {},
        "requirement_traces": {},
        "dependency_graph": {},
        "explain_schema_version": "2.0.0"
    });
    let result = builder.build_context(&input).await;
    assert!(
        result.is_err(),
        "RCA context builder must reject incompatible schema versions"
    );
    let err_msg = result.unwrap_err().to_string();
    assert!(
        err_msg.contains("Schema version mismatch"),
        "Error message should identify the mismatch: {err_msg}"
    );
}

#[tokio::test]
async fn test_impact_rejects_missing_dependency_graph() {
    use reliq_agents::agent::ContextBuilder;
    use reliq_agents::specialists::impact::context::ImpactContextBuilder;

    let builder = ImpactContextBuilder;
    let input = json!({"code": "fn main() {}"});
    let result = builder.build_context(&input).await;
    assert!(
        result.is_err(),
        "Impact context builder must reject input missing dependency_graph"
    );
}

#[tokio::test]
async fn test_invalid_dag_ordering_fails_execution() {
    // Create a DAG where RCA is scheduled BEFORE its dependency (Trace)
    let mut graph = DependencyGraph::new();
    let rca_node = NodeId::from("RcaTask");
    let trace_node = NodeId::from("TraceTask");

    graph.nodes.insert(rca_node.clone());
    graph.nodes.insert(trace_node.clone());

    // Correct edge: Trace -> RCA
    graph.edges.push((trace_node.clone(), rca_node.clone()));

    // Force an invalid schedule: RCA before Trace
    let invalid_schedule = vec![rca_node.clone(), trace_node.clone()];

    let mut tasks = BTreeMap::new();
    tasks.insert(
        rca_node.clone(),
        PlannedTask {
            task_id: rca_node.clone(),
            task: ExecutionTask {
                name: "RCA".to_string(),
                description: None,
            },
            capability: AgentCapability::RootCause,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    tasks.insert(
        trace_node.clone(),
        PlannedTask {
            task_id: trace_node.clone(),
            task: ExecutionTask {
                name: "Trace".to_string(),
                description: None,
            },
            capability: AgentCapability::Trace,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );

    let plan = ExecutionPlan::new(graph, invalid_schedule, tasks);
    let context = ExecutionContext::new(plan);
    // Input lacks upstream artifacts that RCA requires
    let input = json!({"code": "fn main() {}"});

    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();

    let provider = Arc::new(ReplayMockProvider {
        canned_response: "{}".to_string(),
    });

    let executor = StageExecutor::new(Arc::new(registry), provider);
    let runtime = ExecutionRuntime::new(RuntimeConfig::default(), executor);

    let result = runtime.execute(context, &input).await;

    // RCA should fail because it runs before Trace can produce its artifacts
    assert_eq!(
        result.state,
        reliq_agents::runtime::ExecutionState::Failed,
        "Execution should fail when RCA runs before its upstream dependencies"
    );
}
