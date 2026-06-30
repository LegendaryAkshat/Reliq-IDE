//! In-process API router — mirrors Python `api/server.py` + `api/ide_routes.py`.

mod index_cache;
mod router;

pub use router::dispatch;
