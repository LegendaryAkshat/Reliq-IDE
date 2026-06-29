//! IR platform — search, entry points, impact analysis (mirrors `ir_platform/`).

mod search;
mod entry_points;
mod impact;
mod semantic_ir;

pub use search::search_business_logic;
pub use entry_points::discover_entry_points;
pub use impact::analyze_impact;
pub use semantic_ir::build_semantic_ir;
