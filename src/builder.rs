// SPDX-License-Identifier: Apache-2.0

//! Graph builder — seed text → LLM extract → petgraph::Graph.
//!
//! S2 ships a mock-powered pipeline: canned JSON responses simulate LLM
//! extraction so the full parse → graph → persist round-trip can be
//! verified end-to-end. Real LLM calls via `nido-llm-router` land in S3+.

use std::collections::HashSet;

use petgraph::graph::Graph;
use serde::Deserialize;

use crate::types::{Edge, Node, SeedInput};

/// Builder that constructs a knowledge graph from seed text.
pub struct GraphBuilder;

impl GraphBuilder {
    /// Build a knowledge graph from a seed input.
    ///
    /// S2 implementation:
    /// 1. Pick a canned entity JSON response based on seed keywords.
    /// 2. Parse entities into [`Node`]s.
    /// 3. Pick a canned relation JSON response.
    /// 4. Parse relations into [`Edge`]s (validating that src/dst exist).
    /// 5. Assemble a [`petgraph::Graph`].
    pub fn from_seed(seed: &SeedInput) -> anyhow::Result<Graph<Node, Edge>> {
        let entities_json = mock_extract_entities_sync(&seed.raw_text)?;
        let nodes = parse_entities(&entities_json)?;

        let node_ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
        let relations_json = mock_classify_relations_sync(&seed.raw_text, &nodes)?;
        let relations = parse_relations(&relations_json, &node_ids)?;

        let mut graph = Graph::<Node, Edge>::new();
        let mut index_map = std::collections::HashMap::with_capacity(nodes.len());

        for node in nodes {
            let id = node.id.clone();
            let idx = graph.add_node(node);
            index_map.insert(id, idx);
        }

        for (src_id, dst_id, edge) in relations {
            if let (Some(&s), Some(&d)) = (index_map.get(&src_id), index_map.get(&dst_id)) {
                graph.add_edge(s, d, edge);
            }
        }

        Ok(graph)
    }
}

/// Intermediate representation of an extracted entity from LLM JSON.
#[derive(Debug, Deserialize)]
struct EntityJson {
    id: String,
    kind: String,
    label: String,
    #[serde(default)]
    attrs: serde_json::Value,
}

/// Intermediate representation of a classified relation from LLM JSON.
#[derive(Debug, Deserialize)]
struct RelationJson {
    src: String,
    dst: String,
    kind: String,
    #[serde(default = "default_weight")]
    weight: f64,
    #[serde(default)]
    attrs: serde_json::Value,
}

fn default_weight() -> f64 {
    1.0
}

/// Parse an LLM JSON response into a list of nodes.
pub fn parse_entities(json: &str) -> anyhow::Result<Vec<Node>> {
    let trimmed = json.trim();
    let cleaned = if trimmed.starts_with("```") {
        trimmed
            .lines()
            .skip_while(|l| l.starts_with("```"))
            .take_while(|l| !l.starts_with("```"))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        trimmed.to_string()
    };

    let raw: Vec<EntityJson> = serde_json::from_str(&cleaned)
        .map_err(|e| anyhow::anyhow!("failed to parse entities: {e}"))?;

    let mut nodes = Vec::with_capacity(raw.len());
    for r in raw {
        let kind = crate::types::parse_node_kind(&r.kind)?;
        nodes.push(Node {
            id: r.id,
            kind,
            label: r.label,
            attrs: r.attrs,
        });
    }
    Ok(nodes)
}

/// Parse an LLM JSON response into a list of edges, validating that src/dst exist in `node_ids`.
pub fn parse_relations(
    json: &str,
    node_ids: &[String],
) -> anyhow::Result<Vec<(String, String, Edge)>> {
    let trimmed = json.trim();
    let cleaned = if trimmed.starts_with("```") {
        trimmed
            .lines()
            .skip_while(|l| l.starts_with("```"))
            .take_while(|l| !l.starts_with("```"))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        trimmed.to_string()
    };

    let raw: Vec<RelationJson> = serde_json::from_str(&cleaned)
        .map_err(|e| anyhow::anyhow!("failed to parse relations: {e}"))?;

    let id_set: HashSet<&String> = node_ids.iter().collect();
    let mut edges = Vec::with_capacity(raw.len());

    for r in raw {
        if !id_set.contains(&r.src) {
            anyhow::bail!("relation references unknown src node: {}", r.src);
        }
        if !id_set.contains(&r.dst) {
            anyhow::bail!("relation references unknown dst node: {}", r.dst);
        }
        let kind = crate::types::parse_edge_kind(&r.kind)?;
        edges.push((
            r.src,
            r.dst,
            Edge {
                kind,
                weight: r.weight,
                attrs: r.attrs,
            },
        ));
    }
    Ok(edges)
}

