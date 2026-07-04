//! In-process API router — mirrors Python `api/server.py` + `api/ide_routes.py`.

#![allow(clippy::type_complexity)]
mod index_cache;
mod memory;
mod router;

pub use router::dispatch;
