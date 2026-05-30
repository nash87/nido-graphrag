// SPDX-License-Identifier: Apache-2.0

//! Nido-first knowledge/research input registry.
//!
//! This is intentionally a registry and validator, not an ingestion engine.
//! Expensive extraction through Graphify or PDF tooling belongs behind an
//! explicit future `ingest --dry-run` / confirmed ingest command.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const BUILTIN_INPUTS: &str = include_str!("../../../docs/knowledge/nido-research-inputs.toml");
const MANIFEST_RELATIVE_PATH: &str = "docs/knowledge/nido-research-inputs.toml";
const MANIFEST_ENV: &str = "NIDO_GRAPHRAG_INPUTS";

#[derive(Debug, Clone, Deserialize)]
pub struct InputsManifest {
    pub version: u32,
    #[serde(default)]
    pub input: Vec<RawKnowledgeInput>,
    #[serde(default)]
    pub tool: Vec<RawKnowledgeTool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawKnowledgeInput {
    pub id: String,
    pub kind: String,
    pub category: String,
    pub path: String,
    pub title: String,
    pub ingest: String,
    pub source_url: Option<String>,
    pub source_checked_at: Option<String>,
    pub upstream_ref: Option<String>,
    pub license: Option<String>,
    pub provenance_policy: Option<String>,
    pub runtime_adoption_gate: Option<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawKnowledgeTool {
    pub id: String,
    pub kind: String,
    pub command: String,
    pub expected_version: Option<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeManifestSource {
    pub kind: String,
    pub path: Option<PathBuf>,
    pub env_var: Option<String>,
    pub embedded: bool,
}

impl KnowledgeManifestSource {
    fn env(path: PathBuf) -> Self {
        Self {
            kind: "env".into(),
            path: Some(path),
            env_var: Some(MANIFEST_ENV.into()),
            embedded: false,
        }
    }

    fn workspace(path: PathBuf) -> Self {
        Self {
            kind: "workspace".into(),
            path: Some(path),
            env_var: None,
            embedded: false,
        }
    }

    fn embedded() -> Self {
        Self {
            kind: "embedded".into(),
            path: None,
            env_var: None,
            embedded: true,
        }
    }

    fn provided() -> Self {
        Self {
            kind: "provided".into(),
            path: None,
            env_var: None,
            embedded: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeInputStatus {
    pub id: String,
    pub kind: String,
    pub category: String,
    pub path: String,
    pub resolved_path: PathBuf,
    pub title: String,
    pub ingest: String,
    pub source_url: Option<String>,
    pub source_checked_at: Option<String>,
    pub upstream_ref: Option<String>,
    pub license: Option<String>,
    pub provenance_policy: Option<String>,
    pub runtime_adoption_gate: Option<String>,
    pub exists: bool,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeToolStatus {
    pub id: String,
    pub kind: String,
    pub command: String,
    pub expected_version: Option<String>,
    pub available: bool,
    pub resolved_path: Option<PathBuf>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeInputsReport {
    pub manifest_version: u32,
    pub manifest_source: KnowledgeManifestSource,
    pub inputs: Vec<KnowledgeInputStatus>,
    pub tools: Vec<KnowledgeToolStatus>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeInputsAudit {
    pub manifest_version: u32,
    pub manifest_source: KnowledgeManifestSource,
    pub ok: bool,
    pub inputs: usize,
    pub tools: usize,
    pub errors: Vec<KnowledgeAuditFinding>,
    pub warnings: Vec<KnowledgeAuditFinding>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeAuditFinding {
    pub code: String,
    pub id: Option<String>,
    pub path: Option<String>,
    pub message: String,
}

pub fn builtin_manifest() -> anyhow::Result<InputsManifest> {
    Ok(builtin_manifest_with_source()?.0)
}

pub fn parse_manifest(content: &str) -> anyhow::Result<InputsManifest> {
    Ok(toml::from_str(content)?)
}

fn builtin_manifest_with_source() -> anyhow::Result<(InputsManifest, KnowledgeManifestSource)> {
    let content = builtin_manifest_content()?;
    Ok((parse_manifest(&content.content)?, content.source))
}

struct ManifestContent {
    content: String,
    source: KnowledgeManifestSource,
}

fn builtin_manifest_content() -> anyhow::Result<ManifestContent> {
    let current_dir = std::env::current_dir()?;
    manifest_content_from(env_manifest_path(), &current_dir)
}

fn env_manifest_path() -> Option<PathBuf> {
    std::env::var_os(MANIFEST_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn manifest_content_from(
    env_path: Option<PathBuf>,
    start: &Path,
) -> anyhow::Result<ManifestContent> {
    if let Some(path) = env_path {
        return Ok(ManifestContent {
            content: std::fs::read_to_string(&path)?,
            source: KnowledgeManifestSource::env(path),
        });
    }

    if let Some(path) = discover_workspace_manifest_from(start) {
        return Ok(ManifestContent {
            content: std::fs::read_to_string(&path)?,
            source: KnowledgeManifestSource::workspace(path),
        });
    }

    Ok(ManifestContent {
        content: BUILTIN_INPUTS.to_string(),
        source: KnowledgeManifestSource::embedded(),
    })
}

fn discover_workspace_manifest_from(start: &Path) -> Option<PathBuf> {
    for dir in start.ancestors() {
        let candidate = dir.join(MANIFEST_RELATIVE_PATH);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn builtin_report() -> anyhow::Result<KnowledgeInputsReport> {
    let (manifest, source) = builtin_manifest_with_source()?;
    report_from_manifest_with_source(&manifest, source)
}

pub fn builtin_audit() -> anyhow::Result<KnowledgeInputsAudit> {
    let (manifest, source) = builtin_manifest_with_source()?;
    audit_manifest_with_source(&manifest, source)
}

pub fn ingest_plan_payload(input_id: Option<&str>) -> anyhow::Result<Value> {
    let report = builtin_report()?;
    let audit = builtin_audit()?;
    let mut inputs = Vec::new();

    for input in &report.inputs {
        if input_id.is_some_and(|wanted| wanted != input.id) {
            continue;
        }
        inputs.push(json!({
            "id": input.id.clone(),
            "kind": input.kind.clone(),
            "category": input.category.clone(),
            "path": input.path.clone(),
            "resolved_path": input.resolved_path.clone(),
            "exists": input.exists,
            "source_url": input.source_url.clone(),
            "source_checked_at": input.source_checked_at.clone(),
            "upstream_ref": input.upstream_ref.clone(),
            "license": input.license.clone(),
            "provenance_policy": input.provenance_policy.clone(),
            "runtime_adoption_gate": input.runtime_adoption_gate.clone(),
            "planned_action": planned_ingest_action(&input.kind, input.source_url.as_deref()),
            "s3_pipeline_plan": crate::pipeline::s3_ingest_pipeline_plan(input),
            "mutates": false,
        }));
    }

    if input_id.is_some() && inputs.is_empty() {
        anyhow::bail!("unknown knowledge input: {}", input_id.unwrap());
    }

    Ok(json!({
        "dry_run": true,
        "mutates": false,
        "s3_pipeline_contract": crate::pipeline::s3_ingest_pipeline_contract(),
        "registry_ok": audit.ok,
        "manifest_source": report.manifest_source,
        "audit_errors": audit.errors,
        "audit_warnings": audit.warnings,
        "input_filter": input_id,
        "inputs": inputs,
        "global_gates": [
            "explicit operator approval before mutating ingest",
            "source hash and provenance capture before extraction",
            "EXTRACTED/INFERRED/AMBIGUOUS epistemology labels before graph write",
            "RAGAS-style eval and graph reviewer checks before BFF/UI exposure",
            "browser/BFF/E2E proof before user-facing Platform OS exposure",
            "license/provenance review before executable upstream adoption"
        ],
        "karpathy_patterns": [
            "raw source corpus before generated summaries",
            "single narrow editable surface for autonomous loops",
            "fixed metrics and time budgets for comparable experiments",
            "human and LLM-readable repo artifacts",
            "paper/repo recommendation as review-oriented tooling",
            "explicit assumptions, surgical edits, and verifiable success criteria for agent work",
            "declarative goals plus tests-first loops for long-running agents",
            "IDE/review surface beside agent sessions",
            "scope-diff review to catch orthogonal edits and silent cleanup",
            "anti-overcomplication review before expanding abstractions",
            "browser/BFF/E2E proof loop for user-facing Platform OS behavior"
        ],
    }))
}

pub fn planned_ingest_action(kind: &str, source_url: Option<&str>) -> &'static str {
    match (kind, source_url.is_some()) {
        ("directory", _) => "scan-directory-metadata",
        ("markdown", true) => "read-provenance-note-and-register-upstream",
        ("markdown", false) => "read-markdown-note",
        ("pdf", _) => "register-pdf-for-explicit-extraction",
        ("json", _) => "validate-json-registry-artifact",
        _ => "inspect-manifest-entry",
    }
}

pub fn report_from_manifest(manifest: &InputsManifest) -> anyhow::Result<KnowledgeInputsReport> {
    report_from_manifest_with_source(manifest, KnowledgeManifestSource::provided())
}

fn report_from_manifest_with_source(
    manifest: &InputsManifest,
    manifest_source: KnowledgeManifestSource,
) -> anyhow::Result<KnowledgeInputsReport> {
    let inputs = manifest
        .input
        .iter()
        .map(|input| {
            let resolved_path = resolve_user_path(&input.path)?;
            let exists = resolved_path.exists();
            Ok(KnowledgeInputStatus {
                id: input.id.clone(),
                kind: input.kind.clone(),
                category: input.category.clone(),
                path: input.path.clone(),
                resolved_path,
                title: input.title.clone(),
                ingest: input.ingest.clone(),
                source_url: input.source_url.clone(),
                source_checked_at: input.source_checked_at.clone(),
                upstream_ref: input.upstream_ref.clone(),
                license: input.license.clone(),
                provenance_policy: input.provenance_policy.clone(),
                runtime_adoption_gate: input.runtime_adoption_gate.clone(),
                exists,
                notes: input.notes.clone(),
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    let tools = manifest
        .tool
        .iter()
        .map(|tool| KnowledgeToolStatus {
            id: tool.id.clone(),
            kind: tool.kind.clone(),
            command: tool.command.clone(),
            expected_version: tool.expected_version.clone(),
            available: resolve_command(&tool.command).is_some(),
            resolved_path: resolve_command(&tool.command),
            notes: tool.notes.clone(),
        })
        .collect();

    Ok(KnowledgeInputsReport {
        manifest_version: manifest.version,
        manifest_source,
        inputs,
        tools,
    })
}

pub fn audit_manifest(manifest: &InputsManifest) -> anyhow::Result<KnowledgeInputsAudit> {
    audit_manifest_with_source(manifest, KnowledgeManifestSource::provided())
}

fn audit_manifest_with_source(
    manifest: &InputsManifest,
    manifest_source: KnowledgeManifestSource,
) -> anyhow::Result<KnowledgeInputsAudit> {
    let report = report_from_manifest_with_source(manifest, manifest_source)?;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    audit_duplicate_ids(
        manifest.input.iter().map(|input| input.id.as_str()),
        "duplicate-input-id",
        &mut errors,
    );
    audit_duplicate_ids(
        manifest.tool.iter().map(|tool| tool.id.as_str()),
        "duplicate-tool-id",
        &mut errors,
    );

    for input in &report.inputs {
        if !matches!(
            input.kind.as_str(),
            "directory" | "markdown" | "pdf" | "json"
        ) {
            errors.push(finding(
                "invalid-input-kind",
                Some(&input.id),
                Some(&input.path),
                format!("input {} has unsupported kind {}", input.id, input.kind),
            ));
        }
        if input.ingest != "manual" {
            errors.push(finding(
                "invalid-ingest-mode",
                Some(&input.id),
                Some(&input.path),
                format!(
                    "input {} has unsupported ingest mode {}",
                    input.id, input.ingest
                ),
            ));
        }
        if !input.exists {
            errors.push(finding(
                "missing-input",
                Some(&input.id),
                Some(&input.path),
                format!("input {} does not exist at {}", input.id, input.path),
            ));
            continue;
        }
        match input.kind.as_str() {
            "directory" if !input.resolved_path.is_dir() => errors.push(finding(
                "input-kind-mismatch",
                Some(&input.id),
                Some(&input.path),
                format!(
                    "input {} is kind directory but path is not a directory",
                    input.id
                ),
            )),
            "markdown" | "pdf" | "json" if !input.resolved_path.is_file() => errors.push(finding(
                "input-kind-mismatch",
                Some(&input.id),
                Some(&input.path),
                format!(
                    "input {} is kind {} but path is not a file",
                    input.id, input.kind
                ),
            )),
            _ => {}
        }
    }

    for tool in &report.tools {
        if tool.kind != "external-cli" {
            errors.push(finding(
                "invalid-tool-kind",
                Some(&tool.id),
                Some(&tool.command),
                format!("tool {} has unsupported kind {}", tool.id, tool.kind),
            ));
        }
        if !tool.available {
            warnings.push(finding(
                "missing-tool",
                Some(&tool.id),
                Some(&tool.command),
                format!("tool {} is not available on PATH", tool.id),
            ));
        }
    }

    audit_handoff_folder_coverage(&report.inputs, &mut errors)?;

    Ok(KnowledgeInputsAudit {
        manifest_version: report.manifest_version,
        manifest_source: report.manifest_source,
        ok: errors.is_empty(),
        inputs: report.inputs.len(),
        tools: report.tools.len(),
        errors,
        warnings,
    })
}

fn audit_duplicate_ids<'a>(
    ids: impl Iterator<Item = &'a str>,
    code: &str,
    errors: &mut Vec<KnowledgeAuditFinding>,
) {
    let mut counts = BTreeMap::<&str, usize>::new();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }
    for (id, count) in counts {
        if count > 1 {
            errors.push(finding(
                code,
                Some(id),
                None,
                format!("{id} appears {count} times"),
            ));
        }
    }
}

fn audit_handoff_folder_coverage(
    inputs: &[KnowledgeInputStatus],
    errors: &mut Vec<KnowledgeAuditFinding>,
) -> anyhow::Result<()> {
    let Some(index) = inputs.iter().find(|input| input.id == "nido-handoff-index") else {
        return Ok(());
    };
    let Some(handoff_root) = index.resolved_path.parent() else {
        return Ok(());
    };
    if !handoff_root.is_dir() {
        return Ok(());
    }

    let registered_dirs = inputs
        .iter()
        .filter(|input| input.category == "handoff" && input.kind == "directory")
        .map(|input| normalize_existing_path(&input.resolved_path))
        .collect::<BTreeSet<_>>();

    for entry in std::fs::read_dir(handoff_root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let normalized = normalize_existing_path(&path);
        if !registered_dirs.contains(&normalized) {
            let display = path.display().to_string();
            errors.push(finding(
                "handoff-folder-unregistered",
                None,
                Some(&display),
                format!("handoff folder is not registered as a directory input: {display}"),
            ));
        }
    }

    Ok(())
}

fn normalize_existing_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn finding(
    code: &str,
    id: Option<&str>,
    path: Option<&str>,
    message: impl Into<String>,
) -> KnowledgeAuditFinding {
    KnowledgeAuditFinding {
        code: code.to_string(),
        id: id.map(str::to_string),
        path: path.map(str::to_string),
        message: message.into(),
    }
}

fn resolve_user_path(path: &str) -> anyhow::Result<PathBuf> {
    let home = dirs::home_dir();
    resolve_user_path_with_home(path, home.as_deref())
}

fn resolve_user_path_with_home(path: &str, home: Option<&Path>) -> anyhow::Result<PathBuf> {
    if let Some(rest) = path.strip_prefix("~/") {
        let home = home.ok_or_else(|| anyhow::anyhow!("no HOME"))?;
        return Ok(home.join(rest));
    }
    let raw = PathBuf::from(path);
    if raw.is_absolute() {
        Ok(raw)
    } else {
        Ok(std::env::current_dir()?.join(raw))
    }
}

fn resolve_command(command: &str) -> Option<PathBuf> {
    if command.contains(std::path::MAIN_SEPARATOR) {
        let path = PathBuf::from(command);
        return path.exists().then_some(path);
    }
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|dir| dir.join(command))
        .find(|candidate| is_executable_file(candidate))
}

fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn builtin_manifest_registers_memory_layer_and_graphify() {
        let manifest = builtin_manifest().unwrap();

        assert!(manifest.input.iter().any(|i| i.id == "memory-layer-pdf"));
        assert!(manifest.tool.iter().any(|t| t.id == "graphify"));
        assert_eq!(manifest.version, 1);
    }

    #[test]
    fn report_preserves_research_input_provenance_metadata() {
        let manifest = builtin_manifest().unwrap();
        let report = report_from_manifest(&manifest).unwrap();
        let input = report
            .inputs
            .iter()
            .find(|input| input.id == "understand-anything-adoption")
            .expect("Understand-Anything input");

        assert_eq!(
            input.source_url.as_deref(),
            Some("https://github.com/Lum1104/Understand-Anything")
        );
        assert_eq!(input.source_checked_at.as_deref(), Some("2026-05-27"));
        assert!(input
            .upstream_ref
            .as_deref()
            .is_some_and(|upstream_ref| { upstream_ref.contains("github repository page") }));
        assert_eq!(input.license.as_deref(), Some("MIT"));
        assert!(input
            .provenance_policy
            .as_deref()
            .is_some_and(|policy| policy.contains("research-benchmark-only")));
        assert!(input
            .runtime_adoption_gate
            .as_deref()
            .is_some_and(|gate| gate.contains("operator approval")));
    }

    #[test]
    fn report_resolves_tilde_paths_under_home() {
        let tmp = TempDir::new().unwrap();
        let target = tmp
            .path()
            .join("Dropbox/Shared/05-Notes/the-memory-layer.pdf");

        let resolved = resolve_user_path_with_home(
            "~/Dropbox/Shared/05-Notes/the-memory-layer.pdf",
            Some(tmp.path()),
        )
        .unwrap();

        assert_eq!(resolved, target);
    }

    #[test]
    fn workspace_manifest_discovery_walks_up_from_nested_dir() {
        let tmp = TempDir::new().unwrap();
        let manifest = tmp.path().join(MANIFEST_RELATIVE_PATH);
        std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        std::fs::write(&manifest, "version = 1\n").unwrap();
        let nested = tmp.path().join("crates/nido-graphrag/src");
        std::fs::create_dir_all(&nested).unwrap();

        assert_eq!(
            discover_workspace_manifest_from(&nested).as_deref(),
            Some(manifest.as_path())
        );
    }

    #[test]
    fn manifest_content_prefers_env_path_over_workspace_manifest() {
        let tmp = TempDir::new().unwrap();
        let env_manifest = tmp.path().join("override.toml");
        std::fs::write(&env_manifest, "version = 1\n").unwrap();
        let workspace_manifest = tmp.path().join(MANIFEST_RELATIVE_PATH);
        std::fs::create_dir_all(workspace_manifest.parent().unwrap()).unwrap();
        std::fs::write(&workspace_manifest, "version = 2\n").unwrap();
        let nested = tmp.path().join("crates/nido-graphrag/src");
        std::fs::create_dir_all(&nested).unwrap();

        let content = manifest_content_from(Some(env_manifest.clone()), &nested).unwrap();

        assert_eq!(content.source.kind, "env");
        assert_eq!(content.source.path.as_deref(), Some(env_manifest.as_path()));
        assert_eq!(parse_manifest(&content.content).unwrap().version, 1);
    }

    #[test]
    fn manifest_content_records_workspace_source() {
        let tmp = TempDir::new().unwrap();
        let manifest = tmp.path().join(MANIFEST_RELATIVE_PATH);
        std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        std::fs::write(&manifest, "version = 1\n").unwrap();
        let nested = tmp.path().join("crates/nido-graphrag/src");
        std::fs::create_dir_all(&nested).unwrap();

        let content = manifest_content_from(None, &nested).unwrap();

        assert_eq!(content.source.kind, "workspace");
        assert_eq!(content.source.path.as_deref(), Some(manifest.as_path()));
        assert!(!content.source.embedded);
    }

    #[test]
    fn report_marks_missing_paths_without_failing() {
        let tmp = TempDir::new().unwrap();
        let missing = tmp.path().join("missing.md");
        let manifest = parse_manifest(&format!(
            r#"
version = 1
[[input]]
id = "missing"
kind = "markdown"
category = "handoff"
path = "{}"
title = "Missing"
ingest = "manual"
"#,
            missing.display()
        ))
        .unwrap();

        let report = report_from_manifest(&manifest).unwrap();

        assert!(!report.inputs[0].exists);
    }

    #[test]
    fn audit_fails_missing_and_duplicate_inputs() {
        let tmp = TempDir::new().unwrap();
        let missing = tmp.path().join("missing.md");
        let manifest = parse_manifest(&format!(
            r#"
version = 1
[[input]]
id = "duplicate"
kind = "markdown"
category = "handoff"
path = "{}"
title = "Missing"
ingest = "manual"

[[input]]
id = "duplicate"
kind = "markdown"
category = "handoff"
path = "{}"
title = "Missing again"
ingest = "manual"
"#,
            missing.display(),
            missing.display()
        ))
        .unwrap();

        let audit = audit_manifest(&manifest).unwrap();

        assert!(!audit.ok);
        assert!(audit.errors.iter().any(|finding| {
            finding.code == "duplicate-input-id" && finding.id.as_deref() == Some("duplicate")
        }));
        assert!(audit
            .errors
            .iter()
            .any(|finding| finding.code == "missing-input"));
    }

    #[test]
    fn audit_fails_unregistered_handoff_folder() {
        let tmp = TempDir::new().unwrap();
        let handoff_root = tmp.path().join("dev/_handoffs");
        let registered = handoff_root.join("registered");
        let unregistered = handoff_root.join("unregistered");
        std::fs::create_dir_all(&registered).unwrap();
        std::fs::create_dir_all(&unregistered).unwrap();
        let readme = handoff_root.join("README.md");
        std::fs::write(&readme, "# handoffs\n").unwrap();
        let manifest = parse_manifest(&format!(
            r#"
version = 1
[[input]]
id = "nido-handoff-index"
kind = "markdown"
category = "handoff"
path = "{}"
title = "Index"
ingest = "manual"

[[input]]
id = "registered-handoffs"
kind = "directory"
category = "handoff"
path = "{}"
title = "Registered"
ingest = "manual"
"#,
            readme.display(),
            registered.display()
        ))
        .unwrap();

        let audit = audit_manifest(&manifest).unwrap();

        assert!(!audit.ok);
        assert!(audit.errors.iter().any(|finding| {
            finding.code == "handoff-folder-unregistered"
                && finding
                    .path
                    .as_deref()
                    .is_some_and(|path| path.ends_with("unregistered"))
        }));
    }

    #[test]
    fn builtin_audit_is_clean_for_registered_handoffs() {
        let audit = builtin_audit().unwrap();

        assert!(audit.ok, "{:?}", audit.errors);
        assert!(audit.inputs >= 13, "{audit:?}");
        assert!(audit.tools >= 1, "{audit:?}");
    }
}
