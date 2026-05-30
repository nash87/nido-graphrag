// SPDX-License-Identifier: Apache-2.0

//! HybridRAG planning and static score blending.
//!
//! This module is deliberately planner-only. It models the GraphRAG/Qdrant
//! retrieval contract and can rank caller-supplied candidates, but it never
//! opens a vector store, queries a graph store, calls a model, or exposes a
//! runtime answer.

use serde::{Deserialize, Serialize};

pub const GRAPHRAG_QUERY_OVERVIEW_URL: &str =
    "https://microsoft.github.io/graphrag/query/overview/";
pub const QDRANT_HYBRID_QUERIES_URL: &str =
    "https://qdrant.tech/documentation/search/hybrid-queries/";
pub const RAGAS_METRICS_URL: &str =
    "https://docs.ragas.io/en/stable/concepts/metrics/available_metrics/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HybridFusionMethod {
    WeightedAlpha,
    ReciprocalRankFusion,
    DistributionBasedScoreFusion,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridRagPlan {
    pub plan_id: String,
    pub alpha_vector_weight: f64,
    pub limit: u32,
    pub prefetch_limit: u32,
    pub fusion_method: HybridFusionMethod,
    pub dense_vector_leg: bool,
    pub sparse_vector_leg: bool,
    pub graph_leg: bool,
    pub community_leg: bool,
    pub source_urls: Vec<String>,
    pub required_eval_metrics: Vec<String>,
    pub browser_proof_required: bool,
    pub provenance_required: bool,
    pub review_only: bool,
    pub runtime_supported: bool,
}

impl HybridRagPlan {
    pub fn sota_2026_contract() -> Self {
        Self {
            plan_id: "nido.hybridrag.sota2026.contract".into(),
            alpha_vector_weight: 0.62,
            limit: 10,
            prefetch_limit: 40,
            fusion_method: HybridFusionMethod::WeightedAlpha,
            dense_vector_leg: true,
            sparse_vector_leg: true,
            graph_leg: true,
            community_leg: true,
            source_urls: vec![
                GRAPHRAG_QUERY_OVERVIEW_URL.into(),
                QDRANT_HYBRID_QUERIES_URL.into(),
                RAGAS_METRICS_URL.into(),
            ],
            required_eval_metrics: vec![
                "faithfulness".into(),
                "response_relevancy".into(),
                "context_precision".into(),
                "context_recall".into(),
                "context_entities_recall".into(),
                "noise_sensitivity".into(),
            ],
            browser_proof_required: true,
            provenance_required: true,
            review_only: true,
            runtime_supported: false,
        }
    }

