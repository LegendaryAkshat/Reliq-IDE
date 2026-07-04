pub mod business_rules;
pub mod control_flow;
pub mod data_flow;
pub mod error_flow;
pub mod flow_layout;

pub use business_rules::{BusinessRule, extract_business_rules};
pub use control_flow::{
    build_thru_sequential_edges, collect_goto_edges, collect_perform_targets,
    collect_thru_endpoints, compute_falls_through, expand_thru_range, paragraph_blocks_fallthrough,
    paragraph_index, resolve_visible_paragraph,
};
pub use data_flow::{DataLineageGraph, LineageEdge, build_data_lineage};
pub use error_flow::{ErrorFlowGraph, build_error_flow};
pub use flow_layout::{
    FlowLayoutHints, PerformBlock, assign_perform_lanes, build_flow_layout_hints,
    classify_paragraph_shape, classify_resource_shape, collect_block_starts,
    collect_hidden_paragraphs, collect_perform_blocks, find_dispatcher, perform_lane,
    plan_vertical_positions,
};
