---
document_id: "SDB-DOC-4D2E4A2B8FEA4485DB19"
title: "P061 · Rust SDK lifecycle and concurrency (RSDK-LIFE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/289-p061-rust-sdk-lifecycle"
contract_level: 3
design_path: "docs/implementation/289-p061-rust-sdk-lifecycle.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6"]
referenced_requirement_ids: ["F25","P061"]
prior_document_sha256: "6b486f354fcf3f2e79c155c07259b5db549faceaa38b385edcb21665d542b622"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d2fcab7a5e6f01f025865b070543e69dab10163ac18247d511e598d82500b45a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6"],"verification":["TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6"]}}
---

# P061 · Rust SDK lifecycle and concurrency (RSDK-LIFE1)

**Revision 054:** [Scoped design refinement](368-r054-first-server-handoff.md); applies only to the named candidate profiles.

**Revision 046 refinement:** [Exact scoped decision](310-client-stream-and-telemetry-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F25](features/F25.md) · [Existing owner contract](../../crates/samueldb-client/src/client.contract.md).

## Scope, authority and contract

Database/session handles may be shared only for concurrent transports. Transaction handles require mutable ownership to enqueue statements and commit consumes the transaction. Key pools by authenticated scope, security configuration and negotiated capability digest; don't reuse cross-principal state. Streams own credit and snapshot leases; explicit close waits for bounded cleanup, while Drop only schedules best-effort cancellation, never blocking I/O. Session close fences new admission before draining or canceling existing streams. Cancellation after commit submission may mean an unknown outcome; query the existing durable receipt scoped to the original identity and digest. Reconnect renegotiates under the same required capabilities; never weaken or replay a mutation automatically.

## Acceptance evidence

Fixture: session close races two streams and a submitted commit, drops both leases, rejects later admission and resolves the existing commit without duplication.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Scope, authority and contract | Review section |
| Ownership | L9: Scope, authority and contract | Review section |
| Does not own | L9: Scope, authority and contract | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: P061 · Rust SDK lifecycle and concurrency (RSDK-LIFE1) | Review section |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: Database/session handles may be shared only for concurrent transports. Transaction handles require mutable ownership to enqueue statements and commit consumes the transaction. Key pools by authenticated scope, security configuration and negotiated capability digest; don't reuse cross-principal state. Streams own credit and snapshot leases; explicit close waits for bounded cleanup, while Drop only schedules best-effort cancellation, never blocking I/O. Session close fences new admission before dr […]; existing IDs TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Fixture: session close races two streams and a submitted commit, drops both leases, rejects later admission and resolves the existing commit without duplication.; existing IDs TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
