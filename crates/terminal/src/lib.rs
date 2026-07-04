//! TN3270 terminal session via **s3270** script API.

mod connection;
mod ebcdic;
mod error;
mod ftp;
mod live_guard;
mod live_poll;
mod logon;
mod routes;
pub mod s3270;
mod service;
mod session;

pub use connection::{MainframeConfig, get_config, set_config as set_mainframe_config};
pub use error::TerminalError;
pub use ftp::MainframeFtp;
pub use live_guard::require_live_3270;
pub use live_poll::{
    STALL_LIMIT, StallGuard, dump_screen, poll_route_unlocked, screen_stall_reason,
};
pub use logon::TsoLogon;
pub use routes::handle_terminal_route;
pub use s3270::{
    COLS, PersistentSession, ROWS, S3270Client, TerminalScreen, wait_for_logon_screen,
};
pub use service::TerminalService;
pub use session::{is_connected, open_ftp};

/// Creates a new terminal service instance.
pub fn create_service() -> TerminalService {
    TerminalService::new()
}
