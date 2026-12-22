---
document_id: "SDB-DOC-CEF70661A8295C702E73"
title: "G1–G2 exactness contract from typed input to export"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/58-exact-values-and-exit-boundaries"
contract_level: 3
design_path: "docs/implementation/58-exact-values-and-exit-boundaries.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "610539e1cdaefe556eb7b1e6674e89028566e939af83de0286f778f8fcc39e05"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bd2d11ac8e7cb7e59a2974964ceebcbf33133ccceb2371f1423135b3cb2b0dec"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# G1–G2 exactness contract from typed input to export
**Revision 011 application of [CV1](../design/22-canonical-value-profile-draft.md), [numeric algorithms](05-numeric-algorithms.md), [schema rules](06-catalog-schema-and-constraints.md) and [AP1](25-independent-archive-reader.md).** G1/G2 should prove local exactness independent of a network binder, cryptographic proof or accelerator. AP1 protected/archive claims remain gated; a synthetic export is type-preserving only within declared scope. [RFC 8949](https://www.rfc-editor.org/info/rfc8949/) is precedent for specifying deterministic encoding decisions, not a CBOR promise.
 
| Boundary | Input / output invariant | Common failure and response |
|---|---|---|
| Rust constructor and textual adapter | exact typed integer/decimal/rational, bounded parser and declared context; preserve semantic type and optional presentation scale | Ambiguous text/time/unit or budget refusal returns typed error. No wrapping, default host double or lossy fallback. |
| Catalog bind | Type ID/version, comparator, scope/schema epoch; require named lossless casts for exact-domain compatibility | Reject incompatible comparator, unqualified implicit cast, or RHS schema drift. No hiding missing vs null. |
| Arithmetic/ordering | Exact normalized meaning using typed kernels; explicit rounded operation returns value and status only under named context | NonTerminating/InvalidValue or budget; 1/3 is exact rational when requested, not a default rounded decimal. |
| CV1 and storage | Deterministic logical bytes equal for equivalent values of the **same declared canonical type and value profile**. Presentation scale encoded only through declared schema/value envelope, never implicit from normalized bytes. Physical CRC, F1 digest, canonical hash and optional sort key are different roles. | Reject alternate encodings, corrupt frame, unknown required type. For optional unknown extension allow scoped opaque transport only; no interpretation. |
| Query and joins | Reference evaluation uses typed equality, explicit order where required, persisted exact value and stated flags. | Lossy conversion and approximate indexes never silently replace exact result; hash mismatch or incompatible scope refuses equivalence. |
| Export/restore | Typed logical artifacts preserve origin ID/metadata/declared history and exclusions; relative origin/provenance may be mapped when importing into new writable namespace. | A CSV/ordinary JSON display without verified typed companion is not strict lossless, and unrelated unmapped receipt scope stays incomparable. |
 
Exactness metadata is schema/operation-scoped; optional display formats independent of exact retrieval. Define smallest first slice: typed Rust API and standalone focused codec harness with exact Decimal and Rational (not Vimbai's accounting engine). Read model-specific amounts, currencies and posting decisions only from application contracts. Compare end-to-end fixtures: signed wide integer 9007199254740993, decimal 12.30 with declared scale 2, 1/3 auxiliary exact rational, null and absent in a supported envelope, -0 normalization, exact 1/8 vs nonterminating 1/3 decimal. Test very wide exponent compare independent of decimal materialization, and explicitly distinguish actual read viewport from max semantic number.
 
## Qualification evidence
Independent golden bytes and exact typed oracle; synthetic open/bind/store/query/reopen then export; power/availability tests remain a separate requirement. Run comparisons under claimed numeric context, comparator, scope and declared precision flags. A typed result after lossy default conversion fails even if display text looks plausible. Reject unsupported runtime modes rather than publishing mixed-profile exactness. This document supplies test cases; no database runtime result is asserted.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L16: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L1: G1–G2 exactness contract from typed input to export | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L16: literal candidate | Review context |
| Errors | L16: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L16: literal candidate | Review context |
| Observability | L15: Qualification evidence | Review section |
| Testing | L15: Qualification evidence | Review section |
| Acceptance criteria | L15: Qualification evidence | Review section |
| Traceability | L16: literal candidate | Review context |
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
