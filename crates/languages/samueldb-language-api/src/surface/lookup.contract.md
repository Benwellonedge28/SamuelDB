---
document_id: "SDB-DOC-2578A22374E20B61479C"
title: "Contract: crates/languages/samueldb-language-api/src/surface/lookup.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-language-api/src/surface/lookup.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/lookup.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/lookup.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2578A22374E20B61479C-R153-01","REQ-2578A22374E20B61479C-R153-02","REQ-2578A22374E20B61479C-R193-01","REQ-2578A22374E20B61479C-R194-01","REQ-2578A22374E20B61479C-R195-01","REQ-2578A22374E20B61479C-R195-02","REQ-2578A22374E20B61479C-R221-01","REQ-2578A22374E20B61479C-R237-01"]
test_ids: ["TEST-2578A22374E20B61479C-521A5466F5","TEST-2578A22374E20B61479C-F64E85B391","TEST-2578A22374E20B61479C-R153-01","TEST-2578A22374E20B61479C-R153-02","TEST-2578A22374E20B61479C-R193-01","TEST-2578A22374E20B61479C-R194-01","TEST-2578A22374E20B61479C-R195-01","TEST-2578A22374E20B61479C-R195-02","TEST-2578A22374E20B61479C-R221-01","TEST-2578A22374E20B61479C-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "e016c2acdc5961507d68b3ff73db1a7e7c35b118254b8210484afa71e500b868"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c5b926b1a3b4aed3adfe10bc836da80f4ebf3da941b8c9fb409509e9b77149da"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-2578A22374E20B61479C-F64E85B391"],"verification":["TEST-2578A22374E20B61479C-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-2578A22374E20B61479C-R153-01","test":"TEST-2578A22374E20B61479C-R153-01","status":"NotRun"},{"requirement":"REQ-2578A22374E20B61479C-R153-02","test":"TEST-2578A22374E20B61479C-R153-02","status":"NotRun"},{"requirement":"REQ-2578A22374E20B61479C-R193-01","test":"TEST-2578A22374E20B61479C-R193-01","status":"NotRun"},{"requirement":"REQ-2578A22374E20B61479C-R194-01","test":"TEST-2578A22374E20B61479C-R194-01","status":"NotRun"},{"requirement":"REQ-2578A22374E20B61479C-R195-01","test":"TEST-2578A22374E20B61479C-R195-01","status":"NotRun"},{"requirement":"REQ-2578A22374E20B61479C-R195-02","test":"TEST-2578A22374E20B61479C-R195-02","status":"NotRun"},{"requirement":"REQ-2578A22374E20B61479C-R221-01","test":"TEST-2578A22374E20B61479C-R221-01","status":"NotRun"},{"requirement":"REQ-2578A22374E20B61479C-R237-01","test":"TEST-2578A22374E20B61479C-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"SDL-D1 typed path/point binding and authorized snapshot"}
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-K1-local: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/lookup.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [Document profile](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry bounded unbound typed KV point or literal document-path requests with explicit presence semantics and scope references, not executable handles.

## Required acceptance
Unknown mode, user-generated authority or scripted path segment cannot reach binding.

## Exact source and dialect boundary (R078)

Admit one authorized target, exact typed key and explicit absence rule; no scan/cast or target-name fallback. Text '42' must not read Integer 42. Unauthorized lookup cannot distinguish missing from present.

## Implementation handoff R087

[Build order and qualification evidence](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input VersionedLookupSyntax and typed-or-referenced key token; output inert lookup role with exact scoped object reference pending authorization. Match registered target/key shape and preserve presence semantics; discard invalid surface request before catalog access. Fixture: explicit typed bytes stay bytes, not Text; generic syntax object names cannot grant cross-tenant lookup.

## Paired interface R091 · J04

[Integration rule J04](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j04) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md).

J04 consumer of SDL parser/key_lookup. Retain exact key parameter role and lookup kind until binder proves qualified descriptor, scope and argument type. No inferred fallback to scan, write or recursive document lookup. Fixture: valid bytes key reference does not become Text; unsupported cross-object path refuses before source access.

## Implementation acceptance R097-LANGUAGE-05

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Pass a valid SDL-K1 lookup for data with a Bytes-typed key parameter containing byte 0x30: assert fixed object reference, parameter role and no Text coercion or candidate scan. Change the key payload to explicit Null: assert refusal before point-read and no NotFound result.

## End-to-end schedule R101-L03-3

[Implementation schedule L03](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l03) · [Step 1](../../../../../crates/languages/samueldb-language-api/src/frontend.contract.md#end-to-end-schedule-r101-l03-1) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#end-to-end-schedule-r101-l03-2). Documentary acceptance only; not executed.

L03 · Step 3 of 3. For the completed L03 syntax, preserve the exact typed Bytes parameter containing hexadecimal 30 and the logical ratios target for binding. A Bytes-key descriptor can consume it, but with Text "0" substituted under the same qualified descriptor, require downstream bind refusal before point-read; no Text/Bytes conversion, verified NotFound, scan or alternative target. Record parameter role and type, bind attempt count and read count; the surface itself obtains no storage authority.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

The oracle is an explicit type/value table: Bytes containing 0x30 is admissible to the qualified Bytes key descriptor; Text "0" is not equivalent. The lookup owner must attach actual key type, unchanged ratios object role, downstream bind disposition and point/scan call counts by case. Block sign-off if mismatch becomes NotFound, reaches a point read, or retries against another target.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Agree typed key roles and result intent with SDL-K1 parser and authoritative KV binding owners. Consume one complete edition-scoped target and literal or typed parameter role, then send query the unchanged lookup intent so it can qualify descriptor, scope and key type. A missing key tag or unsupported target stops this handoff; a descriptor mismatch is refused by binding, never defaulted to absence.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A qualified Bytes-key target and an exact Bytes parameter can proceed to one independently authorized point lookup; verified absence at its pinned snapshot may return NotFound. Text "0" offered to a Bytes descriptor is a typed refusal, not absence or a Text-to-Bytes cast. Release attempt-local bind state without opening a storage view on type refusal; retry only with corrected typed input and fresh scope.

## Master clause reconciliation R117 M15-007

[Pinned master clause M15-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L797-L797) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-007). Reviewed-partial; design only, runtime NotRun.

The SDL-K1 implementation of the key-value interface must retain one catalog object and an exact key class until authoritative binding. A Bytes key and similarly displayed Text key cannot match by spelling; profile refusal or failed authorization must remain distinct from verified absence at the admitted snapshot.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-K1 exact key lookup requires its own admitted frontend plus authoritative scoped KV binding and a matching key codec, regardless of whether G1-V provides other typed access. A Text/Bytes substitution or unsupported scope reported as NotFound is a red stop. Leave the native lookup route disabled rather than converting to a generic scan or enabling undocumented key syntax.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Carry SDL-K1 object and exact key roles through the inert language-api union, never a resolved store or key codec. No direct catalog, model or storage dependency may obtain data or implement fallback. The query/KV binder owns authoritative identity and codec proof; when absent reject the request rather than reporting NotFound or trying a same-looking key class.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Carry LOOKUP ratios KEY $key RETURN VALUE with a typed Bytes parameter containing hexadecimal 30 to exact authorized KV binding. Compare Text "0" under the same Bytes descriptor and separately a proven absent Bytes key: only the latter may return NotFound; the mismatched Text must not reach storage. Review the type-tag and point-read counter trace without leaking found/missing under a denied scope.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-011

**Sdl key adjacent integers.**

- **Input and exact expected result:** For qualified SDL-K1 use typed Integer $key with 18446744073709551616 and independently stored adjacent key 18446744073709551617. Exact key binding chooses only the matching scope/tag/value; a Text string with identical digits is not that key.
- **Scope, failure and reviewer evidence:** Mismatch refuses before point read rather than NotFound or machine-width alias. Review type and distinct canonical-key evidence with scoped read counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L11: Exact source and dialect boundary (R078) | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/lookup.rs | Review section |
| Behaviour | L37: literal candidate | Review context |
| Integration | L15: Implementation handoff R087 | Review section |
| Concurrency | L55: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | L90: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R112 | Review section |
| Recovery | L51: Failure decisions R112 | Review section |
| Serialization | L67: literal candidate | Review context |
| Compatibility | L63: Release qualification relevance R122 | Review section |
| Observability | L39: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L11: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-2578A22374E20B61479C-521A5466F5 | 39 | evidence_group |
| TEST-2578A22374E20B61479C-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R087; L20: Input VersionedLookupSyntax and typed-or-referenced key token; output inert lookup role with exact scoped object reference pending authorization. Match registered target/key shape and preserve presence semantics; discard invalid surface request before catalog access. Fixture: explicit typed bytes stay bytes, not Text; generic syntax object names cannot grant cross-tenant lookup. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Carry SDL-K1 object and exact key roles through the inert language-api union, never a resolved store or key codec. No direct catalog, model or storage dependency may obtain data or implement fallback. The query/KV binder owns authoritative identity and codec proof; when absent reject the request rather than reporting NotFound or trying a same-looking key class.; existing IDs TEST-2578A22374E20B61479C-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R112; L56: A qualified Bytes-key target and an exact Bytes parameter can proceed to one independently authorized point lookup; verified absence at its pinned snapshot may return NotFound. Text "0" offered to a Bytes descriptor is a typed refusal, not absence or a Text-to-Bytes cast. Release attempt-local bind state without opening a storage view on type refusal; retry only with corrected typed input and fresh scope. | Review applicability and completeness |
| Acceptance evidence | L76–81, Implementation evidence packet R131; L80: Carry LOOKUP ratios KEY $key RETURN VALUE with a typed Bytes parameter containing hexadecimal 30 to exact authorized KV binding. Compare Text "0" under the same Bytes descriptor and separately a proven absent Bytes key: only the latter may return NotFound; the mismatched Text must not reach storage. Review the type-tag and point-read counter trace without leaking found/missing under a denied scope.; existing IDs TEST-2578A22374E20B61479C-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed point or literal document lookup with presence rule, without executable handle.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [key_lookup.contract.md](../../../samueldb-sdl/src/parser/key_lookup.contract.md).

### Normative behaviour and paired acceptance

**REQ-2578A22374E20B61479C-R153-01.** MUST distinguish Integer key from Text key with same printed spelling before binder handoff

**TEST-2578A22374E20B61479C-R153-01 (NotRun; verifies REQ-2578A22374E20B61479C-R153-01).** NotRun: construct Integer 42 and Text 42 point requests and verify two distinct key role tags

**REQ-2578A22374E20B61479C-R153-02.** MUST reject executable or dynamic path elements rather than convert them into literal map selectors

**TEST-2578A22374E20B61479C-R153-02 (NotRun; verifies REQ-2578A22374E20B61479C-R153-02).** NotRun: insert a scripted path segment after one static member and assert no partial lookup object reaches binder

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Encode member and array-index steps as disjoint variants. A text member "0" is never the integer index 0; a parameter is an unresolved reference rather than a fabricated literal path. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md).

