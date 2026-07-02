//! TN3270 via **s3270** script API (bundled headless x3270 engine).

mod client;
mod driver;
pub mod screen;

pub use client::{wait_for_logon_screen, S3270Client};
pub use driver::resolve_s3270_binary;
pub use screen::{TerminalScreen, COLS, ROWS};
