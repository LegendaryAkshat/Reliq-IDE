//! In-process API router — mirrors Python `api/server.py` + `api/ide_routes.py`.

#![allow(clippy::type_complexity)]
pub mod index_cache;
mod investigations;
mod memory;
pub mod router;

pub use router::dispatch;