// ---------------------------------------------------------------------------
// Mock LLM functions — S2 stubs
// ---------------------------------------------------------------------------

/// Mock LLM call for S2. Returns canned JSON responses.
/// In S3+ this will be replaced with real `nido-llm-router` calls.
pub async fn mock_extract_entities(seed_text: &str) -> anyhow::Result<String> {
    mock_extract_entities_sync(seed_text)
}

/// Mock LLM call for S2. Returns canned JSON responses.
/// In S3+ this will be replaced with real `nido-llm-router` calls.
pub async fn mock_classify_relations(seed_text: &str, entities: &[Node]) -> anyhow::Result<String> {
    mock_classify_relations_sync(seed_text, entities)
}

fn mock_extract_entities_sync(seed_text: &str) -> anyhow::Result<String> {
    let text = seed_text.to_lowercase();
    let json = if text.contains("ai")
        || text.contains("artificial intelligence")
        || text.contains("model")
    {
        r#"[
            {"id":"openai","kind":"Organization","label":"OpenAI","attrs":{}},
            {"id":"sam-altman","kind":"Person","label":"Sam Altman","attrs":{}},
            {"id":"gpt-5","kind":"Product","label":"GPT-5","attrs":{}},
            {"id":"agi","kind":"Concept","label":"Artificial General Intelligence","attrs":{}}
        ]"#
    } else if text.contains("market")
        || text.contains("stock")
        || text.contains("finance")
        || text.contains("price")
    {
        r#"[
            {"id":"fed","kind":"Organization","label":"Federal Reserve","attrs":{}},
            {"id":"inflation","kind":"Concept","label":"Inflation","attrs":{}},
            {"id":"sp500","kind":"Product","label":"S&P 500 Index","attrs":{}},
            {"id":"jpow","kind":"Person","label":"Jerome Powell","attrs":{}}
        ]"#
    } else if text.contains("war")
        || text.contains("conflict")
        || text.contains("election")
        || text.contains("president")
    {
        r#"[
            {"id":"nato","kind":"Organization","label":"NATO","attrs":{}},
            {"id":"ukraine","kind":"Location","label":"Ukraine","attrs":{}},
            {"id":"election-2028","kind":"Event","label":"2028 Presidential Election","attrs":{}},
            {"id":"diplomacy","kind":"Concept","label":"Diplomacy","attrs":{}}
        ]"#
    } else {
        r#"[
            {"id":"alice","kind":"Person","label":"Alice Chen","attrs":{}},
            {"id":"acme-corp","kind":"Organization","label":"Acme Corporation","attrs":{}},
            {"id":"new-york","kind":"Location","label":"New York City","attrs":{}},
            {"id":"product-launch","kind":"Event","label":"Product Launch 2026","attrs":{}}
        ]"#
    };
    Ok(json.to_string())
}

