// SPDX-License-Identifier: Apache-2.0

//! Idempotent DDL for the nido-graphrag persistence layer.

/// SQL to create the `sim_graph_node` table and its indexes.
pub const CREATE_NODE_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS sim_graph_node (
    id          TEXT PRIMARY KEY,
    run_id      TEXT NOT NULL,
    kind        TEXT NOT NULL,
    label       TEXT NOT NULL,
    source_uri  TEXT,
    source_url  TEXT,
    source_hash TEXT,
    source_checked_at TEXT,
    provenance_policy TEXT,
    runtime_adoption_gate TEXT,
    epistemology TEXT NOT NULL DEFAULT 'EXTRACTED',
    observed_at TIMESTAMPTZ,
    attrs       JSONB NOT NULL DEFAULT '{}'::jsonb,
    embedding   vector(1024)
);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_run_id ON sim_graph_node(run_id);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_kind ON sim_graph_node(kind);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_source_hash ON sim_graph_node(source_hash);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_epistemology ON sim_graph_node(epistemology);
"#;

/// SQL to create the `sim_graph_edge` table and its indexes.
pub const CREATE_EDGE_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS sim_graph_edge (
    id          BIGSERIAL PRIMARY KEY,
    run_id      TEXT NOT NULL,
    src         TEXT NOT NULL,
    dst         TEXT NOT NULL,
    kind        TEXT NOT NULL,
    weight      DOUBLE PRECISION NOT NULL DEFAULT 1.0,
    source_uri  TEXT,
    source_url  TEXT,
    source_hash TEXT,
    source_checked_at TEXT,
    provenance_policy TEXT,
    runtime_adoption_gate TEXT,
    epistemology TEXT NOT NULL DEFAULT 'INFERRED',
    retrieval_stage TEXT,
    temporal_valid_from TIMESTAMPTZ,
    temporal_valid_to TIMESTAMPTZ,
    observed_at TIMESTAMPTZ,
    attrs       JSONB NOT NULL DEFAULT '{}'::jsonb
);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_run_id ON sim_graph_edge(run_id);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_src ON sim_graph_edge(src);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_dst ON sim_graph_edge(dst);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_source_hash ON sim_graph_edge(source_hash);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_epistemology ON sim_graph_edge(epistemology);
"#;

/// Combined DDL for both tables.
pub const FULL_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS sim_graph_node (
    id          TEXT PRIMARY KEY,
    run_id      TEXT NOT NULL,
    kind        TEXT NOT NULL,
    label       TEXT NOT NULL,
    source_uri  TEXT,
    source_url  TEXT,
    source_hash TEXT,
    source_checked_at TEXT,
    provenance_policy TEXT,
    runtime_adoption_gate TEXT,
    epistemology TEXT NOT NULL DEFAULT 'EXTRACTED',
    observed_at TIMESTAMPTZ,
    attrs       JSONB NOT NULL DEFAULT '{}'::jsonb,
    embedding   vector(1024)
);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_run_id ON sim_graph_node(run_id);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_kind ON sim_graph_node(kind);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_source_hash ON sim_graph_node(source_hash);
CREATE INDEX IF NOT EXISTS idx_sim_graph_node_epistemology ON sim_graph_node(epistemology);

CREATE TABLE IF NOT EXISTS sim_graph_edge (
    id          BIGSERIAL PRIMARY KEY,
    run_id      TEXT NOT NULL,
    src         TEXT NOT NULL,
    dst         TEXT NOT NULL,
    kind        TEXT NOT NULL,
    weight      DOUBLE PRECISION NOT NULL DEFAULT 1.0,
    source_uri  TEXT,
    source_url  TEXT,
    source_hash TEXT,
    source_checked_at TEXT,
    provenance_policy TEXT,
    runtime_adoption_gate TEXT,
    epistemology TEXT NOT NULL DEFAULT 'INFERRED',
    retrieval_stage TEXT,
    temporal_valid_from TIMESTAMPTZ,
    temporal_valid_to TIMESTAMPTZ,
    observed_at TIMESTAMPTZ,
    attrs       JSONB NOT NULL DEFAULT '{}'::jsonb
);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_run_id ON sim_graph_edge(run_id);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_src ON sim_graph_edge(src);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_dst ON sim_graph_edge(dst);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_source_hash ON sim_graph_edge(source_hash);
CREATE INDEX IF NOT EXISTS idx_sim_graph_edge_epistemology ON sim_graph_edge(epistemology);
"#;

/// Alias for [`FULL_SCHEMA`].
pub const SCHEMA: &str = FULL_SCHEMA;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_has_first_class_source_provenance_columns() {
        for required in [
            "source_uri",
            "source_url",
            "source_hash",
            "source_checked_at",
            "provenance_policy",
            "runtime_adoption_gate",
            "epistemology TEXT NOT NULL DEFAULT 'EXTRACTED'",
            "epistemology TEXT NOT NULL DEFAULT 'INFERRED'",
            "temporal_valid_from TIMESTAMPTZ",
            "idx_sim_graph_node_source_hash",
            "idx_sim_graph_edge_source_hash",
        ] {
            assert!(SCHEMA.contains(required), "schema missing {required}");
        }
    }
}
