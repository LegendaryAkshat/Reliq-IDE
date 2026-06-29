//! Mock mainframe runtime (mirrors `api/mock_runtime.py`).

mod mock;

pub use mock::MockRuntime;

pub fn create_runtime() -> MockRuntime {
    MockRuntime::new()
}
