// SPDX-License-Identifier: Apache-2.0

//! Core domain types for the knowledge graph.

use serde::{Deserialize, Serialize};

/// Classification of a graph node (entity).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    Person,
    Organization,
    Location,
    Event,
    Concept,
    Product,
    Other,
}

impl std::fmt::Display for NodeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NodeKind::Person => write!(f, "Person"),
            NodeKind::Organization => write!(f, "Organization"),
            NodeKind::Location => write!(f, "Location"),
            NodeKind::Event => write!(f, "Event"),
            NodeKind::Concept => write!(f, "Concept"),
            NodeKind::Product => write!(f, "Product"),
            NodeKind::Other => write!(f, "Other"),
        }
    }
}

/// Parse a `NodeKind` from its canonical string representation.
pub fn parse_node_kind(s: &str) -> anyhow::Result<NodeKind> {
    match s {
        "Person" => Ok(NodeKind::Person),
        "Organization" => Ok(NodeKind::Organization),
        "Location" => Ok(NodeKind::Location),
        "Event" => Ok(NodeKind::Event),
        "Concept" => Ok(NodeKind::Concept),
        "Product" => Ok(NodeKind::Product),
        "Other" => Ok(NodeKind::Other),
        _ => anyhow::bail!("unknown NodeKind: {s}"),
    }
}

/// Classification of a graph edge (relation).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeKind {
    Influences,
    Owns,
    PartOf,
    LocatedIn,
    CollaboratesWith,
    CompetesWith,
    Causes,
    WorksFor,
    RelatedTo,
    Other,
}

impl std::fmt::Display for EdgeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EdgeKind::Influences => write!(f, "Influences"),
            EdgeKind::Owns => write!(f, "Owns"),
            EdgeKind::PartOf => write!(f, "PartOf"),
            EdgeKind::LocatedIn => write!(f, "LocatedIn"),
            EdgeKind::CollaboratesWith => write!(f, "CollaboratesWith"),
            EdgeKind::CompetesWith => write!(f, "CompetesWith"),
            EdgeKind::Causes => write!(f, "Causes"),
            EdgeKind::WorksFor => write!(f, "WorksFor"),
            EdgeKind::RelatedTo => write!(f, "RelatedTo"),
            EdgeKind::Other => write!(f, "Other"),
        }
    }
}

/// Parse an `EdgeKind` from its canonical string representation.
pub fn parse_edge_kind(s: &str) -> anyhow::Result<EdgeKind> {
    match s {
        "Influences" => Ok(EdgeKind::Influences),
        "Owns" => Ok(EdgeKind::Owns),
        "PartOf" => Ok(EdgeKind::PartOf),
        "LocatedIn" => Ok(EdgeKind::LocatedIn),
        "CollaboratesWith" => Ok(EdgeKind::CollaboratesWith),
        "CompetesWith" => Ok(EdgeKind::CompetesWith),
        "Causes" => Ok(EdgeKind::Causes),
        "WorksFor" => Ok(EdgeKind::WorksFor),
        "RelatedTo" => Ok(EdgeKind::RelatedTo),
        "Other" => Ok(EdgeKind::Other),
        _ => anyhow::bail!("unknown EdgeKind: {s}"),
    }
}

/// A node in the knowledge graph — represents an extracted entity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    pub label: String,
    pub attrs: serde_json::Value,
}

/// An edge in the knowledge graph — represents a classified relation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Edge {
    pub kind: EdgeKind,
    pub weight: f64,
    pub attrs: serde_json::Value,
}

/// Input seed for graph construction.
#[derive(Debug, Clone)]
pub struct SeedInput {
    pub source_kind: String,
    pub source_uri: Option<String>,
    pub raw_text: String,
}
