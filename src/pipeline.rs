// SPDX-License-Identifier: Apache-2.0

//! Source-only S3 ingest pipeline contract.
//!
//! This module describes the real ingest pipeline Nido needs before runtime KG
//! query or claim serving can exist. It does not run parsers, models, stores, or
//! retrieval. The contract is intentionally serializable so CLI, MCP, BFF, and
//! tests can pin the same gates while implementation lands in later slices.

use serde::Serialize;

use crate::inputs::KnowledgeInputStatus;

const GRAPH_RAG_INDEXING_URL: &str = "https://microsoft.github.io/graphrag/index/overview/";
const GRAPH_RAG_INPUTS_URL: &str = "https://microsoft.github.io/graphrag/index/inputs/";
const TREE_SITTER_PARSER_URL: &str = "https://tree-sitter.github.io/tree-sitter/using-parsers/";
const MCP_TOOLS_URL: &str = "https://modelcontextprotocol.io/specification/2025-11-25/server/tools";
const QDRANT_HYBRID_URL: &str = "https://qdrant.tech/documentation/search/hybrid-queries/";

/// Dry-run readiness flags for the source-only ingest pipeline.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IngestPipelineRuntimeGates {
    pub ready_for_runtime_exposure: bool,
    pub runtime_ingest_allowed: bool,
    pub graph_query_allowed: bool,
    pub vector_store_allowed: bool,
    pub retrieval_allowed: bool,
    pub eval_run_allowed: bool,
    pub browser_run_allowed: bool,
    pub network_allowed: bool,
    pub model_call_allowed: bool,
    pub llm_judge_allowed: bool,
    pub public_release_export_allowed: bool,
    pub execution_allowed: bool,
    pub mutation_allowed: bool,
}

impl IngestPipelineRuntimeGates {
    pub fn closed() -> Self {
        Self {
            ready_for_runtime_exposure: false,
            runtime_ingest_allowed: false,
            graph_query_allowed: false,
            vector_store_allowed: false,
            retrieval_allowed: false,
            eval_run_allowed: false,
            browser_run_allowed: false,
            network_allowed: false,
            model_call_allowed: false,
            llm_judge_allowed: false,
            public_release_export_allowed: false,
            execution_allowed: false,
            mutation_allowed: false,
        }
    }

    pub fn all_runtime_paths_closed(&self) -> bool {
        !self.ready_for_runtime_exposure
            && !self.runtime_ingest_allowed
            && !self.graph_query_allowed
            && !self.vector_store_allowed
            && !self.retrieval_allowed
            && !self.eval_run_allowed
            && !self.browser_run_allowed
            && !self.network_allowed
            && !self.model_call_allowed
            && !self.llm_judge_allowed
            && !self.public_release_export_allowed
            && !self.execution_allowed
            && !self.mutation_allowed
    }
}

/// One source stage in the planned S3 ingest pipeline.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IngestPipelineStage {
    pub id: &'static str,
    pub status: &'static str,
    pub evidence_tier: &'static str,
    pub planned_for_input: bool,
    pub mutates: bool,
    pub runtime_allowed: bool,
    pub source_url: &'static str,
    pub source_checked_at: &'static str,
    pub requires: Vec<&'static str>,
    pub blocked_by: Vec<&'static str>,
}

/// Per-input dry-run plan for the future S3 ingest pipeline.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IngestPipelinePlan {
    pub schema: &'static str,
    pub input_id: String,
    pub input_kind: String,
    pub input_category: String,
    pub dry_run: bool,
    pub mutates: bool,
    pub status: &'static str,
    pub runtime_gates: IngestPipelineRuntimeGates,
    pub stages: Vec<IngestPipelineStage>,
    pub idempotency_policy: IdempotencyPolicy,
    pub delete_repoint_policy: DeleteRepointPolicy,
    pub promotion_required_evidence: Vec<&'static str>,
}

/// Idempotency contract for the future graph write slice.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IdempotencyPolicy {
    pub content_derived_ids_required: bool,
    pub edge_dedupe_key: &'static str,
    pub unchanged_tree_expected_new_nodes: u32,
    pub unchanged_tree_expected_new_edges: u32,
    pub runtime_upsert_allowed: bool,
}

/// Delete/repoint contract required before stale facts can be retired safely.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DeleteRepointPolicy {
    pub tombstone_required: bool,
    pub repoint_edges_before_delete: bool,
    pub bitemporal_validity_required: bool,
    pub runtime_delete_allowed: bool,
}

/// Aggregate S3 contract used by CLI/MCP payloads.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IngestPipelineContract {
    pub schema: &'static str,
    pub status: &'static str,
    pub source_checked_at: &'static str,
    pub runtime_gates: IngestPipelineRuntimeGates,
    pub official_sources: Vec<OfficialPipelineSource>,
    pub implementation_order: Vec<&'static str>,
    pub green_window_required: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct OfficialPipelineSource {
    pub id: &'static str,
    pub url: &'static str,
    pub used_for: Vec<&'static str>,
}

