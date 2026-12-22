---
document_id: "SDB-DOC-13B07A70C14C0EE2A2B0"
title: "P019 · Exact wall-clock restore targeting (RESTORE-CLOCK1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/269-p019-wall-clock-restore-targeting"
contract_level: 3
design_path: "docs/implementation/269-p019-wall-clock-restore-targeting.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-13B07A70C14C0EE2A2B0-R166-01"]
test_ids: ["TEST-13B07A70C14C0EE2A2B0-F2FAF05352","TEST-13B07A70C14C0EE2A2B0-R166-01"]
referenced_requirement_ids: ["F19","F75","P019"]
prior_document_sha256: "9142990f0ce35d99001989d7be4c8d290f572f13722e27e7ca692a5cff321f01"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ab6dd00d0f2d7c138eb9335aa0e8bcb83c9a33ef654975f7e33a2aedb9bba0e7"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-13B07A70C14C0EE2A2B0-F2FAF05352"],"verification":["TEST-13B07A70C14C0EE2A2B0-F2FAF05352"]}}
paired_requirement_tests: [{"requirement":"REQ-13B07A70C14C0EE2A2B0-R166-01","test":"TEST-13B07A70C14C0EE2A2B0-R166-01","status":"NotRun"}]
---

# P019 · Exact wall-clock restore targeting (RESTORE-CLOCK1)

**Revision 045 · candidate design, not an implementation.** [F19](features/F19.md) · [F75](features/F75.md) · [Existing owner contract](../../crates/samueldb-backup/src/point_in_time.contract.md).

## Scope, authority and contract

ResolveRestoreTime(scope, clock_domain, target) treats target as inclusive but never as a transaction coordinate. Admit an authenticated, ordered commit prefix with complete terminal outcomes, bounded wall-clock intervals, epoch continuity and a certified wall-clock lower bound strictly beyond the target for all commits after the evidence prefix. Choose the longest contiguous prefix whose commits have upper bounds ≤ target. Refuse an overlapping interval, a missing terminal outcome or a definitely-before commit beyond any definitely-after commit: no consistent cut can be inferred. Validate cut coverage across participants and sign or authenticate a receipt binding frontier, evidence and scope. Restore into the existing fenced isolated destination only; cancellation never changes the live database.

## Acceptance evidence

With 41=[100,101] and 42=[104,106], 103 maps to 41, 105 is unresolved and 106 maps to 42 only when later-commit exclusion and participant coverage are proved.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope, authority and contract | Review section |
| Ownership | L5: Scope, authority and contract | Review section |
| Does not own | L5: Scope, authority and contract | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: P019 · Exact wall-clock restore targeting (RESTORE-CLOCK1) | Review section |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L9: Acceptance evidence | Review section |
| Testing | L9: Acceptance evidence | Review section |
| Acceptance criteria | L9: Acceptance evidence | Review section |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-13B07A70C14C0EE2A2B0-F2FAF05352 | 9 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–9, Scope, authority and contract; L8: ResolveRestoreTime(scope, clock_domain, target) treats target as inclusive but never as a transaction coordinate. Admit an authenticated, ordered commit prefix with complete terminal outcomes, bounded wall-clock intervals, epoch continuity and a certified wall-clock lower bound strictly beyond the target for all commits after the evidence prefix. Choose the longest contiguous prefix whose commits have upper bounds ≤ target. Refuse an overlapping interval, a missing terminal outcome or a definite […]; existing IDs TEST-13B07A70C14C0EE2A2B0-F2FAF05352 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L10–16, Acceptance evidence; L12: With 41=[100,101] and 42=[104,106], 103 maps to 41, 105 is unresolved and 106 maps to 42 only when later-commit exclusion and participant coverage are proved.; existing IDs TEST-13B07A70C14C0EE2A2B0-F2FAF05352 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. RESTORE-CLOCK1 MUST remain a separate optional selector; no verified clock interval may be translated into an H1-ID1 cutoff by nearest-match or current-head fallback. Existing byte assignments and activation are unchanged.

Controlling design references: [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md).

**REQ-13B07A70C14C0EE2A2B0-R166-01.** RESTORE-CLOCK1 MUST remain a separate optional selector; no verified clock interval may be translated into an H1-ID1 cutoff by nearest-match or current-head fallback.

**TEST-13B07A70C14C0EE2A2B0-R166-01 (NotRun; verifies REQ-13B07A70C14C0EE2A2B0-R166-01).** Present unambiguous clock evidence at 106 to a caller with only H1-ID1 identity/extent verification; reject clock selector and leave exact cursor eligibility unchanged.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
