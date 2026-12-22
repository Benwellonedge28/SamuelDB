---
document_id: "SDB-DOC-BEDE33A4F2960471FA92"
title: "P020 · Recovery service-level objectives (REC-SLO1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/270-p020-recovery-slo-measurement"
contract_level: 3
design_path: "docs/implementation/270-p020-recovery-slo-measurement.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-BEDE33A4F2960471FA92-EF2CBE70A6"]
referenced_requirement_ids: ["F26","F75","P020"]
prior_document_sha256: "5c6f3b275ff9bbde3ed7db69d70802751b3f8dd88d46b8ddb84056dea61d21e4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "da0daf7f1323073f4c7eb1008143f0de7ab74911d58fb43c67e339c303cd2550"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-BEDE33A4F2960471FA92-EF2CBE70A6"],"verification":["TEST-BEDE33A4F2960471FA92-EF2CBE70A6"]}}
---

# P020 · Recovery service-level objectives (REC-SLO1)

**Revision 078:** [Recovery drill observers](../../crates/samueldb-observability/src/tracing.contract.md) preserve comparable time bases; [metrics](../../crates/samueldb-observability/src/metrics.contract.md) retain missing and failed enrollments.

**Revision 055:** [Scoped design refinement](370-r055-backup-restore-depth.md); applies only to the named candidate profiles.

**Revision 045 · candidate design, not an implementation.** [F26](features/F26.md) · [F75](features/F75.md) · [Existing owner contract](../../crates/samueldb-observability/src/metrics.contract.md).

## Scope, authority and contract

Before each drill register deployment/durability profile, tested fault population, workload, schedule, RPO and RTO thresholds, and stability window. Capture an independent verified acknowledgement ledger, fault onset, restored frontier and post-recovery visibility checks. Record every missing acknowledged operation, including interior gaps; RPO elapsed loss is onset minus earliest lost acknowledgement, zero if none; report the exact missing count separately. RTO is onset to the first authorized read and write success at the advertised guarantees retained throughout the configured stability window, observed on one monotonic clock. Restart alone is not recovery. Missing evidence is Unmeasurable, a deadline breach is a breach, and neither is silently omitted from population totals.

## Acceptance evidence

Validate fault at 100 s, missing acknowledgement at 99 s, qualified service at 112 s: one lost operation, one second RPO, 12 seconds RTO.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: P020 · Recovery service-level objectives (REC-SLO1) | Review section |
| Ownership | L9: Scope, authority and contract | Review section |
| Does not own | L9: Scope, authority and contract | Review section |
| Requirements | L17: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L1: P020 · Recovery service-level objectives (REC-SLO1) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | L11: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-BEDE33A4F2960471FA92-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: Before each drill register deployment/durability profile, tested fault population, workload, schedule, RPO and RTO thresholds, and stability window. Capture an independent verified acknowledgement ledger, fault onset, restored frontier and post-recovery visibility checks. Record every missing acknowledged operation, including interior gaps; RPO elapsed loss is onset minus earliest lost acknowledgement, zero if none; report the exact missing count separately. RTO is onset to the first authorized  […]; existing IDs TEST-BEDE33A4F2960471FA92-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Validate fault at 100 s, missing acknowledgement at 99 s, qualified service at 112 s: one lost operation, one second RPO, 12 seconds RTO.; existing IDs TEST-BEDE33A4F2960471FA92-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
