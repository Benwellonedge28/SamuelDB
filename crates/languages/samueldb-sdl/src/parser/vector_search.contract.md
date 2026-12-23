---
document_id: "SDB-DOC-F9423BBBC795D68157E2"
title: "Contract: crates/languages/samueldb-sdl/src/parser/vector_search.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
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
requirement_ids: ["REQ-F9423BBBC795D68157E2-R153-01","REQ-F9423BBBC795D68157E2-R153-02","REQ-F9423BBBC795D68157E2-R193-01","REQ-F9423BBBC795D68157E2-R195-01","REQ-F9423BBBC795D68157E2-R196-01","REQ-F9423BBBC795D68157E2-R236-01"]
test_ids: ["TEST-F9423BBBC795D68157E2-BED7DE933A","TEST-F9423BBBC795D68157E2-F3BC8883CC","TEST-F9423BBBC795D68157E2-R153-01","TEST-F9423BBBC795D68157E2-R153-02","TEST-F9423BBBC795D68157E2-R193-01","TEST-F9423BBBC795D68157E2-R195-01","TEST-F9423BBBC795D68157E2-R196-01","TEST-F9423BBBC795D68157E2-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "43ae67ebc34ce064221c3eecc6f81143cc6ebf00f005625fb7cd307ac1938956"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dc1bb5741020cc775bc8365c72fd993b29549edfd68e82dded12861eb5e2d9ca"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F9423BBBC795D68157E2-F3BC8883CC"],"verification":["TEST-F9423BBBC795D68157E2-F3BC8883CC"]}}
paired_requirement_tests: [{"requirement":"REQ-F9423BBBC795D68157E2-R153-01","test":"TEST-F9423BBBC795D68157E2-R153-01","status":"NotRun"},{"requirement":"REQ-F9423BBBC795D68157E2-R153-02","test":"TEST-F9423BBBC795D68157E2-R153-02","status":"NotRun"},{"requirement":"REQ-F9423BBBC795D68157E2-R193-01","test":"TEST-F9423BBBC795D68157E2-R193-01","status":"NotRun"},{"requirement":"REQ-F9423BBBC795D68157E2-R195-01","test":"TEST-F9423BBBC795D68157E2-R195-01","status":"NotRun"},{"requirement":"REQ-F9423BBBC795D68157E2-R196-01","test":"TEST-F9423BBBC795D68157E2-R196-01","status":"NotRun"},{"requirement":"REQ-F9423BBBC795D68157E2-R236-01","test":"TEST-F9423BBBC795D68157E2-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"V1 exact metric/profile selector and owner comparator"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-V1-syntax: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Check supported metric syntax and required query target/k before complete AST; TOP value remains unresolved typed syntax. Unavailable mode does not fall back to nearest neighbour defaults. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [132-sdl-v1-exact-vector-profile.md](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-F9423BBBC795D68157E2-R193-01.** Check supported metric syntax and required query target/k before complete AST; TOP value remains unresolved typed syntax; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-F9423BBBC795D68157E2-R193-01 (NotRun; verifies REQ-F9423BBBC795D68157E2-R193-01).** A syntactically valid exact-vector prefix containing an unsupported mode suffix performs no scan.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** V1 exact metric/profile selector and owner comparator.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-V1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain one relation, vector field, typed target parameter reference, literal nonnegative TOP, explicit L2_SQUARED, optional scalar predicate and projection/distance switch. TOP 0 remains distinct from absence of TOP. No scalar target reuse, vector literal, alternate metric, inference, wildcard or approximation; bind types and shape later. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [132-sdl-v1-exact-vector-profile.md](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [vector_search.contract.md](../../../samueldb-language-api/src/surface/vector_search.contract.md).

**REQ-F9423BBBC795D68157E2-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-F9423BBBC795D68157E2-R195-01 (NotRun; verifies REQ-F9423BBBC795D68157E2-R195-01).** Parser vector_search: Positive parse SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 0 RETURN id WITH DISTANCE; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example SEARCH items NEAREST ON features TO $q USING L2_SQUARED WHERE enabled TOP 10 RETURN id,label WITH DISTANCE; negative SEARCH items NEAREST ON features TO $q USING COSINE TOP 1 RETURN id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/vector_search.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-V1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F9423BBBC795D68157E2-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/vector_search.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F9423BBBC795D68157E2-R196-01 (NotRun; verifies REQ-F9423BBBC795D68157E2-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/vector_search.contract.md membership and scope SDL-V1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-F9423BBBC795D68157E2-R236-01: This role MUST preserve explicit target vector and named metric with typed parameter sites; no distance evaluation, dimension binding or execution. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-F9423BBBC795D68157E2-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
