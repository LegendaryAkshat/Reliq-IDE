//! Source viewer — outline symbols and HTML viewer (mirrors highlighter / flow viewers).

mod outline;
mod html;

pub use outline::get_outline_symbols;
pub use html::build_viewer_html;
