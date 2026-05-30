// SPDX-License-Identifier: Apache-2.0

//! Public backend profile catalog for Nido GraphRAG.
//!
//! These are capability profiles, not hard-coded service requirements. The
//! public crate stays portable and private deployments can bind these profiles
//! to Postgres, Qdrant, object storage, or managed provider services.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackendPosture {
    PublicPortableDefault,
    PublicOptional,
    PrivateOverlay,
}

impl BackendPosture {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PublicPortableDefault => "public-portable-default",
            Self::PublicOptional => "public-optional",
            Self::PrivateOverlay => "private-overlay",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RagBackendProfile {
    pub name: &'static str,
    pub kind: &'static str,
    pub role: &'static str,
    pub posture: BackendPosture,
    pub notes: &'static [&'static str],
}

pub const RAG_BACKEND_PROFILES: &[RagBackendProfile] = &[
    RagBackendProfile {
        name: "local-json",
        kind: "embedded-document-store",
        role: "public default for local-first graph snapshots, tests, and demos",
        posture: BackendPosture::PublicPortableDefault,
        notes: &[
            "no daemon required",
            "safe for public examples",
            "suited for bootstrap, tests, and offline work",
        ],
    },
    RagBackendProfile {
        name: "postgres-pgvector",
        kind: "relational-vector-store",
        role: "durable graph, provenance, policy, and vector metadata store",
        posture: BackendPosture::PublicOptional,
        notes: &[
            "ACID records for nodes, edges, tasks, review evidence, and legal provenance",
            "vector indexes for semantic retrieval when pgvector is enabled",
            "best first durable backend because SQL remains inspectable and portable",
        ],
    },
    RagBackendProfile {
        name: "qdrant",
        kind: "vector-search-service",
        role: "high-throughput dense, sparse, and hybrid retrieval sidecar",
        posture: BackendPosture::PublicOptional,
        notes: &[
            "keeps vector serving decoupled from transactional state",
            "fits hybrid retrieval, reranking, and collection-level payload filters",
            "can run local or remote without changing Nido's graph schema",
        ],
    },
    RagBackendProfile {
        name: "object-storage",
        kind: "artifact-store",
        role: "source chunks, SBOMs, attestations, graph exports, and audit bundles",
        posture: BackendPosture::PublicOptional,
        notes: &[
            "stores large immutable evidence outside the relational hot path",
            "keeps release, legal, and RAG artifacts addressable by content digest",
        ],
    },
    RagBackendProfile {
        name: "managed-provider-vector-store",
        kind: "provider-retrieval-service",
        role: "optional provider-native retrieval for teams already using that API",
        posture: BackendPosture::PrivateOverlay,
        notes: &[
            "private overlays own credentials, retention, tenant policy, and data residency",
            "public Nido only records the adapter contract and redacted metadata",
        ],
    },
];

pub fn list_backend_profiles() -> &'static [RagBackendProfile] {
    RAG_BACKEND_PROFILES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_profiles_keep_public_default() {
        let first = RAG_BACKEND_PROFILES.first().unwrap();
        assert_eq!(first.name, "local-json");
        assert_eq!(first.posture, BackendPosture::PublicPortableDefault);
    }
}
