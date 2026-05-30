// SPDX-License-Identifier: Apache-2.0

//! Export bridge from transient `petgraph` builder output to durable KG snapshots.
//!
//! This is the narrow seam between extraction and durable storage: builder
//! output stays in-memory until callers explicitly save the converted snapshot
//! through a [`nido_knowledge_graph::KgStore`].

use nido_knowledge_graph::{
    Edge as KgEdge, EdgeKind as KgEdgeKind, GraphSnapshot, KgStore, KgStoreError, Node as KgNode,
    NodeKind as KgNodeKind, SnapshotMeta,
};
use petgraph::graph::Graph;
use petgraph::visit::EdgeRef;
use serde::Serialize;
use serde_json::Value;

use crate::types::{Edge, EdgeKind, Node, NodeKind};

/// Review result for a local graph snapshot before any runtime adoption.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SnapshotReview {
    pub local_snapshot_ready: bool,
    pub ready_for_runtime_exposure: bool,
    pub runtime_ingest_allowed: bool,
    pub graph_query_allowed: bool,
    pub retrieval_allowed: bool,
    pub public_release_export_allowed: bool,
    pub mutation_allowed: bool,
    pub checked_nodes: usize,
    pub checked_edges: usize,
    pub missing_evidence: Vec<String>,
    pub review_required_reasons: Vec<String>,
}

/// Convert a transient `nido-graphrag` graph into a durable KG snapshot.
pub fn graph_to_snapshot(graph: &Graph<Node, Edge>, source: Option<String>) -> GraphSnapshot {
    let nodes = graph
        .node_indices()
        .map(|idx| {
            let node = &graph[idx];
            KgNode {
                id: node.id.clone(),
                kind: map_node_kind(&node.kind),
                label: node.label.clone(),
                attrs: node.attrs.clone(),
            }
        })
        .collect::<Vec<_>>();

    let edges = graph
        .edge_references()
        .map(|edge| {
            let src = graph[edge.source()].id.clone();
            let dst = graph[edge.target()].id.clone();
            let weight = edge.weight();
            KgEdge {
                src,
                dst,
                kind: map_edge_kind(&weight.kind),
                weight: weight.weight,
                attrs: weight.attrs.clone(),
            }
        })
        .collect::<Vec<_>>();

    GraphSnapshot {
        meta: SnapshotMeta {
            version: 1,
            created_at: None,
            source,
            entity_count: nodes.len(),
            relation_count: edges.len(),
        },
        nodes,
        edges,
    }
}

/// Persist a graph into a configured KG store after converting it to a snapshot.
pub fn save_graph_snapshot<S: KgStore + ?Sized>(
    store: &S,
    graph: &Graph<Node, Edge>,
    source: Option<String>,
) -> Result<GraphSnapshot, KgStoreError> {
    let snapshot = graph_to_snapshot(graph, source);
    store.save(&snapshot)?;
    Ok(snapshot)
}

/// Check whether a local snapshot has the provenance fields required for review.
///
/// Passing this review only means the local JSON snapshot is inspectable. It
/// does not authorize runtime ingest, retrieval, graph query, or BFF/UI claims.
pub fn review_snapshot(snapshot: &GraphSnapshot) -> SnapshotReview {
    let mut missing_evidence = Vec::new();

    if snapshot
        .meta
        .source
        .as_ref()
        .is_none_or(|source| source.trim().is_empty())
    {
        missing_evidence.push("meta.source".into());
    }
    if snapshot.meta.entity_count != snapshot.nodes.len() {
        missing_evidence.push("meta.entity_count_matches_nodes".into());
    }
    if snapshot.meta.relation_count != snapshot.edges.len() {
        missing_evidence.push("meta.relation_count_matches_edges".into());
    }
    if snapshot.nodes.is_empty() {
        missing_evidence.push("nodes.non_empty".into());
    }
    if snapshot.edges.is_empty() {
        missing_evidence.push("edges.non_empty".into());
    }

    for (idx, node) in snapshot.nodes.iter().enumerate() {
        for field in REQUIRED_PROVENANCE_FIELDS {
            if !has_string_attr(&node.attrs, field) {
                missing_evidence.push(format!("nodes[{idx}].attrs.{field}"));
            }
        }
        if !allowed_epistemology(&node.attrs) {
            missing_evidence.push(format!("nodes[{idx}].attrs.epistemology_allowed"));
        }
    }

    for (idx, edge) in snapshot.edges.iter().enumerate() {
        for field in REQUIRED_PROVENANCE_FIELDS {
            if !has_string_attr(&edge.attrs, field) {
                missing_evidence.push(format!("edges[{idx}].attrs.{field}"));
            }
        }
        if !allowed_epistemology(&edge.attrs) {
            missing_evidence.push(format!("edges[{idx}].attrs.epistemology_allowed"));
        }
    }

    let mut review_required_reasons = vec![
        "local snapshot only; runtime graph service is not wired".into(),
        "eval and browser proof are required before BFF/UI claim serving".into(),
        "redaction, license, and legal review are required before public export".into(),
    ];
    if !missing_evidence.is_empty() {
        review_required_reasons.push("snapshot evidence is incomplete".into());
    }

    SnapshotReview {
        local_snapshot_ready: missing_evidence.is_empty(),
        ready_for_runtime_exposure: false,
        runtime_ingest_allowed: false,
        graph_query_allowed: false,
        retrieval_allowed: false,
        public_release_export_allowed: false,
        mutation_allowed: false,
        checked_nodes: snapshot.nodes.len(),
        checked_edges: snapshot.edges.len(),
        missing_evidence,
        review_required_reasons,
    }
}