/// Build a non-mutating S3 pipeline plan for one registered source input.
pub fn s3_ingest_pipeline_plan(input: &KnowledgeInputStatus) -> IngestPipelinePlan {
    let is_directory = input.kind == "directory";
    let is_code_candidate = is_directory && matches!(input.category.as_str(), "handoff" | "repo");
    let is_doc_candidate = matches!(
        input.kind.as_str(),
        "markdown" | "pdf" | "json" | "directory"
    );
    let is_event_candidate = input.category == "handoff" || input.category == "coverage-matrix";

    IngestPipelinePlan {
        schema: "nido.kg.s3_ingest_pipeline_plan.v0",
        input_id: input.id.clone(),
        input_kind: input.kind.clone(),
        input_category: input.category.clone(),
        dry_run: true,
        mutates: false,
        status: "contract-only",
        runtime_gates: IngestPipelineRuntimeGates::closed(),
        stages: vec![
            stage(
                "source-registration",
                "ready",
                "EXTRACTED",
                true,
                GRAPH_RAG_INPUTS_URL,
                &["registered input id", "resolved path", "provenance fields"],
                &["green-window source audit"],
            ),
            stage(
                "source-fingerprint",
                "planned",
                "EXTRACTED",
                input.exists,
                GRAPH_RAG_INPUTS_URL,
                &["content hash", "source_url", "source_checked_at"],
                &[
                    "hash cache implementation",
                    "green-window idempotency tests",
                ],
            ),
            stage(
                "code-extraction-tree-sitter",
                "planned",
                "EXTRACTED",
                is_code_candidate,
                TREE_SITTER_PARSER_URL,
                &[
                    "tree-sitter parser",
                    "language grammar allowlist",
                    "source spans",
                ],
                &["dependency adoption", "language-specific parser tests"],
            ),
            stage(
                "doc-extraction-llm-router",
                "planned",
                "INFERRED",
                is_doc_candidate,
                GRAPH_RAG_INDEXING_URL,
                &[
                    "nido-llm-router JSON mode",
                    "schema-pinned extraction",
                    "confidence ceiling",
                ],
                &[
                    "router contract",
                    "eval fixtures",
                    "low-confidence AMBIGUOUS path",
                ],
            ),
            stage(
                "event-ingest",
                "planned",
                "EXTRACTED",
                is_event_candidate,
                GRAPH_RAG_INPUTS_URL,
                &[
                    "task/build/deploy event source",
                    "observed_at",
                    "actor/source system",
                ],
                &["event schema", "retention policy", "bitemporal validity"],
            ),
            stage(
                "idempotent-upsert",
                "planned",
                "EXTRACTED",
                true,
                GRAPH_RAG_INDEXING_URL,
                &["content-derived ids", "MERGE semantics", "edge dedupe key"],
                &["durable KgStore backend", "unchanged-tree regression test"],
            ),
            stage(
                "review-gate",
                "planned",
                "AMBIGUOUS",
                true,
                MCP_TOOLS_URL,
                &["snapshot review", "human-in-loop approval", "source badges"],
                &["MCP/CLI schema proof", "browser/BFF evidence proof"],
            ),
            stage(
                "hybrid-retrieval-readiness",
                "blocked",
                "INFERRED",
                true,
                QDRANT_HYBRID_URL,
                &[
                    "dense leg",
                    "sparse leg",
                    "graph/community leg",
                    "fusion metadata",
                ],
                &[
                    "Qdrant/pgvector collection",
                    "retrieval eval",
                    "runtime gates still false",
                ],
            ),
        ],
        idempotency_policy: IdempotencyPolicy {
            content_derived_ids_required: true,
            edge_dedupe_key: "(from,kind,to,source_hash)",
            unchanged_tree_expected_new_nodes: 0,
            unchanged_tree_expected_new_edges: 0,
            runtime_upsert_allowed: false,
        },
        delete_repoint_policy: DeleteRepointPolicy {
            tombstone_required: true,
            repoint_edges_before_delete: true,
            bitemporal_validity_required: true,
            runtime_delete_allowed: false,
        },
        promotion_required_evidence: vec![
            "tree-sitter extraction tests for every enabled language",
            "nido-llm-router JSON schema tests with AMBIGUOUS low-confidence path",
            "idempotent ingest unchanged-tree regression",
            "KgStore conformance proof",
            "BFF/browser source badge proof",
            "operator approval before runtime promotion",
        ],
    }
}

