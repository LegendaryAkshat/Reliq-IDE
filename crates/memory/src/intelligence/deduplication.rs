//! Fact deduplication.
//!
//! Maps a `CandidateFact` and the existing verified facts sharing its canonical
//! triple into a `FactMergeResult`, preserving source citation paths on merge.

use reliq_core::artifacts::ExecutionId;

use crate::traits::FactId;
use crate::traits::{
    CandidateFact, Deduplicator, FactMergeResult, FactStatus, MergeOutcome, VerifiedFact,
};

/// Default deduplicator using canonical-triple matching and confidence ranking.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultDeduplicator;

impl DefaultDeduplicator {
    fn same_triple(a: &CandidateFact, b: &CandidateFact) -> bool {
        a.canonical_subject == b.canonical_subject
            && a.predicate == b.predicate
            && a.canonical_object == b.canonical_object
    }
}

impl Deduplicator for DefaultDeduplicator {
    fn deduplicate(
        &self,
        candidate: &CandidateFact,
        existing: &[VerifiedFact],
        execution_id: ExecutionId,
    ) -> FactMergeResult {
        let prior = existing.iter().find(|f| {
            f.status == FactStatus::Verified && Self::same_triple(&f.candidate, candidate)
        });

        if let Some(prior) = prior {
            if prior.candidate.confidence_bps >= candidate.confidence_bps {
                // No confidence improvement: the candidate duplicates known knowledge.
                return FactMergeResult {
                    fact: prior.clone(),
                    outcome: MergeOutcome::Duplicate,
                    merged_from: Vec::new(),
                };
            }

            // The candidate is stronger: supersede the prior fact, carrying its
            // citation paths forward so provenance is never lost.
            let fact = VerifiedFact {
                fact_id: FactId::new(),
                candidate: candidate.clone(),
                status: FactStatus::Verified,
                citations: prior.citations.clone(),
                execution_id,
            };
            return FactMergeResult {
                fact,
                outcome: MergeOutcome::Superseded,
                merged_from: vec![prior.fact_id],
            };
        }

        FactMergeResult {
            fact: VerifiedFact {
                fact_id: FactId::new(),
                candidate: candidate.clone(),
                status: FactStatus::Verified,
                citations: Vec::new(),
                execution_id,
            },
            outcome: MergeOutcome::Inserted,
            merged_from: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(conf: u16) -> CandidateFact {
        CandidateFact {
            original_subject: "acct".into(),
            canonical_subject: "ACCOUNT".into(),
            original_object: "bal".into(),
            canonical_object: "BALANCE".into(),
            predicate: "HAS".into(),
            confidence_bps: conf,
            source_observations: Vec::new(),
        }
    }

    #[test]
    fn inserts_when_no_match() {
        let d = DefaultDeduplicator;
        let r = d.deduplicate(&candidate(9000), &[], ExecutionId::new());
        assert_eq!(r.outcome, MergeOutcome::Inserted);
        assert!(r.merged_from.is_empty());
    }

    #[test]
    fn duplicate_when_not_stronger() {
        let d = DefaultDeduplicator;
        let existing = d
            .deduplicate(&candidate(9000), &[], ExecutionId::new())
            .fact;
        let r = d.deduplicate(&candidate(8000), &[existing], ExecutionId::new());
        assert_eq!(r.outcome, MergeOutcome::Duplicate);
    }

    #[test]
    fn supersedes_when_stronger() {
        let d = DefaultDeduplicator;
        let existing = d
            .deduplicate(&candidate(8000), &[], ExecutionId::new())
            .fact;
        let prior_id = existing.fact_id;
        let r = d.deduplicate(&candidate(9500), &[existing], ExecutionId::new());
        assert_eq!(r.outcome, MergeOutcome::Superseded);
        assert_eq!(r.merged_from, vec![prior_id]);
    }
}
