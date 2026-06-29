//! TSO/ISPF terminal session simulator (mirrors terminal routes in Python IDE).

mod error;
mod service;
mod session;
mod routes;

pub use error::TerminalError;
pub use service::TerminalService;
pub use routes::handle_terminal_route;

/// Creates a new terminal service instance.
pub fn create_service() -> TerminalService {
    TerminalService::new()
}
