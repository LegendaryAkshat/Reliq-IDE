use serde_json::Value;

use crate::session::TerminalHandler;

pub fn handle_terminal_route(action: &str, body: Option<Value>) -> Result<Value, String> {
    TerminalHandler::new().handle(action, body)
}
