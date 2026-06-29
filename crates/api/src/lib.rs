//! In-process API router — mirrors Python `api/server.py` + `api/ide_routes.py`.

mod router;

pub use router::dispatch;
