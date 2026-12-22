---
document_id: "SDB-DOC-0C3F122A5718110FE4AE"
title: "P097 · HDL waveform data and verified indexing (WAVE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/304-p097-hdl-immutable-waveform-index"
contract_level: 3
design_path: "docs/implementation/304-p097-hdl-immutable-waveform-index.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-0C3F122A5718110FE4AE-3E27B86423"]
referenced_requirement_ids: ["F43","F57","P097"]
prior_document_sha256: "c1ba00bd0d50d87c8de7c0e279b9d53ac3e852979ce073259e4b2c1539c3d7a0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d25b3f5a8baefada61ba71f125601ef20efa5e862e689a0ead76a5a278d2f51f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-0C3F122A5718110FE4AE-3E27B86423"],"verification":["TEST-0C3F122A5718110FE4AE-3E27B86423"]}}
---

# P097 · HDL waveform data and verified indexing (WAVE1)

**Revision 046 refinement:** [Exact scoped decision](311-distributed-and-science-evidence-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F43](features/F43.md) · [F57](features/F57.md) · [Existing owner contract](../../crates/samueldb-model/src/interoperability.contract.md).

## Scope, authority and contract

Each scoped immutable trace revision has declared signal IDs/widths, positive rational tick period, ordered chunk digests and optional original artifact. Changes have strictly increasing unique (tick,change_order) and exact-width words of 0,1,X,Z. Prior to the first change a signal is UNSET, distinct from X. Build a disposable ordered map (signal,tick,change_order)→(chunk digest,record offset); verify its complete manifest coverage before activation. On lookup validate chunk and addressed record; if evidence fails, use a verified authorized scan or return refusal. Cancellation discards candidate index; no new trace authority results.

## Acceptance evidence

Fixture: XZ then 10 at tick 5 means read-at-5 sees 10, tick 4 remains UNSET, and replacing a chunk must invalidate its index witness.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Scope, authority and contract | Review section |
| Ownership | L7: Scope, authority and contract | Review section |
| Does not own | L7: Scope, authority and contract | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L15: literal candidate | Review context |
| Observability | L11: Acceptance evidence | Review section |
| Testing | L11: Acceptance evidence | Review section |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | L1: P097 · HDL waveform data and verified indexing (WAVE1) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-0C3F122A5718110FE4AE-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–11, Scope, authority and contract; L10: Each scoped immutable trace revision has declared signal IDs/widths, positive rational tick period, ordered chunk digests and optional original artifact. Changes have strictly increasing unique (tick,change_order) and exact-width words of 0,1,X,Z. Prior to the first change a signal is UNSET, distinct from X. Build a disposable ordered map (signal,tick,change_order)→(chunk digest,record offset); verify its complete manifest coverage before activation. On lookup validate chunk and addressed record […]; existing IDs TEST-0C3F122A5718110FE4AE-3E27B86423 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–18, Acceptance evidence; L14: Fixture: XZ then 10 at tick 5 means read-at-5 sees 10, tick 4 remains UNSET, and replacing a chunk must invalidate its index witness.; existing IDs TEST-0C3F122A5718110FE4AE-3E27B86423 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
