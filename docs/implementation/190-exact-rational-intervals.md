---
document_id: "SDB-DOC-7D73E1A3A007C28EB1CC"
title: "N-INTERVAL1: exact finite rational intervals"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/190-exact-rational-intervals"
contract_level: 3
design_path: "docs/implementation/190-exact-rational-intervals.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7D73E1A3A007C28EB1CC-R194-01"]
test_ids: ["TEST-7D73E1A3A007C28EB1CC-R194-01"]
referenced_requirement_ids: ["F44"]
prior_document_sha256: "e6efcc5c4fa9231007e575270cadf78a880ea64fa49c8132264458a95c092c3e"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "57aa51302da8eff62857874d75f98490d4ab81c56f2e4be9146b4c4b06b0cbd9"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7D73E1A3A007C28EB1CC-R194-01","test":"TEST-7D73E1A3A007C28EB1CC-R194-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# N-INTERVAL1: exact finite rational intervals

**Proposed F44 profile.** Numeric owns endpoint operations, types owns the descriptor, and encoding owns canonical bytes. Values are Empty or a pair of reduced rational endpoints with positive denominators and independent inclusion bits. Reversed bounds are invalid; equal endpoints are a singleton only if both included, otherwise logical construction normalizes to Empty. No infinities, NaNs, disjoint sets, approximate interval, or implicit scalar conversion.

Containment and intersection compare endpoints exactly; inclusion at a shared intersection boundary requires both sets to contain it. Union returns one interval only when the sets overlap or touch without leaving a hole; otherwise DisjointResult. An explicitly called Hull may widen. No default numerical order on intervals. Addition uses lower+lower and upper+upper; subtraction uses lower−upper and upper−lower. An extreme is included only when attained. For product, calculate four exact endpoint products. Include a tied extremum when any included endpoint pair attains it; separately include an extremum equal to zero when either nonempty operand contains zero. Empty propagates through defined binary arithmetic; for division, validate the nonempty divisor's domain before treating an empty numerator as Empty. Divisor containing zero refuses; divisor with an excluded zero endpoint and nonempty numerator refuses in the initial profile even if its numerator might admit a specialized simplification. Otherwise reciprocal reverses endpoints and inclusion flags before product. No silent splitting or rounding.

Register a versioned type before using canonical encoding; proposed logical frame is Empty discriminator with no fields, or nonempty discriminator, two inclusion bits and exactly two canonical rational frames. Reject reserved bits, trailing data, noncanonical rationals and alternate Empty. Exact operator work accounts for products, limb comparisons, GCD and output size before publication; budget exhaustion cannot round a bound. Migrate by typed re-encoding only after independent decisions and byte-equivalence checks, not generic scalar conversion.

Acceptance: [0,1) ∩ [1,2] is Empty; (0,1) × [0,0] is [0,0]; [1,2] ÷ (0,1] is out of finite scope; [1,2] ÷ [−1,1] refuses for zero. Strict decoder rejects alternate Empty. Keep fuzzed cardinality, cancellation and cross-target canonical checks separate from these reference outcomes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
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

The selected IRAT-LOCAL1 cell is strictly local finite Rational arithmetic; signatures and algorithms are in the interval leaf. It preserves existing finite profile requirements, including disjoint union disposition, explicit Hull, exact topology, multiplication included-zero witness and invalid nonempty divisor before Empty propagation. The local DisjointResult is an internal typed union disposition, not new shared error wire code. Empty divisor follows existing Empty propagation; excluded-zero finite divisor with nonempty numerator returns scoped Unsupported and remains distinct from contained-zero domain refusal. Wider N-INTERVAL1 type registration and encoding, P001 unbounded selection, split interval and outward rounding all remain unqualified and are not part of this scoped D4 candidate.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [numeric.md](crates/numeric.md) · [interval.contract.md](../../crates/samueldb-numeric/src/interval.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-numeric/Cargo.toml.contract.md).

**REQ-7D73E1A3A007C28EB1CC-R194-01.** Local finite interval conformance MUST not imply registered N-INTERVAL1 wire support or unbounded/split arithmetic qualification.

**TEST-7D73E1A3A007C28EB1CC-R194-01 (NotRun; verifies REQ-7D73E1A3A007C28EB1CC-R194-01).** Observe IR01–06 solely through private exact types; attempt public import/encoding of interval result without registered descriptor refuses. No public version or wire ID assigned.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