fn mock_classify_relations_sync(seed_text: &str, _entities: &[Node]) -> anyhow::Result<String> {
    let text = seed_text.to_lowercase();
    let json = if text.contains("ai")
        || text.contains("artificial intelligence")
        || text.contains("model")
    {
        r#"[
            {"src":"sam-altman","dst":"openai","kind":"WorksFor","weight":1.0,"attrs":{}},
            {"src":"openai","dst":"gpt-5","kind":"PartOf","weight":1.0,"attrs":{}},
            {"src":"gpt-5","dst":"agi","kind":"RelatedTo","weight":1.0,"attrs":{}}
        ]"#
    } else if text.contains("market")
        || text.contains("stock")
        || text.contains("finance")
        || text.contains("price")
    {
        r#"[
            {"src":"jpow","dst":"fed","kind":"WorksFor","weight":1.0,"attrs":{}},
            {"src":"fed","dst":"inflation","kind":"Influences","weight":1.0,"attrs":{}},
            {"src":"sp500","dst":"inflation","kind":"RelatedTo","weight":1.0,"attrs":{}}
        ]"#
    } else if text.contains("war")
        || text.contains("conflict")
        || text.contains("election")
        || text.contains("president")
    {
        r#"[
            {"src":"ukraine","dst":"nato","kind":"PartOf","weight":1.0,"attrs":{}},
            {"src":"nato","dst":"diplomacy","kind":"RelatedTo","weight":1.0,"attrs":{}},
            {"src":"election-2028","dst":"diplomacy","kind":"Influences","weight":1.0,"attrs":{}}
        ]"#
    } else {
        r#"[
            {"src":"alice","dst":"acme-corp","kind":"WorksFor","weight":1.0,"attrs":{}},
            {"src":"acme-corp","dst":"new-york","kind":"LocatedIn","weight":1.0,"attrs":{}},
            {"src":"product-launch","dst":"acme-corp","kind":"RelatedTo","weight":1.0,"attrs":{}}
        ]"#
    };
    Ok(json.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{EdgeKind, NodeKind};

    #[test]
    fn from_seed_builds_graph_with_default_scenario() {
        let seed = SeedInput {
            raw_text: "A quick test seed with no specific keywords.".into(),
            source_kind: "test".into(),
            source_uri: None,
        };
        let graph = GraphBuilder::from_seed(&seed).unwrap();
        assert_eq!(graph.node_count(), 4);
        assert_eq!(graph.edge_count(), 3);
    }

    #[test]
    fn from_seed_builds_graph_with_tech_scenario() {
        let seed = SeedInput {
            raw_text: "The latest AI model release from OpenAI.".into(),
            source_kind: "news".into(),
            source_uri: None,
        };
        let graph = GraphBuilder::from_seed(&seed).unwrap();
        assert_eq!(graph.node_count(), 4);
        assert_eq!(graph.edge_count(), 3);

        let labels: Vec<&str> = graph
            .raw_nodes()
            .iter()
            .map(|n| n.weight.label.as_str())
            .collect();
        assert!(labels.contains(&"OpenAI"));
        assert!(labels.contains(&"Sam Altman"));
    }

    #[test]
    fn parse_entities_basic() {
        let json = r#"[{"id":"a","kind":"Person","label":"A","attrs":{}}]"#;
        let nodes = parse_entities(json).unwrap();
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].id, "a");
        assert_eq!(nodes[0].kind, NodeKind::Person);
    }

    #[test]
    fn parse_entities_with_markdown_fence() {
        let json =
            "```json\n[{\"id\":\"a\",\"kind\":\"Person\",\"label\":\"A\",\"attrs\":{}}]\n```";
        let nodes = parse_entities(json).unwrap();
        assert_eq!(nodes.len(), 1);
    }

    #[test]
    fn parse_entities_rejects_unknown_kind() {
        let bad = r#"[{"id":"x","kind":"Unknown","label":"X"}]"#;
        assert!(parse_entities(bad).is_err());
    }

    #[test]
    fn parse_relations_valid() {
        let json = r#"[{"src":"a","dst":"b","kind":"WorksFor","weight":1.0,"attrs":{}}]"#;
        let edges = parse_relations(json, &["a".into(), "b".into()]).unwrap();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].0, "a");
        assert_eq!(edges[0].1, "b");
        assert_eq!(edges[0].2.kind, EdgeKind::WorksFor);
    }

    #[test]
    fn parse_relations_rejects_unknown_node() {
        let json = r#"[{"src":"a","dst":"z","kind":"WorksFor","weight":1.0,"attrs":{}}]"#;
        let result = parse_relations(json, &["a".into(), "b".into()]);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn mock_extract_entities_async() {
        let json = mock_extract_entities("finance market update")
            .await
            .unwrap();
        let nodes = parse_entities(&json).unwrap();
        assert_eq!(nodes.len(), 4);
        assert!(nodes.iter().any(|n| n.label == "Federal Reserve"));
    }

    #[tokio::test]
    async fn mock_classify_relations_async() {
        let seed = "finance market update";
        let entities_json = mock_extract_entities(seed).await.unwrap();
        let entities = parse_entities(&entities_json).unwrap();
        let rels_json = mock_classify_relations(seed, &entities).await.unwrap();
        let edges = parse_relations(
            &rels_json,
            &entities.iter().map(|e| e.id.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        assert!(!edges.is_empty());
    }
}
