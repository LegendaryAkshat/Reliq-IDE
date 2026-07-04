//! Fingerprint and reuse-planner unit tests.

use std::collections::{BTreeMap, BTreeSet};

use reliq_core::artifacts::{ArtifactId, CanonicalSerialize, PlanHash};
use reliq_core::versions::{CanonicalFingerprint, ExecutionFingerprintId};
use reliq_planner::fingerprint::{
    ExecutionFingerprint, ExecutionFingerprintBuilder, FingerprintKnowledgeSnapshot,
};
use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::reuse_planner::ReusePlanner;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};
use reliq_planner::traits::ReuseLookup;

struct Bytes(Vec<u8>);
impl CanonicalSerialize for Bytes {
    fn canonical_bytes(&self) -> Vec<u8> {
        self.0.clone()
    }
}

fn base_builder() -> ExecutionFingerprintBuilder {
    ExecutionFingerprintBuilder::new()
        .program_hash("prog".into())
        .retrieval_context_hash("ctx".into())
        .planner_version("1.0.0".into())
        .planner_config_hash("cfg".into())
        .plan_hash(PlanHash::compute(&Bytes(vec![1, 2, 3])))
        .prompt_version("1.0.0".into())
        .schema_version("1.0.0".into())
        .sdk_version("1.0.0".into())
        .provider_version("1.0.0".into())
        .knowledge_snapshot(FingerprintKnowledgeSnapshot {
            version: "1".into(),
            canonicalizer_version: "1".into(),
            deduplicator_version: "1".into(),
            embedding_provider_version: "1".into(),
        })
}

/// A lookup that returns a fixed artifact for a specific fingerprint id.
struct SingleHitLookup {
    target: ExecutionFingerprintId,
    artifact_id: ArtifactId,
}

impl ReuseLookup for SingleHitLookup {
    fn lookup(&self, fingerprint: &ExecutionFingerprint) -> Option<ArtifactId> {
        if fingerprint.to_id() == self.target {
            Some(self.artifact_id)
        } else {
            None
        }
    }
}

struct NeverHitLookup;
impl ReuseLookup for NeverHitLookup {
    fn lookup(&self, _fingerprint: &ExecutionFingerprint) -> Option<ArtifactId> {
        None
    }
}

fn task(name: &str, cap: AgentCapability) -> PlannedTask {
    PlannedTask {
        task_id: NodeId::from(name),
        task: ExecutionTask {
            name: name.to_string(),
            description: None,
        },
        capability: cap,
        mode: ExecutionTaskMode::Execute,
        fingerprint: None,
    }
}

fn two_task_plan() -> ExecutionPlan {
    let mut graph = DependencyGraph::new();
    graph.nodes.insert(NodeId::from("A"));
    graph.nodes.insert(NodeId::from("B"));
    graph.edges.push((NodeId::from("A"), NodeId::from("B")));
    let schedule = graph.topological_sort().unwrap();

    let mut tasks = BTreeMap::new();
    tasks.insert(NodeId::from("A"), task("A", AgentCapability::Explain));
    tasks.insert(NodeId::from("B"), task("B", AgentCapability::Impact));
    ExecutionPlan::new(graph, schedule, tasks)
}

#[test]
fn identical_fingerprints_are_deterministic() {
    let a = base_builder().build().unwrap();
    let b = base_builder().build().unwrap();
    assert_eq!(a, b);
    assert_eq!(a.to_id(), b.to_id());
    // Recomputing the id is stable.
    assert_eq!(a.to_id(), a.fingerprint_id());
}

