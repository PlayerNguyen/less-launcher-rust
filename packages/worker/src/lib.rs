//! Native Rust worker utilities for Less Launcher.
//!
//! The crate is dependency-free and builds on `std::thread::scope` for structured concurrency.
//! See [`worker_pool`] for the scoped [`WorkerPool`] implementation.

pub mod worker_pool;

pub use worker_pool::{
    DEFAULT_MAX_WORKERS, WorkerPool, default_worker_pool, worker_pool,
};
