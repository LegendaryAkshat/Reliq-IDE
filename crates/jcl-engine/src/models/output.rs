//! Structured analysis output.

use serde::{Deserialize, Serialize};

use super::ast::{JobNode, ProcNode};
use super::graph::JCLGraph;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StepSummary {
    pub step: String,
    pub launcher: Option<String>,
    pub program: Option<String>,
    pub proc: Option<String>,
    pub psb: Option<String>,
    pub db2_plan: Option<String>,
    pub utility: Option<String>,
    pub datasets: Vec<String>,
    pub produces: Vec<String>,
    pub consumes: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JobSummary {
    pub job: String,
    pub source_file: String,
    pub steps: Vec<StepSummary>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub jobs: Vec<JobNode>,
    pub procs: Vec<ProcNode>,
    pub summaries: Vec<JobSummary>,
    pub graph: JCLGraph,
    pub errors: Vec<String>,
}