**REQ-2578A22374E20B61479C-R193-01.** Encode member and array-index steps as disjoint variants; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-2578A22374E20B61479C-R193-01 (NotRun; verifies REQ-2578A22374E20B61479C-R193-01).** Normalize member("0") and index(0); neither equals the other; unknown step prevents any provider call.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** SDL-D1 typed path/point binding and authorized snapshot.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Neutral K1 PointKV owns one namespace atom and Integer lexical literal, Text literal or typed parameter reference, all in source spans within complete edition/profile envelope. Broader DocumentPath distinct and unavailable in this scope. No model value/descriptor or authority-bearing fields; do not manufacture ObjectRef or interpret raw path. No wire encoding created.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](../../../samueldb-sdl/src/parser/key_lookup.contract.md) · [lowering.contract.md](../../../samueldb-sdl/src/lowering.contract.md) · [request.contract.md](../request.contract.md) · [validation.contract.md](../../../../samueldb-query/src/validation.contract.md).

**REQ-2578A22374E20B61479C-R194-01.** Carrier MUST preserve exactly one inert PointKV request, namespace/key tags, source extent and phase.

**TEST-2578A22374E20B61479C-R194-01 (NotRun; verifies REQ-2578A22374E20B61479C-R194-01).** Point(Text "K"), Point(Param $K), Point(Int lexical "1") remain distinct; wrong profile, DocumentPath or raw ObjectID cannot enter binding.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/languages/samueldb-language-api/src/surface/lookup.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): SDL-K1-local. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md).

