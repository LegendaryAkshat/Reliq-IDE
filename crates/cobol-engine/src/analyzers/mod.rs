pub mod business_rules;
pub mod control_flow;
pub mod data_flow;
pub mod error_flow;
pub mod flow_layout;

pub use business_rules::{extract_business_rules, BusinessRule};
pub use control_flow::{
    build_thru_sequential_edges, collect_goto_edges, collect_perform_targets,
    collect_thru_endpoints, compute_falls_through, expand_thru_range, paragraph_blocks_fallthrough,
    paragraph_index, resolve_visible_paragraph,
};
pub use data_flow::{build_data_lineage, DataLineageGraph, LineageEdge};
pub use error_flow::{build_error_flow, ErrorFlowGraph};
pub use flow_layout::{
    assign_perform_lanes, build_flow_layout_hints, classify_paragraph_shape, classify_resource_shape,
    collect_block_starts, collect_hidden_paragraphs, collect_perform_blocks, find_dispatcher,
    perform_lane, plan_vertical_positions, FlowLayoutHints, PerformBlock,
};
