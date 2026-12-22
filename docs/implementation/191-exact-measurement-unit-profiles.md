---
document_id: "SDB-DOC-83788827A23E2823C550"
title: "N-UNIT1: exact measurements and affine points"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/191-exact-measurement-unit-profiles"
contract_level: 3
design_path: "docs/implementation/191-exact-measurement-unit-profiles.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F45"]
prior_document_sha256: "7f921ce5addb697a09be672489ddfd87100f5eb1c135a19875a37fd02b5d0d6f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7defa40552ac0c3378a41f91deb10dc11d3d8cd42289bff3654b51b6328e1341"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# N-UNIT1: exact measurements and affine points

**Revision 072:** [Exact uncertainty envelopes](../../crates/samueldb-numeric/src/measurement_context.contract.md) separately type absolute bounds, displacement radii and Unknown. The [interval rules](../../crates/samueldb-numeric/src/interval.contract.md) preserve closedness and do not infer distributions.

**Proposed F45 profile.** Define independently negotiated LinearQuantity and AffinePoint over canonical exact rational. Catalog owns immutable descriptor IDs/versions, with an ordered dimension vector over a pinned dimension basis, transform class, reference descriptor and exact rational coefficients. A display symbol is never identity. Scale must be strictly positive in this profile. [BIPM SI Brochure](https://www.bipm.org/en/web/guest/publications/si-brochure) informs SI reference fixtures, not SamuelDB conformance.

Linear quantity and displacement use base=scale×value. Affine point uses base=scale×value+offset. Convert through common exact reference semantics; point inverse subtracts target offset, then divides by target scale. Reject mismatched dimensions/reference or unregistered revision, even if symbols match. Adding two points is invalid; point minus point yields compatible displacement, point plus compatible displacement yields point. Linear multiplication/division derives checked dimension exponent sums/differences and an expressly admitted result unit; no affine multiplication. Exponent/resource exhaustion, invalid divisor, unsupported shape and unknown descriptor are separate errors. No guessed logarithmic, calendar-, market- or environment-dependent conversions.

Canonical typed value carries immutable unit reference/version, class and exact rational. Bind authoritative descriptor digest in schema or scoped export manifest. No informal unit strings, implicit approximate display round trip or reinterpretation across revisions. Budget limb arithmetic, exponent work and bytes independently. Migration stages exact converted values, compares reference quantity under old/new descriptors, preserves provenance and publishes via existing catalog/data transaction. Abort on any unconvertible value rather than partially switching; old snapshots retain their original bindings.

Acceptance: 100 cm equals 1 m; metres-to-seconds rejects. A 0 °C point equals 273.15 K, but a 10 °C displacement equals 10 K; it does not receive the offset. Point+point rejects. Preserve 1/3 exactly on wire or refuse before write. Descriptor upgrade with a wrong reference dimension does not invalidate old readers or publish a partially converted slot.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