**REQ-2578A22374E20B61479C-R195-01.** Preserve the approved role boundary for SDL-K1-local; do not use its documented handoff to widen the component or assert execution.

**TEST-2578A22374E20B61479C-R195-01 (NotRun; verifies REQ-2578A22374E20B61479C-R195-01).** RV195-APPROVAL-lookup.contract.md: verify this exact role against Rev194 scope membership SDL-K1-local; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 195 — Candidate design closure

SDL-D1-syntax: Own only the positively constructible selected inert neutral variant. Path steps distinguish exact quoted Member from minimal unsigned Index and retain projection aliases, optional predicate and cap. Duplicate aliases invalid, path root must lexically match declared alias; no dynamic path, wildcard or negative index. Output is DocumentPath neutral variant, not K1 PointKV. Bound-field alias/shape remain downstream. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral lookup variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [document_read.contract.md](../../../samueldb-sdl/src/parser/document_read.contract.md).

**REQ-2578A22374E20B61479C-R195-02.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-2578A22374E20B61479C-R195-02 (NotRun; verifies REQ-2578A22374E20B61479C-R195-02).** Neutral lookup carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse FROM DOCUMENT orders AS o SELECT o["0"] AS m, o[0] AS i; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM DOCUMENT orders AS o WHERE o["price"] >= DEC "12.30" SELECT o["items"][0]["sku"] AS sku LIMIT 10; negative FROM DOCUMENT orders AS o SELECT o[*] AS x; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-2578A22374E20B61479C-R221-01.** Own fixed inert source-bound LocalLookup with exact edition/profile, namespace atom and one parameter/tagged Integer/Text atom; reject wrong source, reversed/cross-source spans or unsupported categories at structural construction. Query independently verifies full grammar; constructor is not authority or parser attestation. No owned buffers or Resource dependency in neutral carrier.

**TEST-2578A22374E20B61479C-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 237 — scoped native candidate

REQ-2578A22374E20B61479C-R237-01: This role MUST preserve neutral document path records in selected D1 only, exact member/index tags and projection path references; prior K1 lookup remains separate. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-2578A22374E20B61479C-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
