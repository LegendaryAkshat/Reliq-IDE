use chrono::Utc;
use reliq_evidence_engine::*;
use reliq_knowledge::{Confidence, Provenance};
use reliq_knowledge_graph::schema::NodeId;
use std::sync::Arc;

struct MockRequirementProvider;

#[async_trait::async_trait]
impl EvidenceProvider for MockRequirementProvider {
    fn name(&self) -> &str {
        "RequirementProvider"
    }

    fn supports_query(&self, _query: &EvidenceQuery) -> bool {
        true
    }

    async fn fetch_evidence(
        &self,
        _query: &EvidenceQuery,
    ) -> anyhow::Result<Vec<CandidateEvidence>> {
        let prov = Provenance::new_system(
            "confluence_adapter",
            "confluence",
            "Requirement CONF-128",
            "abc-789",
            "crawler",
        );
        Ok(vec![CandidateEvidence {
            evidence_type: EvidenceType::Requirement,
            description:
                "Requirement CONF-128: ATM withdrawal daily limit is 18 years limit checks"
                    .to_string(),
            confidence: Confidence::new(0.98, "crawler", "Authoritative business policy doc"),
            provenance: prov,
            reference: EvidenceReference::External("http://wiki.bank.com/CONF-128".to_string()),
            authority_kind: AuthorityKind::Requirement,
        }])
    }
}

struct MockCodeProvider;

#[async_trait::async_trait]
impl EvidenceProvider for MockCodeProvider {
    fn name(&self) -> &str {
        "CodeProvider"
    }

    fn supports_query(&self, _query: &EvidenceQuery) -> bool {
        true
    }

    async fn fetch_evidence(
        &self,
        _query: &EvidenceQuery,
    ) -> anyhow::Result<Vec<CandidateEvidence>> {
        let prov = Provenance::new_system(
            "ast_parser",
            "cobol-engine",
            "COBOL Program ATMWITDL",
            "def-456",
            "parsing",
        );
        Ok(vec![
            CandidateEvidence {
                evidence_type: EvidenceType::Program,
                description: "COBOL Program ATMWITDL: Performs account validation and ATM balance checks. Limit check age is 21 years.".to_string(),
                confidence: Confidence::deterministic(),
                provenance: prov.clone(),
                reference: EvidenceReference::Node(NodeId::new("deposit_account")),
                authority_kind: AuthorityKind::Code,
            },
            CandidateEvidence {
                evidence_type: EvidenceType::Copybook,
                description: "Copybook ATMREC: Standard transactional record layout layout definition.".to_string(),
                confidence: Confidence::deterministic(),
                provenance: prov.clone(),
                reference: EvidenceReference::Node(NodeId::new("deposit_record")),
                authority_kind: AuthorityKind::Code,
            },
            CandidateEvidence {
                evidence_type: EvidenceType::Db2Table,
                description: "DB2 CUSTOMER: Database record tracking daily limits.".to_string(),
                confidence: Confidence::deterministic(),
                provenance: prov,
                reference: EvidenceReference::Node(NodeId::new("deposit_table")),
                authority_kind: AuthorityKind::Code,
            }
        ])
    }
}

struct MockSupportingProvider;

#[async_trait::async_trait]
impl EvidenceProvider for MockSupportingProvider {
    fn name(&self) -> &str {
        "SupportingProvider"
    }

    fn supports_query(&self, _query: &EvidenceQuery) -> bool {
        true
    }