    pub fn readiness_report(&self) -> HybridRagReadiness {
        let mut missing_gates = Vec::new();
        let mut review_reasons = Vec::new();

        if self.plan_id.trim().is_empty() {
            missing_gates.push("plan_id_required".into());
        }
        if !self.alpha_vector_weight.is_finite() || !(0.0..=1.0).contains(&self.alpha_vector_weight)
        {
            missing_gates.push("alpha_vector_weight_between_0_and_1_required".into());
        }
        if self.limit == 0 {
            missing_gates.push("positive_limit_required".into());
        }
        if self.prefetch_limit < self.limit {
            missing_gates.push("prefetch_limit_must_cover_limit".into());
        }
        if !self.dense_vector_leg {
            missing_gates.push("dense_vector_leg_required".into());
        }
        if !self.sparse_vector_leg {
            missing_gates.push("sparse_vector_leg_required".into());
        }
        if !self.graph_leg {
            missing_gates.push("graph_leg_required".into());
        }
        if !self.community_leg {
            review_reasons.push("community_leg_missing_limits_graphrag_global_or_drift".into());
        }
        if !self.source_urls.iter().any(|url| url.contains("graphrag")) {
            missing_gates.push("graphrag_source_required".into());
        }
        if !self
            .source_urls
            .iter()
            .any(|url| url.contains("qdrant.tech"))
        {
            missing_gates.push("qdrant_hybrid_source_required".into());
        }
        for metric in [
            "faithfulness",
            "response_relevancy",
            "context_precision",
            "context_recall",
        ] {
            if !self
                .required_eval_metrics
                .iter()
                .any(|value| value == metric)
            {
                missing_gates.push(format!("{metric}_metric_required"));
            }
        }
        if !self.browser_proof_required {
            missing_gates.push("browser_proof_required".into());
        }
        if !self.provenance_required {
            missing_gates.push("provenance_required".into());
        }
        if !self.review_only {
            review_reasons
                .push("hybrid_plan_must_remain_review_only_until_runtime_gates_pass".into());
        }
        if self.runtime_supported {
            review_reasons.push(
                "runtime_supported_must_stay_false_until_real_store_eval_browser_proof".into(),
            );
        }

        HybridRagReadiness {
            plan_id: self.plan_id.clone(),
            ready_for_hybrid_contract: missing_gates.is_empty() && review_reasons.is_empty(),
            vector_store_allowed: false,
            graph_query_allowed: false,
            model_call_allowed: false,
            eval_run_allowed: false,
            browser_run_allowed: false,
            mutation_allowed: false,
            runtime_retrieval_allowed: false,
            missing_gates,
            review_reasons,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridRagReadiness {
    pub plan_id: String,
    pub ready_for_hybrid_contract: bool,
    pub vector_store_allowed: bool,
    pub graph_query_allowed: bool,
    pub model_call_allowed: bool,
    pub eval_run_allowed: bool,
    pub browser_run_allowed: bool,
    pub mutation_allowed: bool,
    pub runtime_retrieval_allowed: bool,
    pub missing_gates: Vec<String>,
    pub review_reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridRagCandidate {
    pub candidate_id: String,
    pub label: String,
    pub vector_score: Option<f64>,
    pub graph_score: Option<f64>,
    pub source_url: Option<String>,
    pub source_checked_at: Option<String>,
    pub source_hash: Option<String>,
    pub provenance_policy: Option<String>,
}

impl HybridRagCandidate {
    fn has_required_provenance(&self) -> bool {
        string_present(&self.source_url)
            && string_present(&self.source_checked_at)
            && string_present(&self.source_hash)
            && string_present(&self.provenance_policy)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridRagRankedCandidate {
    pub candidate_id: String,
    pub label: String,
    pub combined_score: f64,
    pub vector_score: f64,
    pub graph_score: f64,
    pub provenance_ready: bool,
    pub requires_review: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridRagRankingReport {
    pub readiness: HybridRagReadiness,
    pub ranked: Vec<HybridRagRankedCandidate>,
    pub runtime_retrieval_allowed: bool,
}

pub fn validate_hybrid_rank_request(
    plan: Option<&HybridRagPlan>,
    candidates: &[HybridRagCandidate],
) -> Result<(), String> {
    if candidates.is_empty() {
        return Err("candidates must contain at least one caller-supplied candidate".into());
    }

    for candidate in candidates {
        if candidate.candidate_id.trim().is_empty() {
            return Err("candidate_id must not be empty".into());
        }
        if candidate.label.trim().is_empty() {
            return Err(format!(
                "label must not be empty for candidate {}",
                candidate.candidate_id
            ));
        }
    }

    if let Some(plan) = plan {
        let readiness = plan.readiness_report();
        if !readiness.ready_for_hybrid_contract {
            let mut reasons = readiness.missing_gates;
            reasons.extend(readiness.review_reasons);
            let reason = if reasons.is_empty() {
                "unknown readiness failure".to_string()
            } else {
                reasons.join(", ")
            };
            return Err(format!("hybrid plan is not ready: {reason}"));
        }
    }

    Ok(())
}

pub fn rank_hybrid_candidates(
    plan: &HybridRagPlan,
    candidates: &[HybridRagCandidate],
) -> HybridRagRankingReport {
    let readiness = plan.readiness_report();
    let alpha = plan.alpha_vector_weight.clamp(0.0, 1.0);
    let graph_weight = 1.0 - alpha;

    let mut ranked = candidates
        .iter()
        .map(|candidate| {
            let vector_score = bounded_score(candidate.vector_score);
            let graph_score = bounded_score(candidate.graph_score);
            let provenance_ready = candidate.has_required_provenance();
            HybridRagRankedCandidate {
                candidate_id: candidate.candidate_id.clone(),
                label: candidate.label.clone(),
                combined_score: (alpha * vector_score) + (graph_weight * graph_score),
                vector_score,
                graph_score,
                provenance_ready,
                requires_review: !provenance_ready,
            }
        })
        .collect::<Vec<_>>();

    ranked.sort_by(|left, right| {
        right
            .combined_score
            .partial_cmp(&left.combined_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.candidate_id.cmp(&right.candidate_id))
    });

    HybridRagRankingReport {
        readiness,
        ranked,
        runtime_retrieval_allowed: false,
    }
}

fn bounded_score(score: Option<f64>) -> f64 {
    score
        .filter(|score| score.is_finite())
        .map(|score| score.clamp(0.0, 1.0))
        .unwrap_or(0.0)
}

fn string_present(value: &Option<String>) -> bool {
    value.as_ref().is_some_and(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sota_contract_is_ready_but_runtime_retrieval_stays_closed() {
        let plan = HybridRagPlan::sota_2026_contract();
        let report = plan.readiness_report();

        assert!(report.ready_for_hybrid_contract);
        assert!(!report.runtime_retrieval_allowed);
        assert!(!report.vector_store_allowed);
        assert!(!report.graph_query_allowed);
        assert!(
            plan.source_urls
                .iter()
                .any(|url| url == QDRANT_HYBRID_QUERIES_URL)
        );
        assert!(
            plan.required_eval_metrics
                .iter()
                .any(|metric| metric == "faithfulness")
        );
    }

    #[test]
    fn hybrid_alpha_blends_vector_and_graph_scores() {
        let mut plan = HybridRagPlan::sota_2026_contract();
        plan.alpha_vector_weight = 0.75;
        let candidates = vec![
            candidate("vector-heavy", Some(0.9), Some(0.1)),
            candidate("graph-heavy", Some(0.2), Some(1.0)),
        ];

        let report = rank_hybrid_candidates(&plan, &candidates);

        assert_eq!(report.ranked[0].candidate_id, "vector-heavy");
        assert!(report.ranked[0].combined_score > report.ranked[1].combined_score);
        assert!(!report.runtime_retrieval_allowed);
    }

    #[test]
    fn graph_weight_can_dominate_when_alpha_is_low() {
        let mut plan = HybridRagPlan::sota_2026_contract();
        plan.alpha_vector_weight = 0.2;
        let candidates = vec![
            candidate("vector-heavy", Some(0.9), Some(0.1)),
            candidate("graph-heavy", Some(0.2), Some(1.0)),
        ];

        let report = rank_hybrid_candidates(&plan, &candidates);

        assert_eq!(report.ranked[0].candidate_id, "graph-heavy");
    }

    #[test]
    fn prefetch_limit_must_cover_limit() {
        let mut plan = HybridRagPlan::sota_2026_contract();
        plan.limit = 20;
        plan.prefetch_limit = 10;

        let report = plan.readiness_report();

        assert!(!report.ready_for_hybrid_contract);
        assert!(
            report
                .missing_gates
                .contains(&"prefetch_limit_must_cover_limit".into())
        );
    }

    #[test]
    fn candidates_without_provenance_require_review() {
        let plan = HybridRagPlan::sota_2026_contract();
        let mut candidate = candidate("missing-provenance", Some(0.8), Some(0.8));
        candidate.source_hash = None;

        let report = rank_hybrid_candidates(&plan, &[candidate]);

        assert!(!report.ranked[0].provenance_ready);
        assert!(report.ranked[0].requires_review);
    }

    #[test]
    fn rank_request_validation_rejects_empty_candidate_sets() {
        let plan = HybridRagPlan::sota_2026_contract();

        let error = validate_hybrid_rank_request(Some(&plan), &[]).unwrap_err();

        assert!(error.contains("at least one caller-supplied candidate"));
    }

    #[test]
    fn rank_request_validation_rejects_unready_custom_plan() {
        let mut plan = HybridRagPlan::sota_2026_contract();
        plan.prefetch_limit = 1;
        plan.limit = 10;
        let candidates = vec![candidate("candidate", Some(0.8), Some(0.8))];

        let error = validate_hybrid_rank_request(Some(&plan), &candidates).unwrap_err();

        assert!(error.contains("prefetch_limit_must_cover_limit"));
    }

    fn candidate(
        id: &str,
        vector_score: Option<f64>,
        graph_score: Option<f64>,
    ) -> HybridRagCandidate {
        HybridRagCandidate {
            candidate_id: id.into(),
            label: id.into(),
            vector_score,
            graph_score,
            source_url: Some(GRAPHRAG_QUERY_OVERVIEW_URL.into()),
            source_checked_at: Some("2026-05-27".into()),
            source_hash: Some(
                "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            ),
            provenance_policy: Some("official-or-reviewed-source".into()),
        }
    }
}
