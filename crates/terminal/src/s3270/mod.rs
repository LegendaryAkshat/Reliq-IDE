//! TN3270 via **s3270 script API** — one persistent `s3270.exe -script` per IDE session.

mod api;
mod client;
pub mod screen;

pub use api::PersistentSession;
pub use client::{S3270Client, wait_for_logon_screen};
pub use screen::{COLS, ROWS, TerminalScreen};
