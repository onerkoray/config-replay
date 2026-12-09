pub mod adapters;
pub mod canonicalize;
pub mod diff;
pub mod import;
pub mod input;
pub mod redact;
pub mod report;

/// The crate version, shown by the browser page.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