const REQUIRED_PROVENANCE_FIELDS: &[&str] = &[
    "source_hash",
    "source_url",
    "source_checked_at",
    "provenance_policy",
    "runtime_adoption_gate",
    "epistemology",
    "retrieval_stage",
];

fn has_string_attr(attrs: &Value, field: &str) -> bool {
    attrs
        .get(field)
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty())
}

fn allowed_epistemology(attrs: &Value) -> bool {
    matches!(
        attrs.get("epistemology").and_then(Value::as_str),
        Some("EXTRACTED" | "INFERRED" | "AMBIGUOUS")
    )
}

fn map_node_kind(kind: &NodeKind) -> KgNodeKind {
    match kind {
        NodeKind::Person => KgNodeKind::Person,
        NodeKind::Organization => KgNodeKind::Organization,
        NodeKind::Location => KgNodeKind::Location,
        NodeKind::Event => KgNodeKind::Event,
        NodeKind::Concept => KgNodeKind::Concept,
        NodeKind::Product => KgNodeKind::Product,
        NodeKind::Other => KgNodeKind::Other,
    }
}

fn map_edge_kind(kind: &EdgeKind) -> KgEdgeKind {
    match kind {
        EdgeKind::Influences => KgEdgeKind::Influences,
        EdgeKind::Owns => KgEdgeKind::Owns,
        EdgeKind::PartOf => KgEdgeKind::PartOf,
        EdgeKind::LocatedIn => KgEdgeKind::LocatedIn,
        EdgeKind::CollaboratesWith => KgEdgeKind::CollaboratesWith,
        EdgeKind::CompetesWith => KgEdgeKind::CompetesWith,
        EdgeKind::Causes => KgEdgeKind::Causes,
        EdgeKind::WorksFor => KgEdgeKind::WorksFor,
        EdgeKind::RelatedTo => KgEdgeKind::RelatedTo,
        EdgeKind::Other => KgEdgeKind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::GraphBuilder;
    use crate::types::SeedInput;
    use nido_knowledge_graph::{JsonStore, KgStore};
    use serde_json::Value;

    #[test]
    fn graph_to_snapshot_preserves_provenance_attrs_and_counts() {
        let seed = SeedInput {
            source_kind: "markdown".into(),
            source_uri: Some("https://microsoft.github.io/graphrag/query/overview/".into()),
            source_checked_at: Some("2026-05-27".into()),
            provenance_policy: Some("official-doc-source".into()),
            runtime_adoption_gate: Some("review-only-until-eval-and-browser-proof".into()),
            raw_text: "The latest AI model release from OpenAI.".into(),
        };
        let source_hash = seed.source_hash();
        let graph = GraphBuilder::from_seed(&seed).unwrap();

        let snapshot = graph_to_snapshot(&graph, Some("unit-test-ingest".into()));

        assert_eq!(snapshot.meta.source.as_deref(), Some("unit-test-ingest"));
        assert_eq!(snapshot.meta.entity_count, graph.node_count());
        assert_eq!(snapshot.meta.relation_count, graph.edge_count());
        assert!(snapshot.nodes.iter().all(|node| {
            node.attrs.get("source_hash").and_then(|v| v.as_str()) == Some(source_hash.as_str())
                && node.attrs.get("source_url").and_then(|v| v.as_str())
                    == Some("https://microsoft.github.io/graphrag/query/overview/")
                && node.attrs.get("source_checked_at").and_then(|v| v.as_str())
                    == Some("2026-05-27")
                && node.attrs.get("epistemology").and_then(|v| v.as_str()) == Some("EXTRACTED")
        }));
        assert!(snapshot.edges.iter().all(|edge| {
            edge.attrs.get("source_hash").and_then(|v| v.as_str()) == Some(source_hash.as_str())
                && edge.attrs.get("epistemology").and_then(|v| v.as_str()) == Some("INFERRED")
                && edge.attrs.get("retrieval_stage").and_then(|v| v.as_str())
                    == Some("relation_classify")
        }));
    }

    #[test]
    fn snapshot_review_allows_local_snapshot_but_blocks_runtime() {
        let seed = SeedInput {
            source_kind: "markdown".into(),
            source_uri: Some("https://qdrant.tech/documentation/search/hybrid-queries/".into()),
            source_checked_at: Some("2026-05-27".into()),
            provenance_policy: Some("official-doc-source".into()),
            runtime_adoption_gate: Some("review-only-until-eval-and-browser-proof".into()),
            raw_text: "The latest AI model release from OpenAI.".into(),
        };
        let graph = GraphBuilder::from_seed(&seed).unwrap();
        let snapshot = graph_to_snapshot(&graph, Some("snapshot-review-test".into()));

        let review = review_snapshot(&snapshot);

        assert!(review.local_snapshot_ready);
        assert!(!review.ready_for_runtime_exposure);
        assert!(!review.runtime_ingest_allowed);
        assert!(!review.graph_query_allowed);
        assert!(!review.retrieval_allowed);
        assert_eq!(review.checked_nodes, snapshot.nodes.len());
        assert_eq!(review.checked_edges, snapshot.edges.len());
        assert!(review.missing_evidence.is_empty());
        assert!(
            review
                .review_required_reasons
                .iter()
                .any(|reason| reason.contains("runtime graph service is not wired"))
        );
    }

    #[test]
    fn snapshot_review_flags_missing_provenance() {
        let seed = SeedInput {
            source_kind: "markdown".into(),
            source_uri: Some("https://qdrant.tech/documentation/search/hybrid-queries/".into()),
            source_checked_at: Some("2026-05-27".into()),
            provenance_policy: Some("official-doc-source".into()),
            runtime_adoption_gate: Some("review-only-until-eval-and-browser-proof".into()),
            raw_text: "The latest AI model release from OpenAI.".into(),
        };
        let graph = GraphBuilder::from_seed(&seed).unwrap();
        let mut snapshot = graph_to_snapshot(&graph, Some("snapshot-review-test".into()));
        if let Value::Object(attrs) = &mut snapshot.nodes[0].attrs {
            attrs.remove("source_hash");
        }

        let review = review_snapshot(&snapshot);

        assert!(!review.local_snapshot_ready);
        assert!(
            review
                .missing_evidence
                .iter()
                .any(|field| field == "nodes[0].attrs.source_hash")
        );
        assert!(
            review
                .review_required_reasons
                .iter()
                .any(|reason| reason == "snapshot evidence is incomplete")
        );
    }

    #[test]
    fn save_graph_snapshot_persists_to_json_store() {
        let seed = SeedInput {
            source_kind: "markdown".into(),
            source_uri: Some("https://qdrant.tech/documentation/search/hybrid-queries/".into()),
            source_checked_at: Some("2026-05-27".into()),
            provenance_policy: Some("official-doc-source".into()),
            runtime_adoption_gate: Some("review-only-until-eval-and-browser-proof".into()),
            raw_text: "The latest AI model release from OpenAI.".into(),
        };
        let graph = GraphBuilder::from_seed(&seed).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStore::new(dir.path().join("graph.json"));

        let saved = save_graph_snapshot(&store, &graph, Some("json-store-test".into())).unwrap();
        let loaded = store.load().unwrap();

        assert_eq!(loaded, saved);
        assert_eq!(loaded.meta.source.as_deref(), Some("json-store-test"));
        assert_eq!(loaded.nodes.len(), 4);
        assert_eq!(loaded.edges.len(), 3);
    }
}
