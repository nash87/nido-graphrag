// SPDX-License-Identifier: Apache-2.0

//! Explicit local-only staged ingest for registered knowledge inputs.
//!
//! This module materializes a local JSON snapshot that can be reviewed before
//! any future runtime graph, vector, eval, browser, or BFF claim surface exists.

use nido_knowledge_graph::JsonStore;
use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::builder::GraphBuilder;
use crate::export::{SnapshotReview, review_snapshot, save_graph_snapshot};
use crate::inputs::KnowledgeInputStatus;
use crate::types::SeedInput;

const MAX_STAGED_DIRECTORY_MARKDOWN_FILES: usize = 32;
const MAX_STAGED_DIRECTORY_BYTES: u64 = 512 * 1024;

/// JSON-serializable report for one explicit local snapshot staging run.
#[derive(Debug, Clone, Serialize)]
pub struct StagedSnapshotReport {
    pub mutates: bool,
    pub mutation_scope: &'static str,
    pub ready_for_runtime_exposure: bool,
    pub runtime_ingest_allowed: bool,
    pub graph_query_allowed: bool,
    pub retrieval_allowed: bool,
    pub public_release_export_allowed: bool,
    pub runtime_exposure_allowed: bool,
    pub runtime_mutation_allowed: bool,
    pub mutation_allowed: bool,
    pub output: String,
    pub input: StagedSnapshotInput,
    pub snapshot: StagedSnapshotSummary,
    pub snapshot_review: SnapshotReview,
    pub gates: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StagedSnapshotInput {
    pub id: String,
    pub kind: String,
    pub path: String,
    pub resolved_path: String,
    pub source_url: Option<String>,
    pub source_checked_at: Option<String>,
    pub license: Option<String>,
    pub provenance_policy: Option<String>,
    pub runtime_adoption_gate: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StagedSnapshotSummary {
    pub version: u32,
    pub source: Option<String>,
    pub entity_count: usize,
    pub relation_count: usize,
    pub source_hash: String,
    pub source_metadata_ready: bool,
    pub has_nodes: bool,
    pub has_edges: bool,
    pub idempotency_key: String,
}

/// Materialize one explicitly registered input as a local JSON snapshot.
pub fn stage_registered_input_snapshot(
    input: &KnowledgeInputStatus,
    output: &Path,
    confirm_local_write: bool,
) -> anyhow::Result<StagedSnapshotReport> {
    if !confirm_local_write {
        anyhow::bail!(
            "nido kg stage-snapshot/export-snapshot requires --confirm-local-write because it writes a local JSON snapshot"
        );
    }

    let seed = seed_from_registered_input(input)?;
    let source_hash = seed.source_hash();
    let graph = GraphBuilder::from_seed(&seed)?;
    let store = JsonStore::new(output.to_path_buf());
    let snapshot = save_graph_snapshot(
        &store,
        &graph,
        Some(format!("nido kg stage-snapshot input={}", input.id)),
    )?;
    let snapshot_review = review_snapshot(&snapshot);

    Ok(StagedSnapshotReport {
        mutates: true,
        mutation_scope: "local-json-snapshot",
        ready_for_runtime_exposure: false,
        runtime_ingest_allowed: false,
        graph_query_allowed: false,
        retrieval_allowed: false,
        public_release_export_allowed: false,
        runtime_exposure_allowed: false,
        runtime_mutation_allowed: false,
        mutation_allowed: false,
        output: output.display().to_string(),
        input: StagedSnapshotInput {
            id: input.id.clone(),
            kind: input.kind.clone(),
            path: input.path.clone(),
            resolved_path: input.resolved_path.display().to_string(),
            source_url: input.source_url.clone(),
            source_checked_at: input.source_checked_at.clone(),
            license: input.license.clone(),
            provenance_policy: input.provenance_policy.clone(),
            runtime_adoption_gate: input.runtime_adoption_gate.clone(),
        },
        snapshot: StagedSnapshotSummary {
            version: snapshot.meta.version,
            source: snapshot.meta.source,
            entity_count: snapshot.meta.entity_count,
            relation_count: snapshot.meta.relation_count,
            source_hash: source_hash.clone(),
            source_metadata_ready: seed.has_required_source_metadata(),
            has_nodes: !snapshot.nodes.is_empty(),
            has_edges: !snapshot.edges.is_empty(),
            idempotency_key: format!("{}:{source_hash}", input.id),
        },
        snapshot_review,
        gates: vec![
            "local snapshot only; not a runtime graph service",
            "no BFF/UI KG claim route may read this until eval and browser proof exist",
            "high-stakes legal/finance/release claims remain review-only",
            "operator approval required before promoting this snapshot into shared runtime state",
        ],
    })
}

/// Build a graph seed from a registered input without network or model calls.
pub fn seed_from_registered_input(input: &KnowledgeInputStatus) -> anyhow::Result<SeedInput> {
    if !input.exists {
        anyhow::bail!(
            "knowledge input {} is missing at {}",
            input.id,
            input.resolved_path.display()
        );
    }

    let raw_text = match input.kind.as_str() {
        "markdown" => std::fs::read_to_string(&input.resolved_path)?,
        "directory" => read_markdown_directory(&input.resolved_path)?,
        other => anyhow::bail!(
            "nido kg stage-snapshot/export-snapshot currently supports markdown and directory inputs; {} is {}",
            input.id,
            other
        ),
    };

    let seed = SeedInput {
        source_kind: input.kind.clone(),
        source_uri: input.source_url.clone(),
        source_checked_at: input.source_checked_at.clone(),
        provenance_policy: input.provenance_policy.clone(),
        runtime_adoption_gate: input.runtime_adoption_gate.clone(),
        raw_text,
    };

    if !seed.has_required_source_metadata() {
        anyhow::bail!(
            "knowledge input {} lacks source_url, source_checked_at, or provenance_policy",
            input.id
        );
    }
    if seed
        .runtime_adoption_gate
        .as_ref()
        .map(|gate| gate.trim().is_empty())
        .unwrap_or(true)
    {
        anyhow::bail!("knowledge input {} lacks runtime_adoption_gate", input.id);
    }

    Ok(seed)
}

fn read_markdown_directory(path: &Path) -> anyhow::Result<String> {
    if !path.is_dir() {
        anyhow::bail!(
            "registered directory input is not a directory: {}",
            path.display()
        );
    }

    let mut files = Vec::<PathBuf>::new();
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let candidate = entry.path();
        if candidate.is_file() && is_markdown_path(&candidate) {
            files.push(candidate);
        }
    }
    files.sort();

    if files.is_empty() {
        anyhow::bail!(
            "registered directory input has no top-level markdown files: {}",
            path.display()
        );
    }
    if files.len() > MAX_STAGED_DIRECTORY_MARKDOWN_FILES {
        anyhow::bail!(
            "registered directory input has {} markdown files; limit is {}",
            files.len(),
            MAX_STAGED_DIRECTORY_MARKDOWN_FILES
        );
    }

    let mut total_bytes = 0_u64;
    let mut raw_text = String::new();
    for file in files {
        let len = std::fs::metadata(&file)?.len();
        total_bytes = total_bytes.saturating_add(len);
        if total_bytes > MAX_STAGED_DIRECTORY_BYTES {
            anyhow::bail!(
                "registered directory input exceeds {} bytes",
                MAX_STAGED_DIRECTORY_BYTES
            );
        }

        raw_text.push_str("\n\n---\nsource_file: ");
        let source_file = file.strip_prefix(path).unwrap_or(&file);
        raw_text.push_str(&source_file.display().to_string());
        raw_text.push_str("\n---\n");
        raw_text.push_str(&std::fs::read_to_string(&file)?);
    }

    Ok(raw_text)
}

fn is_markdown_path(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    matches!(extension.as_deref(), Some("md" | "markdown"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn staged_snapshot_requires_explicit_local_write_confirmation() {
        let dir = TempDir::new().unwrap();
        let input_path = dir.path().join("source.md");
        std::fs::write(&input_path, "OpenAI released an AI model.").unwrap();
        let input = input_status("test-source", "markdown", &input_path);

        let err = stage_registered_input_snapshot(&input, &dir.path().join("graph.json"), false)
            .unwrap_err()
            .to_string();

        assert!(err.contains("--confirm-local-write"));
    }

    #[test]
    fn staged_snapshot_materializes_markdown_with_review() {
        let dir = TempDir::new().unwrap();
        let input_path = dir.path().join("source.md");
        let output = dir.path().join("graph.json");
        std::fs::write(&input_path, "OpenAI released an AI model.").unwrap();
        let input = input_status("test-source", "markdown", &input_path);

        let report = stage_registered_input_snapshot(&input, &output, true).unwrap();

        assert!(output.exists());
        assert!(report.mutates);
        assert_eq!(report.mutation_scope, "local-json-snapshot");
        assert!(!report.ready_for_runtime_exposure);
        assert!(!report.runtime_ingest_allowed);
        assert!(!report.graph_query_allowed);
        assert!(!report.retrieval_allowed);
        assert!(!report.runtime_mutation_allowed);
        assert!(!report.mutation_allowed);
        assert_eq!(report.snapshot.entity_count, 4);
        assert_eq!(report.snapshot.relation_count, 3);
        assert!(report.snapshot.source_metadata_ready);
        assert!(report.snapshot_review.local_snapshot_ready);
        assert!(!report.snapshot_review.ready_for_runtime_exposure);
        assert!(report.snapshot_review.missing_evidence.is_empty());
    }

    #[test]
    fn staged_snapshot_materializes_directory_idempotently() {
        let dir = TempDir::new().unwrap();
        let input_dir = dir.path().join("sources");
        let output = dir.path().join("graph.json");
        std::fs::create_dir(&input_dir).unwrap();
        std::fs::write(input_dir.join("a.md"), "OpenAI researches AI models.").unwrap();
        std::fs::write(input_dir.join("b.md"), "GPT-5 is an AI model.").unwrap();
        let input = input_status("test-directory", "directory", &input_dir);

        let first = stage_registered_input_snapshot(&input, &output, true).unwrap();
        let first_saved = std::fs::read_to_string(&output).unwrap();
        let second = stage_registered_input_snapshot(&input, &output, true).unwrap();
        let second_saved = std::fs::read_to_string(&output).unwrap();

        assert_eq!(first.snapshot.source_hash, second.snapshot.source_hash);
        assert_eq!(
            first.snapshot.idempotency_key,
            second.snapshot.idempotency_key
        );
        assert_eq!(first_saved, second_saved);
        assert!(second.snapshot_review.local_snapshot_ready);
        assert_eq!(second.input.kind, "directory");
    }

    #[test]
    fn staged_snapshot_directory_hash_ignores_absolute_worktree_path() {
        let dir = TempDir::new().unwrap();
        let first_dir = dir.path().join("first");
        let second_dir = dir.path().join("second");
        std::fs::create_dir(&first_dir).unwrap();
        std::fs::create_dir(&second_dir).unwrap();
        std::fs::write(first_dir.join("a.md"), "OpenAI researches AI models.").unwrap();
        std::fs::write(second_dir.join("a.md"), "OpenAI researches AI models.").unwrap();

        let first = stage_registered_input_snapshot(
            &input_status("stable-directory", "directory", &first_dir),
            &dir.path().join("first.json"),
            true,
        )
        .unwrap();
        let second = stage_registered_input_snapshot(
            &input_status("stable-directory", "directory", &second_dir),
            &dir.path().join("second.json"),
            true,
        )
        .unwrap();

        assert_eq!(first.snapshot.source_hash, second.snapshot.source_hash);
        assert_eq!(
            first.snapshot.idempotency_key,
            second.snapshot.idempotency_key
        );
    }

    fn input_status(id: &str, kind: &str, path: &Path) -> KnowledgeInputStatus {
        KnowledgeInputStatus {
            id: id.into(),
            kind: kind.into(),
            category: "test".into(),
            path: path.display().to_string(),
            resolved_path: path.to_path_buf(),
            title: "Test input".into(),
            ingest: "manual".into(),
            source_url: Some("https://microsoft.github.io/graphrag/query/overview/".into()),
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
