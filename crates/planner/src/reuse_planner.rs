//! Reuse planning: a pure translation pass over an [`crate::plan::ExecutionPlan`].
//!
//! # Invariant
//! `plan_reuse` only ever sets each task's [`crate::task::ExecutionTaskMode`].
//! It MUST NOT change the DAG, dependencies, schedule, stages, task ordering,
//! task ids, or capability routing. This keeps reuse decisions fully separable
//! from planning.
//!
//! # Cache policy (ADR-0043)
//! - Lookup hit  -> [`crate::task::ExecutionTaskMode::Reuse`] with the cached artifact id.
//! - Lookup miss -> [`crate::task::ExecutionTaskMode::Execute`]. After execution completes,
//!   the runtime persists the produced artifact via the memory facade, so future
//!   lookups with the same fingerprint will hit. This "execute + persist" default
//!   is what makes the cache self-populating.

use std::collections::BTreeMap;
use std::time::Instant;

use crate::fingerprint::ExecutionFingerprint;
use crate::graph::NodeId;
use crate::plan::ExecutionPlan;
use crate::task::ExecutionTaskMode;
use crate::traits::ReuseLookup;

/// Structured report describing the outcome of a reuse planning pass.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReusePlanningReport {
    /// Number of tasks switched to reuse.
    pub tasks_reused: usize,
    /// Number of tasks that will execute.
    pub tasks_executed: usize,
    /// Number of tasks marked skip.
    pub tasks_skipped: usize,
    /// Number of fingerprints that missed the cache.
    pub fingerprint_misses: usize,
    /// Total wall-clock time spent performing lookups.
    pub lookup_latency_ms: u64,
}

/// A stateless reuse planner.
pub struct ReusePlanner;

impl ReusePlanner {
    /// Rewrites task modes based on fingerprint cache lookups.
    ///
    /// `fingerprints` maps a task's node id to its precomputed
    /// [`ExecutionFingerprint`]. Fingerprint computation is intentionally a
    /// separate concern; this pass only translates lookup results into modes.
    /// Tasks without a fingerprint are left as [`crate::task::ExecutionTaskMode::Execute`].
    #[must_use]
    pub fn plan_reuse(
        mut plan: ExecutionPlan,
        fingerprints: &BTreeMap<NodeId, ExecutionFingerprint>,
        lookup: &dyn ReuseLookup,
    ) -> (ExecutionPlan, ReusePlanningReport) {
        let mut report = ReusePlanningReport::default();
        let start = Instant::now();

        for (node_id, task) in &mut plan.tasks {
            match &task.mode {
                ExecutionTaskMode::Skip => {
                    report.tasks_skipped += 1;
                    continue;
                }
                ExecutionTaskMode::Reuse { .. } => {
                    // Preserve any pre-set reuse decision.
                    report.tasks_reused += 1;
                    continue;
                }
                ExecutionTaskMode::Execute => {}
            }

            if let Some(fingerprint) = fingerprints.get(node_id) {
                task.fingerprint = Some(fingerprint.clone());
                if let Some(artifact_id) = lookup.lookup(fingerprint) {
                    task.mode = ExecutionTaskMode::Reuse { artifact_id };
                    report.tasks_reused += 1;
                    continue;
                }
                report.fingerprint_misses += 1;
            }
            report.tasks_executed += 1;
        }

        report.lookup_latency_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        (plan, report)
    }
}
