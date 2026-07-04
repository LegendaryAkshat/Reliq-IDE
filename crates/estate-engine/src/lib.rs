//! Full estate analyzer with COBOL/JCL engines, SQLite cache, and background jobs.

mod adapters;
mod analyzer;
mod estate_jobs;
mod registry;

pub use analyzer::{
    EstateAnalyzer, PartialSnapshotCallback, ProgressCallback, load_or_build_estate,
    recompute_stats,
};
pub use estate_jobs::{
    EstateBuildJob, get_build_job, is_building, load_store_from_disk, start_estate_build,
};
pub use registry::{analyzable_extensions, engine_for_extension};
