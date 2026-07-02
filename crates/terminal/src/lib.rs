//! TN3270 terminal session and mainframe FTP connectivity.

mod connection;
mod error;
mod ftp;
mod routes;
mod service;
mod session;
pub mod tn3270;

pub use connection::{get_config, set_config as set_mainframe_config, MainframeConfig};
pub use error::TerminalError;
pub use ftp::MainframeFtp;
pub use routes::handle_terminal_route;
pub use service::TerminalService;
pub use session::{is_connected, open_ftp};
pub use tn3270::{Screen3270, Tn3270Client, COLS, ROWS};

/// Creates a new terminal service instance.
pub fn create_service() -> TerminalService {
    TerminalService::new()
}
