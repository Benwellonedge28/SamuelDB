---
document_id: "SDB-DOC-DA9A4FEC3DE72643E4A4"
title: "P065 · Go exact typed API (GO-EXACT1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/293-p065-go-exact-api"
contract_level: 3
design_path: "docs/implementation/293-p065-go-exact-api.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-DA9A4FEC3DE72643E4A4-F2FAF05352"]
referenced_requirement_ids: ["F54","F61","P065"]
prior_document_sha256: "513c6775b2a18d4f1ae06b2fc383d337866394d9f9f2db19e2436d2aa2ae266d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "38cdf65a7f146276e5289dc3ae1fd0ef68e735ffa908596057959899b99b3e00"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-DA9A4FEC3DE72643E4A4-F2FAF05352"],"verification":["TEST-DA9A4FEC3DE72643E4A4-F2FAF05352"]}}
---

# P065 · Go exact typed API (GO-EXACT1)

**Revision 045 · candidate design, not an implementation.** [F54](features/F54.md) · [F61](features/F61.md) · [Existing owner contract](../../crates/samueldb-client/src/connection.contract.md).

## Scope, authority and contract

Capture big.Int inputs with deep copies before enqueueing. Represent decimals by exact coefficient and scale, and encode authorized reduced ratios through cloned big.Int values with positive denominators. Return copies of owned internals, including row data that might outlive iteration. Use typed missing/null distinctions and no float64 JSON shortcut. context.Context cancellation stops admission or pulls; a mutation already dispatched may be uncertain and returns its stable receipt reference. Enforce authenticated session compatibility on connection reuse, serialize transaction requests, and expose stream failures via terminal iteration error.

## Acceptance evidence

Fixture: bind 1000000000000000000001, mutate the caller's big.Int before encoding, and verify the server sees the original. Disconnect after submission and retrieve the existing outcome.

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
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: P065 · Go exact typed API (GO-EXACT1) | Review section |
| Behaviour | L7: literal candidate | Review context |
| Integration | L11: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: Acceptance evidence | Review section |
| Testing | L9: Acceptance evidence | Review section |
| Acceptance criteria | L9: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DA9A4FEC3DE72643E4A4-F2FAF05352 | 9 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–9, Scope, authority and contract; L8: Capture big.Int inputs with deep copies before enqueueing. Represent decimals by exact coefficient and scale, and encode authorized reduced ratios through cloned big.Int values with positive denominators. Return copies of owned internals, including row data that might outlive iteration. Use typed missing/null distinctions and no float64 JSON shortcut. context.Context cancellation stops admission or pulls; a mutation already dispatched may be uncertain and returns its stable receipt reference. En […]; existing IDs TEST-DA9A4FEC3DE72643E4A4-F2FAF05352 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L10–16, Acceptance evidence; L12: Fixture: bind 1000000000000000000001, mutate the caller's big.Int before encoding, and verify the server sees the original. Disconnect after submission and retrieve the existing outcome.; existing IDs TEST-DA9A4FEC3DE72643E4A4-F2FAF05352 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
