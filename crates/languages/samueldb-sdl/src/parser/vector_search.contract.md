---
document_id: "SDB-DOC-F9423BBBC795D68157E2"
title: "Contract: crates/languages/samueldb-sdl/src/parser/vector_search.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/vector_search.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/vector_search.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/vector_search.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F9423BBBC795D68157E2-R153-01","REQ-F9423BBBC795D68157E2-R153-02"]
test_ids: ["TEST-F9423BBBC795D68157E2-BED7DE933A","TEST-F9423BBBC795D68157E2-F3BC8883CC","TEST-F9423BBBC795D68157E2-R153-01","TEST-F9423BBBC795D68157E2-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "43ae67ebc34ce064221c3eecc6f81143cc6ebf00f005625fb7cd307ac1938956"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "50944011cee2fc8473c06853c5c82a94a253cdd211918f954e1a525ef0f35ac0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F9423BBBC795D68157E2-F3BC8883CC"],"verification":["TEST-F9423BBBC795D68157E2-F3BC8883CC"]}}
paired_requirement_tests: [{"requirement":"REQ-F9423BBBC795D68157E2-R153-01","test":"TEST-F9423BBBC795D68157E2-R153-01","status":"NotRun"},{"requirement":"REQ-F9423BBBC795D68157E2-R153-02","test":"TEST-F9423BBBC795D68157E2-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-sdl/src/parser/vector_search.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [SDL-V1](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse the complete opted-in SDL-V1 search form and verify EOF under bounded syntax grants. No vector evaluation or model invocation.

## Required acceptance
Unknown metric/mode, unsafe fallback and scripts are rejected before execution.

## Explicit SDL registry and inert syntax (R079)

Capture metric, query operand and result count without flattening tensor/list shape. Duplicate metric refuses, and unsupported metric does not default to Euclidean distance.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input selected SDL-V1 query tokens; output request with distinct source, query vector slot and TOP shape; keep approved lexical type references inert pending exact dimension and authorized rank binding. Reject invalid shape or missing required operand rather than inferring a vector from unrelated scalar arguments. Similarity score disclosure and approximate candidate reading each require independent qualification.

## Paired interface R092 · Q06

[Integration rule Q06](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q06) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md).

Q06 producer for language-api/surface/vector_search. Parse registered exact SDL-V1 roles, one typed target slot, declared metric and bound syntax to EOF. Preserve distance projection separately from rank rows; never infer exactness from TOP value. Fixture: TOP 0 yields an inert typed request; unknown APPROXIMATE form does not lower to exact prefix.

## Implementation acceptance R097-LANGUAGE-32

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 2 RETURN id WITH DISTANCE; assert one parameter, selected metric and separate distance role. Replace $q with a literal array [1,2]: assert syntax refusal with no candidate, vector evaluation or model call.

## End-to-end schedule R102-L06-2

[Implementation schedule L06](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l06) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#end-to-end-schedule-r102-l06-1) · [Step 3](../../../../../tests/integration/sdl_bounded_procedure.contract.md#end-to-end-schedule-r102-l06-3). Documentary acceptance only; not executed.

L06 · Step 2 of 3. Independently admit SDL-V1 SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 0 RETURN id. Assert inert zero-count request retaining vector field, parameter and metric; rerun with a host that has only SDL-TS1 and require no vector request even though TOP is zero. The reference trace must separate grammar dispatch from binder and scorer invocation.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixture-owned SDL-V1 tuple features/$q/L2_SQUARED/TOP 0/id as the independent shape comparator; zero count does not erase any component. The parser owner must record one exact inert request with the qualified V1 host and zero vector requests under TS1 only. Scoring or binding during syntax admission, profile fallback or a fabricated empty result blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Begin with SDL-V1 registration and qualified lexer stream before consuming the field, typed parameter slot, exact metric, TOP count, projection and optional distance role. Send the complete shape after EOF to the vector surface, including TOP 0. An unsupported metric or missing operand stops parsing, not a conversion to approximate search, model inference or a zero-row result.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An enabled SDL-V1 exact L2_SQUARED search can preserve TOP 0, a typed parameter reference and any admitted distance role. A missing parameter, unsupported approximate form or disabled vector profile yields no syntax candidate or zero-row success. Discard private parse state; retry only a fresh complete request under explicit matching admission, not by switching metric or dropping a disclosure role.

## Master clause reconciliation R117 M15-008

[Pinned master clause M15-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L798-L798) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-008). Reviewed-partial; design only, runtime NotRun.

The existing optional SDL-V1 vector-query surface must accept only the registered exact squared-L2 search shape with a typed parameter slot. TOP 0 keeps field, target and result roles and does not imply permission, dimension or space compatibility. An unsupported metric or malformed operand cannot pass as an empty answer.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-V1 requires parser proof of one typed target slot, exact squared-L2 and declared result roles through EOF, independently qualified by vector space/rights owners even for TOP 0. An unsupported metric, literal vector or approximation accepted by fallback blocks release. G1-V alone is insufficient; disable the route instead of interpreting empty output as qualification.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Preserve SDL-V1 exact search roles from explicitly selected syntax through EOF at the neutral frontend boundary. A scorer, embedding model, vector index or SQL frontend is not an allowed parser dependency. Binding verifies exact space and rights even with TOP 0; an unsupported operand or metric is refused without inference or empty-result substitution.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

In qualified SDL-V1 parse SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 0 RETURN id WITH DISTANCE; retain exact metric, zero cap and requested separate distance slot. Under the same grammar replace the metric with COS_RANK1 or $q with an array literal; no valid exact prefix or empty result may survive. Retain complete inert roles, selected edition and zero scorer/inference calls during parsing.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-017

**Sdl vector cap not width.**

- **Input and exact expected result:** Under SDL-V1 parse SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 18446744073709551616 RETURN id with exact unsigned TOP syntax and separate parameter/metric roles. The binder may accept TOP 2 with two granted result slots, not the larger cap.
- **Scope, failure and reviewer evidence:** Never clamp large TOP, wrap it to zero, omit target verification or infer ANN. Keep parser role witness and policy-bound refusal plus no candidate enumeration.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L83: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L19: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F9423BBBC795D68157E2-BED7DE933A | 39 | evidence_group |
| TEST-F9423BBBC795D68157E2-F3BC8883CC | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input selected SDL-V1 query tokens; output request with distinct source, query vector slot and TOP shape; keep approved lexical type references inert pending exact dimension and authorized rank binding. Reject invalid shape or missing required operand rather than inferring a vector from unrelated scalar arguments. Similarity score disclosure and approximate candidate reading each require independent qualification. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Preserve SDL-V1 exact search roles from explicitly selected syntax through EOF at the neutral frontend boundary. A scorer, embedding model, vector index or SQL frontend is not an allowed parser dependency. Binding verifies exact space and rights even with TOP 0; an unsupported operand or metric is refused without inference or empty-result substitution.; existing IDs TEST-F9423BBBC795D68157E2-F3BC8883CC | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: An enabled SDL-V1 exact L2_SQUARED search can preserve TOP 0, a typed parameter reference and any admitted distance role. A missing parameter, unsupported approximate form or disabled vector profile yields no syntax candidate or zero-row success. Discard private parse state; retry only a fresh complete request under explicit matching admission, not by switching metric or dropping a disclosure role. | Review applicability and completeness |
| Acceptance evidence | L76–81, Implementation evidence packet R133; L80: In qualified SDL-V1 parse SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 0 RETURN id WITH DISTANCE; retain exact metric, zero cap and requested separate distance slot. Under the same grammar replace the metric with COS_RANK1 or $q with an array literal; no valid exact prefix or empty result may survive. Retain complete inert roles, selected edition and zero scorer/inference calls during parsing.; existing IDs TEST-F9423BBBC795D68157E2-F3BC8883CC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected V1 search metric, operand and TOP grammar to EOF.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [132-sdl-v1-exact-vector-profile.md](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [vector_search.contract.md](../../../samueldb-language-api/src/surface/vector_search.contract.md).

### Normative behaviour and paired acceptance

**REQ-F9423BBBC795D68157E2-R153-01.** MUST refuse repeated or unknown metric selector without substituting the Euclidean metric from default syntax

**TEST-F9423BBBC795D68157E2-R153-01 (NotRun; verifies REQ-F9423BBBC795D68157E2-R153-01).** NotRun: present two metric declarations with different names and verify no vector request accepted

**REQ-F9423BBBC795D68157E2-R153-02.** MUST retain operand shape and TOP role separately; reject absent vector operand rather than infer from result count

**TEST-F9423BBBC795D68157E2-R153-02 (NotRun; verifies REQ-F9423BBBC795D68157E2-R153-02).** NotRun: supply TOP 4 with no required vector argument under qualified grammar and assert complete syntax refusal

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