/// Shared S3 contract independent of a specific source input.
pub fn s3_ingest_pipeline_contract() -> IngestPipelineContract {
    IngestPipelineContract {
        schema: "nido.kg.s3_ingest_pipeline_contract.v0",
        status: "contract-only",
        source_checked_at: "2026-05-28",
        runtime_gates: IngestPipelineRuntimeGates::closed(),
        official_sources: vec![
            OfficialPipelineSource {
                id: "microsoft-graphrag-indexing",
                url: GRAPH_RAG_INDEXING_URL,
                used_for: vec![
                    "indexing pipeline stages",
                    "entity, relationship, claim, community, embedding separation",
                ],
            },
            OfficialPipelineSource {
                id: "microsoft-graphrag-inputs",
                url: GRAPH_RAG_INPUTS_URL,
                used_for: vec!["input metadata", "chunk metadata propagation"],
            },
            OfficialPipelineSource {
                id: "tree-sitter-using-parsers",
                url: TREE_SITTER_PARSER_URL,
                used_for: vec!["deterministic code extraction stage"],
            },
            OfficialPipelineSource {
                id: "mcp-tools-spec",
                url: MCP_TOOLS_URL,
                used_for: vec!["tool schema and human-in-loop safety posture"],
            },
            OfficialPipelineSource {
                id: "qdrant-hybrid-queries",
                url: QDRANT_HYBRID_URL,
                used_for: vec!["future hybrid retrieval gate vocabulary"],
            },
        ],
        implementation_order: vec![
            "source-fingerprint",
            "code-extraction-tree-sitter",
            "doc-extraction-llm-router",
            "event-ingest",
            "idempotent-upsert",
            "delete-repoint",
            "review-gate",
        ],
        green_window_required: vec![
            "NO_COLOR=true nido test . -- --package nido-graphrag s3_ingest_pipeline -- --nocapture",
            "NO_COLOR=true nido test . -- --package nido kg_ingest_plan_includes_s3_pipeline_contract -- --nocapture",
        ],
    }
}

fn stage(
    id: &'static str,
    status: &'static str,
    evidence_tier: &'static str,
    planned_for_input: bool,
    source_url: &'static str,
    requires: &[&'static str],
    blocked_by: &[&'static str],
) -> IngestPipelineStage {
    IngestPipelineStage {
        id,
        status,
        evidence_tier,
        planned_for_input,
        mutates: false,
        runtime_allowed: false,
        source_url,
        source_checked_at: "2026-05-28",
        requires: requires.to_vec(),
        blocked_by: blocked_by.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn s3_ingest_pipeline_keeps_runtime_gates_closed() {
        let input = input_status(
            "research",
            "markdown",
            "research-summary",
            Path::new("a.md"),
        );

        let plan = s3_ingest_pipeline_plan(&input);

        assert!(plan.dry_run);
        assert!(!plan.mutates);
        assert_eq!(plan.status, "contract-only");
        assert!(plan.runtime_gates.all_runtime_paths_closed());
        assert!(plan
            .stages
            .iter()
            .all(|stage| !stage.mutates && !stage.runtime_allowed));
        assert!(plan
            .stages
            .iter()
            .any(|stage| stage.id == "doc-extraction-llm-router"
                && stage.evidence_tier == "INFERRED"
                && stage.planned_for_input));
        assert!(!plan.idempotency_policy.runtime_upsert_allowed);
        assert!(!plan.delete_repoint_policy.runtime_delete_allowed);
    }

    #[test]
    fn s3_ingest_pipeline_marks_code_extraction_for_handoff_directories() {
        let input = input_status("handoffs", "directory", "handoff", Path::new("handoffs"));

        let plan = s3_ingest_pipeline_plan(&input);

        assert!(plan
            .stages
            .iter()
            .any(|stage| stage.id == "code-extraction-tree-sitter"
                && stage.evidence_tier == "EXTRACTED"
                && stage.source_url == TREE_SITTER_PARSER_URL
                && stage.planned_for_input));
        assert!(plan
            .stages
            .iter()
            .any(|stage| stage.id == "event-ingest" && stage.planned_for_input));
    }

    #[test]
    fn s3_ingest_pipeline_contract_records_official_sources() {
        let contract = s3_ingest_pipeline_contract();

        assert_eq!(contract.status, "contract-only");
        assert!(contract.runtime_gates.all_runtime_paths_closed());
        assert!(contract.official_sources.iter().any(|source| {
            source.id == "tree-sitter-using-parsers" && source.url == TREE_SITTER_PARSER_URL
        }));
        assert!(contract.implementation_order.contains(&"idempotent-upsert"));
    }

    fn input_status(id: &str, kind: &str, category: &str, path: &Path) -> KnowledgeInputStatus {
        KnowledgeInputStatus {
            id: id.into(),
            kind: kind.into(),
            category: category.into(),
            path: path.display().to_string(),
            resolved_path: path.to_path_buf(),
            title: "Test input".into(),
            ingest: "manual".into(),
            source_url: Some(GRAPH_RAG_INPUTS_URL.into()),
            source_checked_at: Some("2026-05-28".into()),
            upstream_ref: None,
            license: Some("local-test".into()),
            provenance_policy: Some("local-test-provenance".into()),
            runtime_adoption_gate: Some("review-only-until-eval-and-browser-proof".into()),
            exists: true,
            notes: Vec::new(),
        }
    }
}
