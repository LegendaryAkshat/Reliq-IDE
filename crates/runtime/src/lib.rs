//! Mainframe runtime abstraction.
//!
//! Two implementations back the jobs, spool, connection, and dataset-ACL
//! surfaces exposed by the API router:
//!
//! * [`MockRuntime`] — deterministic, offline simulation (mirrors the Python
//!   `api/mock_runtime.py`). Used by default so the IDE is fully functional
//!   without any external infrastructure.
//! * [`MainframeApiRuntime`] — a real HTTP adapter that talks to a z/OS
//!   operations gateway (JES / TSO / dataset services). Selected at runtime
//!   when `RELIQ_USE_MAINFRAME_API` is enabled and `RELIQ_MAINFRAME_API_URL`
//!   is configured. Only the endpoint and credentials are configurable; the
//!   adapter itself is a complete implementation.

use std::path::Path;

use serde_json::Value;

mod mainframe;
mod mock;

pub use mainframe::{MainframeApiRuntime, MainframeConfig};
pub use mock::MockRuntime;

/// The operations surface shared by every runtime backend.
///
/// All methods return plain JSON [`Value`]s so the API router can forward them
/// to the frontend unchanged. Implementations must be cheap to construct: the
/// router calls [`create_runtime`] once per request.
pub trait MainframeRuntime: Send + Sync {
    /// List the connection profiles known to this runtime.
    fn list_connections(&self) -> Vec<Value>;

    /// Establish (or validate) a session for the given connection profile.
    fn connect(&self, connection_id: &str) -> Value;

    /// Enrich a JCL-job estate entity with live/simulated JES metadata.
    ///
    /// `index` is the job's position in the estate listing and is used by the
    /// mock backend to keep deterministic jobs stable.
    fn enrich_job(&self, job_entity: &Value, index: usize) -> Value;

    /// Aggregate pipeline stage counts across a list of enriched jobs.
    fn pipeline_counts(&self, jobs: &[Value]) -> Value;

    /// Produce the spool (JES log + SYSOUT) for a job.
    ///
    /// `source_file` / `root` allow the backend to include the submitted JCL
    /// from the local workspace when the runtime cannot supply it directly.
    fn generate_spool(
        &self,
        job_name: &str,
        source_file: Option<&str>,
        root: Option<&Path>,
    ) -> Value;

    /// Resubmit a job, returning the new job identifier and status.
    fn rerun_job(&self, job_id: &str) -> Value;

    /// Return the access-control entries for a dataset.
    fn dataset_permissions(&self, dataset_name: &str) -> Value;
}

/// Build the runtime backend selected by the current environment.
///
/// Returns a [`MainframeApiRuntime`] when a mainframe gateway is configured
/// (`RELIQ_USE_MAINFRAME_API` truthy **and** `RELIQ_MAINFRAME_API_URL` set),
/// otherwise the deterministic [`MockRuntime`].
pub fn create_runtime() -> Box<dyn MainframeRuntime> {
    match MainframeConfig::from_env() {
        Some(config) => Box::new(MainframeApiRuntime::new(config)),
        None => Box::new(MockRuntime::new()),
    }
}