#[test]
fn changing_any_field_invalidates_fingerprint() {
    let base = base_builder().build().unwrap();
    let base_id = base.to_id();

    let variants = [
        base_builder().program_hash("other".into()).build().unwrap(),
        base_builder()
            .retrieval_context_hash("other".into())
            .build()
            .unwrap(),
        base_builder()
            .planner_version("2.0.0".into())
            .build()
            .unwrap(),
        base_builder()
            .planner_config_hash("other".into())
            .build()
            .unwrap(),
        base_builder()
            .plan_hash(PlanHash::compute(&Bytes(vec![9, 9, 9])))
            .build()
            .unwrap(),
        base_builder()
            .prompt_version("2.0.0".into())
            .build()
            .unwrap(),
        base_builder()
            .schema_version("2.0.0".into())
            .build()
            .unwrap(),
        base_builder().sdk_version("2.0.0".into()).build().unwrap(),
        base_builder()
            .provider_version("2.0.0".into())
            .build()
            .unwrap(),
        base_builder()
            .knowledge_snapshot(FingerprintKnowledgeSnapshot {
                version: "2".into(),
                canonicalizer_version: "1".into(),
                deduplicator_version: "1".into(),
                embedding_provider_version: "1".into(),
            })
            .build()
            .unwrap(),
    ];

    for v in &variants {
        assert_ne!(v.to_id(), base_id, "a changed field must change the id");
    }
}

#[test]
fn builder_reports_missing_field() {
    let err = ExecutionFingerprintBuilder::new()
        .program_hash("prog".into())
        .build();
    assert!(err.is_err());
}

#[test]
fn reuse_planner_maps_hit_to_reuse() {
    let plan = two_task_plan();
    let fp_a = base_builder()
        .program_hash("A-prog".into())
        .build()
        .unwrap();
    let fp_b = base_builder()
        .program_hash("B-prog".into())
        .build()
        .unwrap();

    let mut fingerprints = BTreeMap::new();
    fingerprints.insert(NodeId::from("A"), fp_a.clone());
    fingerprints.insert(NodeId::from("B"), fp_b);

    let artifact_id = ArtifactId::new();
    let lookup = SingleHitLookup {
        target: fp_a.to_id(),
        artifact_id,
    };

    let (out, report) = ReusePlanner::plan_reuse(plan, &fingerprints, &lookup);

    assert_eq!(
        out.tasks[&NodeId::from("A")].mode,
        ExecutionTaskMode::Reuse { artifact_id }
    );
    assert_eq!(
        out.tasks[&NodeId::from("B")].mode,
        ExecutionTaskMode::Execute
    );
    assert_eq!(report.tasks_reused, 1);
    assert_eq!(report.tasks_executed, 1);
    assert_eq!(report.fingerprint_misses, 1);
    assert_eq!(report.tasks_skipped, 0);
}

#[test]
fn reuse_planner_does_not_modify_dag() {
    let plan = two_task_plan();
    let before_nodes: BTreeSet<_> = plan.graph.nodes.iter().cloned().collect();
    let before_edges = plan.graph.edges.clone();
    let before_schedule = plan.schedule.clone();
    let before_ids: Vec<_> = plan.tasks.keys().cloned().collect();

    let fingerprints = BTreeMap::new();
    let (out, _report) = ReusePlanner::plan_reuse(plan, &fingerprints, &NeverHitLookup);

    let after_nodes: BTreeSet<_> = out.graph.nodes.iter().cloned().collect();
    assert_eq!(before_nodes, after_nodes);
    assert_eq!(before_edges, out.graph.edges);
    assert_eq!(before_schedule, out.schedule);
    assert_eq!(before_ids, out.tasks.keys().cloned().collect::<Vec<_>>());
    // Capability routing is untouched.
    assert_eq!(
        out.tasks[&NodeId::from("A")].capability,
        AgentCapability::Explain
    );
}

#[test]
fn reuse_planner_preserves_preset_skip() {
    let mut plan = two_task_plan();
    plan.tasks.get_mut(&NodeId::from("A")).unwrap().mode = ExecutionTaskMode::Skip;

    let fingerprints = BTreeMap::new();
    let (out, report) = ReusePlanner::plan_reuse(plan, &fingerprints, &NeverHitLookup);
    assert_eq!(out.tasks[&NodeId::from("A")].mode, ExecutionTaskMode::Skip);
    assert_eq!(report.tasks_skipped, 1);
}
