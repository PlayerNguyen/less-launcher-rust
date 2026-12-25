//! Blocking HTTP client shared by Less Launcher packages.
//!
//! Provides small metadata JSON/text requests, form posts for OAuth-style flows, bearer-authenticated
//! JSON fetches and streaming download responses. Never call these methods from the UI thread.

mod client;

pub use client::HttpClient;
