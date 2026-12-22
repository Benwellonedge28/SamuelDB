---
document_id: "SDB-DOC-422BD7D6AF05351A9F95"
title: "M12: Evidence-based storage strategy recommendations"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M12-storage-strategy-recommendation"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M12-storage-strategy-recommendation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-422BD7D6AF05351A9F95-1E71C31223"]
referenced_requirement_ids: ["F74"]
prior_document_sha256: "8915597d8140e3c9b6b605ac253fca6ffdab21ca47c2d55d2a3dd363f25925e0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6c1c5a0d2ad24f5019e29753ee9f00e7517696da3291669d6088918f7b1626a7"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["TEST-422BD7D6AF05351A9F95-1E71C31223"],"verification":["TEST-422BD7D6AF05351A9F95-1E71C31223"]}}
---

# M12: Evidence-based storage strategy recommendations

**Candidate subdesign, not implemented.** Refines the storage-layout controller under [F74](../features/F74.md) and [provider qualification](../14-storage-provider-qualification.md). Adaptive code proposes; the approved storage/transaction owners alone activate physical layouts. No auto-switch by default, no implicit external data export and no unsafe/FFI or unqualified accelerator/storage prerequisite.

## Inputs and output
RecommendationInput binds tenant, catalog/policy epochs, verified logical workload class, physical provider and observed window to typed evidence: read/write mix, locality/scan shape, query/operator patterns and index use, record widths/structure, data-volume trajectory, qualified compression observations, available memory, I/O bandwidth/latency, contention and latency SLO. Missing dimensions are explicit and thresholds are configurable per approved profile. Output is ranked candidate recommendation plus reasons, rejected alternatives, evidence age, bounds/uncertainty, expected resource cost and a reversible test/migration plan, never an applied state change.

## Ordered behavior and invariants
1. Aggregate only authorized observations and approved cohort sizes; prefer counts/histograms over raw keys or protected values. Split observed read/write hits, random/ordered locality and sequential I/O; separately record active index traffic from primary data access. Report contention source and confidence without mixing different profile or schema epochs.
2. Exclude providers first by required durability, transaction visibility, exact comparator/codec, security/residency, Safe Rust supply chain, compatibility and required operators. Compare remaining layouts using named workload metrics: row shape and point/range access versus projection/scan; expected compression and CPU overhead; memory and staging overlap; write amplification and I/O latency; pin retention and concurrency. Hard constraints are not traded for lower latency. Cost weights and observation/cooldown windows are versioned profile policy, not fixed semantic ceilings.
3. Incomparable windows, absent evidence or no eligible layout returns InsufficientEvidence or KeepCurrent with rationale. Forecasts are proposals with uncertainty; do not provision hardware, rotate data, grant credentials or reencode values without separate authorizations.
4. On approved trial, stage separate protected candidate, compare exact reference queries, errors and authorized ordering, verify retained versions and receipts, run fault qualification and scoped canary. Revalidate epoch/authority before publish. If fault, drift, semantic discrepancy or unavailable rollback capability occurs, retain current qualified layout and bounded diagnostic. Any subsequent migration uses the normal durable owner contracts.

## Acceptance
- A measured projection-heavy workload may rank a qualified columnar derivative, without making it authoritative or moving a row’s committed meaning.
- Pressure from random writes cannot select a volatile provider for durable requests. Lower latency cannot excuse changed decimal accuracy, weaker isolation or new residency.
- Incomparable telemetry windows, no safe candidate and a missing latency baseline each produce an explicit no-change result.
- Stage trial with same values but different boundary/collation or output integrity; canary fails, prior manifest and decision receipts remain valid.
- Approval expires or catalog epoch changes between trial and publish; the recommendation remains explainable but no switching occurs.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L6: literal candidate | Review context |
| Ownership | L12: literal candidate | Review context |
| Does not own | L6: literal candidate | Review context |
| Requirements | L8: Ordered behavior and invariants | Review section |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L10: literal candidate | Review context |
| Invariants | L8: Ordered behavior and invariants | Review section |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L3: literal candidate | Review context |
| Data model | L6: literal candidate | Review context |
| Interfaces | L6: literal candidate | Review context |
| Behaviour | L8: Ordered behavior and invariants | Review section |
| Algorithms | L10: literal candidate | Review context |
| State management | L6: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Performance | L6: literal candidate | Review context |
| Determinism | L12: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L12: literal candidate | Review context |
| Recovery | L12: literal candidate | Review context |
| Persistence | L1: M12: Evidence-based storage strategy recommendations | Review section |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L6: literal candidate | Review context |
| Extensibility | L3: literal candidate | Review context |
| Configuration | L6: literal candidate | Review context |
| Observability | L1: M12: Evidence-based storage strategy recommendations | Review section |
| Interoperability | L3: literal candidate | Review context |
| Compliance | L6: literal candidate | Review context |
| Testing | L1: M12: Evidence-based storage strategy recommendations | Review section |
| Implementation plan | L3: literal candidate | Review context |
| Acceptance criteria | L1: M12: Evidence-based storage strategy recommendations | Review section |
| Traceability | L6: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L3: literal candidate | Review context |
| Open issues | L3: literal candidate | Review context |
| References | L3: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-422BD7D6AF05351A9F95-1E71C31223 | 14 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L9–14, Ordered behavior and invariants; L10: 1. Aggregate only authorized observations and approved cohort sizes; prefer counts/histograms over raw keys or protected values. Split observed read/write hits, random/ordered locality and sequential I/O; separately record active index traffic from primary data access. Report contention source and confidence without mixing different profile or schema epochs.; existing IDs TEST-422BD7D6AF05351A9F95-1E71C31223 | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L15–22, Acceptance; L16: - A measured projection-heavy workload may rank a qualified columnar derivative, without making it authoritative or moving a row’s committed meaning.; existing IDs TEST-422BD7D6AF05351A9F95-1E71C31223 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers TEST-422BD7D6AF05351A9F95-1E71C31223 and existing verification identifiers TEST-422BD7D6AF05351A9F95-1E71C31223 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