    async fn fetch_evidence(
        &self,
        _query: &EvidenceQuery,
    ) -> anyhow::Result<Vec<CandidateEvidence>> {
        let prov_jira =
            Provenance::new_system("jira_adapter", "jira", "Jira ATM-441", "ghi-123", "crawler");
        let prov_sme = Provenance::new_system(
            "sme_portal",
            "sme_notes",
            "SME Annotation",
            "jkl-456",
            "manual",
        );
        let prov_git = Provenance::new_system(
            "git_crawler",
            "git_log",
            "Git Commit",
            "mno-789",
            "git_extraction",
        );

        Ok(vec![
            CandidateEvidence {
                evidence_type: EvidenceType::Ticket,
                description: "Jira ATM-441: Update daily limits".to_string(),
                confidence: Confidence::new(0.90, "user_declared", "Jira ticket status closed"),
                provenance: prov_jira,
                reference: EvidenceReference::External("http://jira.bank.com/ATM-441".to_string()),
                authority_kind: AuthorityKind::Requirement,
            },
            CandidateEvidence {
                evidence_type: EvidenceType::SmeAnnotation,
                description: "SME Annotation: Verified limit compliance".to_string(),
                confidence: Confidence::new(0.95, "sme_asserted", "Verified by Sarah (ATM Lead)"),
                provenance: prov_sme,
                reference: EvidenceReference::External("sme://notes/ATM".to_string()),
                authority_kind: AuthorityKind::Sme,
            },
            CandidateEvidence {
                evidence_type: EvidenceType::GitCommit,
                description: "Git Commit: Refactored limit calculations".to_string(),
                confidence: Confidence::new(0.85, "automated", "Committed by Sarah"),
                provenance: prov_git,
                reference: EvidenceReference::External("git://commit/abc1234".to_string()),
                authority_kind: AuthorityKind::Git,
            },
        ])
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("================================================================================");
    println!("RELIQ Evidence Engine Demo");
    println!("================================================================================");

    // 1. Setup registry & add providers
    let mut registry = EvidenceProviderRegistry::new();
    registry.register(Arc::new(MockRequirementProvider));
    registry.register(Arc::new(MockCodeProvider));
    registry.register(Arc::new(MockSupportingProvider));

    let collector = EvidenceCollector::new(registry);

    // 2. Define target query
    let query = EvidenceQuery {
        objective: "Explain ATM Withdrawal".to_string(),
        targets: vec![NodeId::new("deposit_account")],
        graph_scope: vec![],
        document_scope: vec![],
        authority_filter: None,
        traversal: None,
        snapshot: None,
    };

    println!("\nQuery\n  {}\n", query.objective);

    // 3. Run Pipeline: Collect -> Validate -> Rank -> Package Explanation -> Bundle
    let candidates = collector.collect(&query).await?;
    let (audited, conflicts, assumptions, unanswered) = EvidenceValidator::audit(candidates);

    let policy = RankingPolicy::default();
    let ranked = EvidenceRanker::rank(audited, &policy);

    let mut primary_items = Vec::new();
    let mut supporting_items = Vec::new();
    for item in &ranked {
        match item.link.evidence_type {
            EvidenceType::Requirement
            | EvidenceType::Program
            | EvidenceType::Copybook
            | EvidenceType::Db2Table => {
                primary_items.push(item.clone());
            }
            _ => {
                supporting_items.push(item.clone());
            }
        }
    }

    // 4. Generate the Evidence Bundle
    let bundle = EvidenceBundle {
        id: BundleId::new(),
        bundle_version: 1,
        schema_version: "1.0.0".to_string(),
        generated_at: Utc::now(),
        query: query.clone(),
        findings: vec![Finding {
            id: FindingId::new(),
            title: "ATM Daily Limit Check".to_string(),
            description:
                "The system enforces ATM daily withdrawal limits with an age limit discrepancy."
                    .to_string(),
        }],
        evidence: ranked,
        conflicts: conflicts.clone(),
        assumptions,
        unanswered_questions: unanswered,
        provenance: Provenance::new_system(
            "evidence_pipeline",
            "evidence-engine",
            "Evidence Bundle",
            "1.0",
            "generation",
        ),
        confidence: Confidence::new(
            0.97,
            "pipeline_calculation",
            "Weighted score calculation of resolved elements",
        ),
    };

    // 5. Output
    println!("Primary Evidence");
    for item in &primary_items {
        let name = match item.link.evidence_type {
            EvidenceType::Requirement => "Requirement CONF-128",
            EvidenceType::Program => "COBOL Program ATMWITDL",
            EvidenceType::Copybook => "Copybook ATMREC",
            EvidenceType::Db2Table => "DB2 CUSTOMER",
            _ => "Primary Entity",
        };
        println!("  ✓ {}", name);
    }

    println!("\nSupporting Evidence");
    for item in &supporting_items {
        let name = match item.link.evidence_type {
            EvidenceType::Ticket => "Jira ATM-441",
            EvidenceType::SmeAnnotation => "SME Annotation",
            EvidenceType::GitCommit => "Git Commit",
            _ => "Supporting Entity",
        };
        println!("  ✓ {}", name);
    }

    println!("\nConfidence\n  {:.2}", bundle.confidence.value);

    let status_str = if !conflicts.is_empty() {
        "Verified with Conflicts (Contradiction Found)"
    } else {
        "Verified"
    };
    println!("\nEvidence Status\n  {}", status_str);

    if !conflicts.is_empty() {
        println!("\nDetected Conflicts:");
        for conflict in &conflicts {
            println!("  ⚠️ [{}]: {}", conflict.title, conflict.description);
        }
    }

    println!("\n================================================================================");
    println!("Evidence Bundle Generated Successfully");
    println!("================================================================================");

    Ok(())
}
