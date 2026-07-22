#![allow(clippy::too_many_arguments)]
#![allow(clippy::unnecessary_sort_by)]
#![allow(unused)]
//! IR platform — search, entry points, impact analysis (mirrors `ir_platform/`).
mod clones;
mod data_flow;
mod dead_code;
mod entry_points;
mod field_impact;
mod impact;
mod scoring;
mod search;
mod semantic_ir;

pub use clones::analyze_clones;
pub use data_flow::program_data_flow;
pub use dead_code::analyze_dead_code;
pub use entry_points::discover_entry_points;
pub use field_impact::analyze_field_impact;
pub use impact::analyze_impact;
pub use scoring::{
    business_score, compute_confidence, confidence_label, entity_ai_confidence, entry_score,
    impact_score, simple_semantic_similarity, technical_summary,
};
pub use search::{expand_query_terms, search_business_logic};
pub use semantic_ir::{
    build_semantic_ir, build_semantic_ir_store, ir_for_query, load_semantic_ir_store,
};
