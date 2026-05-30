// SPDX-License-Identifier: Apache-2.0

//! `nido-graphrag` -- Knowledge graph builder from seed text.
//!
//! Entity extraction, relation classification, petgraph persistence.
//! Ships an in-memory store in the public crate; durable backends are
//! added via the `GraphPersist` trait in a private overlay.

#![forbid(unsafe_code)]

pub mod backend;
pub mod builder;
pub mod cli;
pub mod inputs;
pub mod pipeline;
pub mod prompts;
pub mod schema;
pub mod store;
pub mod types;

/// Crate version reported by `version()` for service introspection.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the crate version.
pub fn version() -> &'static str {
    VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        assert!(!version().is_empty());
    }
}
