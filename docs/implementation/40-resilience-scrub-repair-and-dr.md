---
document_id: "SDB-DOC-04427317143DC743A81B"
title: "Integrity scrub, safe replica repair and regional recovery"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/40-resilience-scrub-repair-and-dr"
contract_level: 3
design_path: "docs/implementation/40-resilience-scrub-repair-and-dr.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F75"]
prior_document_sha256: "20789b7cd41e71fde6f2c6286698934b1250792ac3defe846b36cca00bb01cd3"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1fe5ed89e8dbd89a65a368e15f9be664b13c61f9bc4b45e6d4ff121344c108fe"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Integrity scrub, safe replica repair and regional recovery

**Revision 057:** [Scoped design refinement](384-r057-cross-region-recovery-contract.md); applies only to the named candidate profiles.

**Revision 056:** [Scoped design refinement](376-r056-follower-depth-contract.md); applies only to the named candidate profiles.

**Revision 051:** [Scoped design refinement](346-r051-wal-checkpoint-contract.md); applies only to the named first profiles.

**Revision 049:** [Scoped design refinement](334-r049-replication-recovery-evidence.md); this takes precedence for its named first profiles only.
**F75; G4 integrity on a qualified group, G6 policy automation.** Existing WAL, backup and replication remain authoritative. This fills continuous assurance, corruption detection, safe self-healing and distributed recovery operations.
 
Integrity jobs have scope, confirmed immutable manifest/frontier, object range, structural/authentication checks, policy and previous verified coordinate. Schedule a bounded read-only scrub of lengths, checksums, authentication, canonical types, required dependencies and scoped audit anchors. Classify suspect/confirmed damage, record safe evidence, quarantine untrusted copies. Compare replica state only at comparable group/config/epoch/frontier and codec semantics. Physical ciphertext/different layouts can encode same logical state; compare verified scoped roots after authoritative reconstruction, not arbitrary file checksums. Repair from independently verified authorized matching logical history, under a repair fence, without inventing a commit from a majority of disagreeing bytes. Unknown acknowledged prefix, unverified keys or contradictions stop self-heal and unsafe writes rather than reverting to a silently older snapshot.
 
Continuous backup captures a base and ordered required logs, recorded recovery bounds, durability class, key availability, and protected physical/logical scope. Distributed snapshot requires an agreed coherent committed cut. Without qualified global frontier, label CollectionOfShardSnapshots explicitly, not global atomicity. Audit trail differentiates ordinary append-only facts from attestations anchored externally; describe retention and trust. Restore isolated target and new writer epoch, verify state plus receipts and declared scopes before promotion. Merkle/provenance support remains independent of any blockchain.
 
Automatic failover = leader elected within a healthy quorum, current authority validated and fenced, apply required frontier before serving. Regional loss/promotion under async backup or quorum loss requires separate approval, candidate and prior authority fencing, validated keys/manifest and loss disclosure; no false zero-loss guarantee. Simulate regional/key outages and cross-region residency before making availability claims. Measure **RPO** as actual lost acknowledged committed frontier/time for named failure and **RTO** as time until verified readiness including key/restore checks. Unknown loss/lag remains explicitly unknown.
 
**C-75:** one confirmed divergent replica with healthy comparable trusted source can repair; forged or incomparable source and required-prefix gap refuse. Prove bounded scrub, corrupted/authenticated files, no stale leader success, cross-group backup classifications and isolated restore after injected region/key outage. Report measured RPO/RTO only when running real drills.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Ownership | L16: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L12: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L12: literal candidate | Review context |
| Data model | L12: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L16: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | L12: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L12: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L1: Integrity scrub, safe replica repair and regional recovery | Review section |
| Serialization | L12: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L12: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L2–21, Integrity scrub, safe replica repair and regional recovery; L11: **F75; G4 integrity on a qualified group, G6 policy automation.** Existing WAL, backup and replication remain authoritative. This fills continuous assurance, corruption detection, safe self-healing and distributed recovery operations. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
