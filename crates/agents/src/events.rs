use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type EventId = String;
pub type StageId = String;
pub type TaskId = String;

/// Represents the various types of lifecycle events emitted by the execution runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionEventType {
    ExecutionStarted,
    StageStarted,
    TaskStarted,
    PromptBuilt,
    ProviderCalled,
    ResponseReceived,
    TaskCompleted,
    StageCompleted,
    ExecutionCompleted,

    // Failure events
    ProviderFailed(String),
    TaskRetrying(usize),
    TaskRetrySucceeded(usize),
    TaskFailed(String),
    ExecutionCancelled,
    ExecutionTimedOut,
    HookFailed(String),
}

/// An immutable record of a lifecycle event during execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionEvent {
    pub event_id: EventId,
    pub timestamp: DateTime<Utc>,
    pub event_type: ExecutionEventType,
    pub stage: Option<StageId>,
    pub task: Option<TaskId>,
}

impl ExecutionEvent {
    pub fn new(
        event_type: ExecutionEventType,
        stage: Option<StageId>,
        task: Option<TaskId>,
    ) -> Self {
        Self {
            event_id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            event_type,
            stage,
            task,
        }
    }
}

/// Synchronous hook executed at deterministic lifecycle points.
#[async_trait::async_trait]
pub trait ExecutionHook: Send + Sync {
    async fn before_execution(&self) -> Result<(), anyhow::Error> {
        Ok(())
    }
    async fn before_stage(&self, _stage: &StageId) -> Result<(), anyhow::Error> {
        Ok(())
    }
    async fn after_stage(&self, _stage: &StageId) -> Result<(), anyhow::Error> {
        Ok(())
    }
    async fn after_execution(&self) -> Result<(), anyhow::Error> {
        Ok(())
    }
    async fn on_task_retrying(
        &self,
        _stage: &StageId,
        _attempt: usize,
    ) -> Result<(), anyhow::Error> {
        Ok(())
    }
    async fn on_task_retry_succeeded(
        &self,
        _stage: &StageId,
        _attempt: usize,
    ) -> Result<(), anyhow::Error> {
        Ok(())
    }
    async fn on_task_failed(&self, _stage: &StageId, _error: &str) -> Result<(), anyhow::Error> {
        Ok(())
    }
}
