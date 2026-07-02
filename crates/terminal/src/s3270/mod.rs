//! TN3270 via **s3270 script API** — one persistent `s3270.exe -script` per IDE session.

mod api;
mod client;
pub mod screen;

pub use api::PersistentSession;
pub use client::{wait_for_logon_screen, S3270Client};
pub use screen::{TerminalScreen, COLS, ROWS};
