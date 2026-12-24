---
document_id: "SDB-DOC-CCA99A2CDD4E135078C4"
title: "Contract: crates/languages/samueldb-language-api/src/surface/vector_search.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/vector_search.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/vector_search.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/vector_search.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CCA99A2CDD4E135078C4-R153-01","REQ-CCA99A2CDD4E135078C4-R153-02","REQ-CCA99A2CDD4E135078C4-R193-01","REQ-CCA99A2CDD4E135078C4-R195-01","REQ-CCA99A2CDD4E135078C4-R196-01","REQ-CCA99A2CDD4E135078C4-R236-01"]
test_ids: ["TEST-CCA99A2CDD4E135078C4-8280448FF8","TEST-CCA99A2CDD4E135078C4-3A3E996287","TEST-CCA99A2CDD4E135078C4-R153-01","TEST-CCA99A2CDD4E135078C4-R153-02","TEST-CCA99A2CDD4E135078C4-R193-01","TEST-CCA99A2CDD4E135078C4-R195-01","TEST-CCA99A2CDD4E135078C4-R196-01","TEST-CCA99A2CDD4E135078C4-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "87052c02472e3e05a2df98716e24aa19cd1be56a344dc2fd94c83a72bfc418a5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f8c2abc8ae199d867c40c291456ff84162ea7aa42b444e0a1640e7ecd5f0b8e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-CCA99A2CDD4E135078C4-3A3E996287"],"verification":["TEST-CCA99A2CDD4E135078C4-3A3E996287"]}}
paired_requirement_tests: [{"requirement":"REQ-CCA99A2CDD4E135078C4-R153-01","test":"TEST-CCA99A2CDD4E135078C4-R153-01","status":"NotRun"},{"requirement":"REQ-CCA99A2CDD4E135078C4-R153-02","test":"TEST-CCA99A2CDD4E135078C4-R153-02","status":"NotRun"},{"requirement":"REQ-CCA99A2CDD4E135078C4-R193-01","test":"TEST-CCA99A2CDD4E135078C4-R193-01","status":"NotRun"},{"requirement":"REQ-CCA99A2CDD4E135078C4-R195-01","test":"TEST-CCA99A2CDD4E135078C4-R195-01","status":"NotRun"},{"requirement":"REQ-CCA99A2CDD4E135078C4-R196-01","test":"TEST-CCA99A2CDD4E135078C4-R196-01","status":"NotRun"},{"requirement":"REQ-CCA99A2CDD4E135078C4-R236-01","test":"TEST-CCA99A2CDD4E135078C4-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"V1 comparator, full eligible scan and result fence"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-V1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/vector_search.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [SDL-V1](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry explicit exact metric, typed target parameter, filter, requested k and projection without binding provider or profile authority.

## Required acceptance
Reject malformed shape or guessed approximation when normalizing only syntax.

## Exact cosine ranking without numeric scores (R076)

Negotiate COS-RANK1 as ranking-only distinct metric semantics, not a request to insert a rounded cosine field or reinterpret existing SDL-V1. Reject WITH DISTANCE/score requests for this profile and do not replace metric, row space or implicit tie ordering.

## Typed frontend request boundaries (R081)

Make metric identity, rank-only versus scored output and requested k explicit in the surface handed to the governed binder. Do not trim zero k into a bypass of parameter, source or policy binding. A score projection with COS-RANK1 is unsupported even on a collection that would return zero rows.

## Implementation handoff R087

[Build order and qualification evidence](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RegisteredVectorSyntax and explicit metric/result role; output unbound typed-reference TopK request, not scorer admission. Preserve space/parameter roles and exactness qualifier until authorized binder; reject unregistered approximation or metric as syntax/effective-profile mismatch. Fixture: a named typed target and TOP 0 still require later rights; a syntactic zero cap never clears a missing model-space parameter.

## Paired interface R092 · Q06

[Integration rule Q06](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q06) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md).

Q06 consumer of SDL parser/vector_search. Enforce inert requested quality and exact distance role before lowering to shared binder; parameter shape/space and result authorization remain qualified checks. Fixture: TOP 0 retains required target and field role; requesting a numeric score outside selected metric profile refuses instead of silently omitting it.

## Implementation acceptance R097-LANGUAGE-14

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Send TOP 0 with an authorized typed SDL-V1 vector space and WITH DISTANCE; assert the inert role still requests the distance result slot and full bind occurs before the typed empty result. Offer that numeric-slot request under separately selected COS-RANK1: assert unsupported score role, no scoring and no rewritten rank-only success.

## End-to-end schedule R099-Q04-1

[Implementation schedule Q04](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q04) · [Step 2](../../../../../crates/samueldb-index-vector/src/lib.contract.md#end-to-end-schedule-r099-q04-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/exact_nearest.contract.md#end-to-end-schedule-r099-q04-3). Documentary acceptance only; not executed.

Q04/1 inert vector roles. Optional SDL-V1 exact search bound request uses query (0,0), exact squared-L2 and TOP 1, projection stable ID. Supply reference parameter and space declaration to authorized binder without inference. Control unregistered approximate tag on same shape refuses under exact selected profile instead of truncating syntax.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixed exact-role oracle for Q04: (0,0) in the declared space, squared L2, TOP 1 and stable-ID projection with no generated embedding. The vector surface owner must retain the admitted metric/space references and unregistered-approximation refusal trace. Block sign-off if a scorer, inference provider or alternate metric is invoked, or exact behavior is inferred from the count alone.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require a completed registered vector request from the selected frontend before forwarding exact metric, target reference, TOP and distance/ranking role to the shared binder. The binder owns descriptor-space, dimension and disclosure checks, including TOP 0. Unregistered approximation or ineligible score role stops handoff; no estimator, scorer or model call is a substitute for binding proof.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

An exact registered metric, space-qualified typed parameter and valid rights may give a typed empty result for TOP 0 after full binding. Missing space proof or requesting a numeric score under rank-only COS-RANK1 refuses even at TOP 0, with no candidate/score disclosure or scorer invocation. Release binding resources and retry only a newly authorized supported role/parameter, not by silently removing the projection.

## Master clause reconciliation R117 M15-023

[Pinned master clause M15-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L848-L848) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-023). Reviewed-partial; design only, runtime NotRun.

Keep qualified SDL-V1 squared-distance semantics separate from the later ranking-only COS-RANK1 candidate. In an admitted ranking-only profile, a distance/scoring projection must refuse even with TOP 0; never expose rounded cosine or silently change metric/space. The binder independently qualifies requested disclosure.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-V1 exact squared-L2 search requires independent typed vector/space, distance-use and result disclosure qualification, including TOP 0. G1-V does not imply this model, approximate indexes or COS-RANK1. A numeric score under rank-only authority or an unproved comparator blocks release; keep the unqualified metric route disabled instead of changing distance semantics or returning a fake empty result.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Preserve requested metric, typed vector parameter and output slot roles through the neutral union. Do not depend on a scorer, model, index or query implementation to select exactness or infer space membership. Authorized binding owns space, dimension and score disclosure, including TOP 0. If proof is missing or a profile excludes the score role, reject rather than unconditionally producing an empty result.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use registered SDL-V1 L2_SQUARED with q=(0,0), candidates (1,0) and (0,1), keys 2 and 1, TOP 1 and authorized distance. Expect key 1 with exact squared distance 1 by declared key tie-break. Repeat with rank-only COS-RANK1 and numeric distance request: refuse even with TOP 0. Review selected metric/disclosure witness and scorer/provider counters; no score fallback.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L53: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R127 | Review section |
| Requirements | L29: literal candidate | Review context |
| Invariants | L23: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/vector_search.rs | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L19: Implementation handoff R087 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R112 | Review section |
| Recovery | L55: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R122 | Review section |
| Observability | L43: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CCA99A2CDD4E135078C4-8280448FF8 | 43 | evidence_group |
| TEST-CCA99A2CDD4E135078C4-3A3E996287 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R087; L24: Input RegisteredVectorSyntax and explicit metric/result role; output unbound typed-reference TopK request, not scorer admission. Preserve space/parameter roles and exactness qualifier until authorized binder; reject unregistered approximation or metric as syntax/effective-profile mismatch. Fixture: a named typed target and TOP 0 still require later rights; a syntactic zero cap never clears a missing model-space parameter. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R127; L78: Preserve requested metric, typed vector parameter and output slot roles through the neutral union. Do not depend on a scorer, model, index or query implementation to select exactness or infer space membership. Authorized binding owns space, dimension and score disclosure, including TOP 0. If proof is missing or a profile excludes the score role, reject rather than unconditionally producing an empty result.; existing IDs TEST-CCA99A2CDD4E135078C4-3A3E996287 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R112; L60: An exact registered metric, space-qualified typed parameter and valid rights may give a typed empty result for TOP 0 after full binding. Missing space proof or requesting a numeric score under rank-only COS-RANK1 refuses even at TOP 0, with no candidate/score disclosure or scorer invocation. Release binding resources and retry only a newly authorized supported role/parameter, not by silently removing the projection. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R131; L84: Use registered SDL-V1 L2_SQUARED with q=(0,0), candidates (1,0) and (0,1), keys 2 and 1, TOP 1 and authorized distance. Expect key 1 with exact squared distance 1 by declared key tie-break. Repeat with rank-only COS-RANK1 and numeric distance request: refuse even with TOP 0. Review selected metric/disclosure witness and scorer/provider counters; no score fallback.; existing IDs TEST-CCA99A2CDD4E135078C4-3A3E996287 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Versioned inert metric, target vector operand, filter and requested k.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [132-sdl-v1-exact-vector-profile.md](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [vector_search.contract.md](../../../samueldb-sdl/src/parser/vector_search.contract.md).

### Normative behaviour and paired acceptance

**REQ-CCA99A2CDD4E135078C4-R153-01.** MUST retain ranking-only COS-RANK1 distinction and refuse a score projection under this profile

**TEST-CCA99A2CDD4E135078C4-R153-01 (NotRun; verifies REQ-CCA99A2CDD4E135078C4-R153-01).** NotRun: construct ranking-only request containing distance projection and verify refusal without rounded score

**REQ-CCA99A2CDD4E135078C4-R153-02.** MUST preserve requested k and metric explicitly rather than infer a metric or approximation from vector shape

**TEST-CCA99A2CDD4E135078C4-R153-02 (NotRun; verifies REQ-CCA99A2CDD4E135078C4-R153-02).** NotRun: submit an unknown metric with valid vector operand and k=3; assert no Euclidean or approximate substitute

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep requested k even when zero and preserve explicit squared-distance metric and target slot. Top-k is not a grant and does not waive descriptor or distance-use binding. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [132-sdl-v1-exact-vector-profile.md](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-CCA99A2CDD4E135078C4-R193-01.** Keep requested k even when zero and preserve explicit squared-distance metric and target slot; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-CCA99A2CDD4E135078C4-R193-01 (NotRun; verifies REQ-CCA99A2CDD4E135078C4-R193-01).** TOP 0 with an incompatible target remains unqualified even when no candidates would be returned.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** V1 comparator, full eligible scan and result fence.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-V1-syntax: Own only the positively constructible selected inert neutral variant. Retain one relation, vector field, typed target parameter reference, literal nonnegative TOP, explicit L2_SQUARED, optional scalar predicate and projection/distance switch. TOP 0 remains distinct from absence of TOP. No scalar target reuse, vector literal, alternate metric, inference, wildcard or approximation; bind types and shape later. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral vector_search variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [132-sdl-v1-exact-vector-profile.md](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [vector_search.contract.md](../../../samueldb-sdl/src/parser/vector_search.contract.md).

**REQ-CCA99A2CDD4E135078C4-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-CCA99A2CDD4E135078C4-R195-01 (NotRun; verifies REQ-CCA99A2CDD4E135078C4-R195-01).** Neutral vector_search carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 0 RETURN id WITH DISTANCE; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example SEARCH items NEAREST ON features TO $q USING L2_SQUARED WHERE enabled TOP 10 RETURN id,label WITH DISTANCE; negative SEARCH items NEAREST ON features TO $q USING COSINE TOP 1 RETURN id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/vector_search.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-V1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-CCA99A2CDD4E135078C4-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/vector_search.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-CCA99A2CDD4E135078C4-R196-01 (NotRun; verifies REQ-CCA99A2CDD4E135078C4-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/vector_search.contract.md membership and scope SDL-V1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-CCA99A2CDD4E135078C4-R236-01: This role MUST preserve explicit target vector and named metric with typed parameter sites; no distance evaluation, dimension binding or execution. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-CCA99A2CDD4E135078C4-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
