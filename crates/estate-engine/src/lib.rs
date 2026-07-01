//! Full estate analyzer with COBOL/JCL engines, SQLite cache, and background jobs.

mod adapters;
mod analyzer;
mod estate_jobs;
mod registry;

pub use analyzer::{
    load_or_build_estate, recompute_stats, EstateAnalyzer, PartialSnapshotCallback, ProgressCallback,
};
pub use estate_jobs::{
    get_build_job, is_building, load_store_from_disk, start_estate_build, EstateBuildJob,
};
pub use registry::{analyzable_extensions, engine_for_extension};
