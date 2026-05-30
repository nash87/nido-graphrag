// SPDX-License-Identifier: Apache-2.0

//! In-memory persistence layer for [`petgraph::Graph`] knowledge graphs.
//!
//! The upstream implementation used PostgreSQL. This public fork ships an
//! in-memory store; a private overlay can implement the `GraphPersist` trait
//! to add durable storage.

use crate::types::{Edge, Node};
use petgraph::graph::Graph;

/// Trait for pluggable graph persistence. Default impl is in-memory only.
pub trait GraphPersist: Send + Sync {
    fn save(&self, _graph: &Graph<Node, Edge>) -> anyhow::Result<()> {
        Ok(())
    }
    fn load(&self) -> anyhow::Result<Option<Graph<Node, Edge>>> {
        Ok(None)
    }
}

/// In-memory store that satisfies the trait.
#[derive(Debug, Default, Clone)]
pub struct MemStore;

impl GraphPersist for MemStore {}
