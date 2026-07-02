//! TN3270 terminal session via **s3270** script API.

mod connection;
mod ebcdic;
mod error;
mod ftp;
mod live_guard;
mod logon;
mod routes;
mod service;
mod session;
pub mod s3270;

pub use connection::{get_config, set_config as set_mainframe_config, MainframeConfig};
pub use error::TerminalError;
pub use ftp::MainframeFtp;
pub use live_guard::require_live_3270;
pub use logon::TsoLogon;
pub use routes::handle_terminal_route;
pub use service::TerminalService;
pub use session::{is_connected, open_ftp};
pub use s3270::{resolve_s3270_binary, wait_for_logon_screen, S3270Client, TerminalScreen, COLS, ROWS};

/// Creates a new terminal service instance.
pub fn create_service() -> TerminalService {
    TerminalService::new()
}
