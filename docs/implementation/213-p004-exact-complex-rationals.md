---
document_id: "SDB-DOC-C1D89848E3A9643904F2"
title: "P004: exact complex rational arithmetic"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/213-p004-exact-complex-rationals"
contract_level: 3
design_path: "docs/implementation/213-p004-exact-complex-rationals.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C1D89848E3A9643904F2-R194-01"]
test_ids: ["TEST-C1D89848E3A9643904F2-R194-01"]
referenced_requirement_ids: ["F44","P004"]
prior_document_sha256: "5093b0f6186259150bfaa007ae3e61bb4bc548b5b4144a188d58a78d03f297c2"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d8e7f9fb7be865f213b6b7f77adc434711ccd64aeb83be5272380fa249d50ad7"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-C1D89848E3A9643904F2-R194-01","test":"TEST-C1D89848E3A9643904F2-R194-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# P004: exact complex rational arithmetic

**F44 candidate.** ComplexRationalV1 is a separate type with exactly two canonical reduced rational frames in real/imaginary order, positive denominators, and no trailing bytes. It is neither a scalar rational nor a rounded complex format. Embedding sets imaginary part to canonical zero; explicit narrowing checks it is zero. Equality is componentwise. No implicit mathematical order, range comparison, magnitude sort or scalar conversion. A separately qualified structural comparator cannot be presented as numerical order.

Addition and subtraction are componentwise. Multiply (a,b)×(c,d)=(ac−bd,ad+bc); conjugate (a,−b). Division uses s=c²+d², rejects zero, and returns ((ac+bd)/s,(bc−ad)/s). Norm-squared is exact rational; roots, transcendental functions, rounded magnitude and approximate codecs are initially unavailable. Charge intermediate limb work, GCD, live buffer and byte budget under qualified arithmetic; reject before partial value publication. Re-encoding/migration pins descriptor versions and exact rational semantics, with no inferred projection onto reals.

Fixtures: (1+i)(1−i)=2+0i, (1+i)/(1−i)=0+i and norm-squared of 1+i is 2. Reject zero denominator, nonreal narrowing, implicit sorting and noncanonical rational frame. Round-trip exact values and verify erased approximations never replace original storage.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L5: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Private CRAT-LOCAL1 uses the exact component algebra defined here and the exact native selection and resource rules in the Numeric owner and complex leaf. It makes a deliberately narrower typed-in-Numeric carrier, not a new public type ID. Explicit embed, checked nonreal refusal, componentwise equality, exact operation formulas and independently charged pair output are fully specified for that local scope. Existing public ComplexRationalV1 frame proposal, descriptor negotiation, canonical serialization and migration remain separate. No changes to current public contracts or codec IDs.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [numeric.md](crates/numeric.md) · [complex.contract.md](../../crates/samueldb-numeric/src/complex.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-numeric/Cargo.toml.contract.md).

**REQ-C1D89848E3A9643904F2-R194-01.** Private local arithmetic conformance MUST not be represented as public P004 type, wire or migration readiness.

**TEST-C1D89848E3A9643904F2-R194-01 (NotRun; verifies REQ-C1D89848E3A9643904F2-R194-01).** Perform local CR01–05 scope only; demand independent type/codec/version evidence for any attempt to use pair result as stored typed data and ensure no such encoding appears in local test output.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
