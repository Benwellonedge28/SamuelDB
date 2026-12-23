---
document_id: "SDB-DOC-81050FC9D9D995364A65"
title: "Contract: crates/languages/samueldb-language-api/src/surface/write.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/write.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/write.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/write.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-81050FC9D9D995364A65-R153-01","REQ-81050FC9D9D995364A65-R153-02","REQ-81050FC9D9D995364A65-R193-01","REQ-81050FC9D9D995364A65-R195-01","REQ-81050FC9D9D995364A65-R196-01","REQ-81050FC9D9D995364A65-R237-01"]
test_ids: ["TEST-81050FC9D9D995364A65-F7A86C685F","TEST-81050FC9D9D995364A65-521A5466F5","TEST-81050FC9D9D995364A65-F64E85B391","TEST-81050FC9D9D995364A65-R153-01","TEST-81050FC9D9D995364A65-R153-02","TEST-81050FC9D9D995364A65-R193-01","TEST-81050FC9D9D995364A65-R195-01","TEST-81050FC9D9D995364A65-R196-01","TEST-81050FC9D9D995364A65-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "286089d70023f9fe8cfe12c52a6c18102af812ef4dc7b882297cbdd2fb565c6e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f4a6167adffd7affb8da024c7a2e9b71a1715aac6d68c5db27b6a36e65642ebe"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-81050FC9D9D995364A65-F64E85B391"],"verification":["TEST-81050FC9D9D995364A65-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-81050FC9D9D995364A65-R153-01","test":"TEST-81050FC9D9D995364A65-R153-01","status":"NotRun"},{"requirement":"REQ-81050FC9D9D995364A65-R153-02","test":"TEST-81050FC9D9D995364A65-R153-02","status":"NotRun"},{"requirement":"REQ-81050FC9D9D995364A65-R193-01","test":"TEST-81050FC9D9D995364A65-R193-01","status":"NotRun"},{"requirement":"REQ-81050FC9D9D995364A65-R195-01","test":"TEST-81050FC9D9D995364A65-R195-01","status":"NotRun"},{"requirement":"REQ-81050FC9D9D995364A65-R196-01","test":"TEST-81050FC9D9D995364A65-R196-01","status":"NotRun"},{"requirement":"REQ-81050FC9D9D995364A65-R237-01","test":"TEST-81050FC9D9D995364A65-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"W1 binder, prepared transaction identity and commit authority"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-W1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/write.rs

**Proposed Safe Rust source; design only.** Owner: language-api. [SDL-W1 grammar](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Boundary
Carry unbound CreateCollection and atomic block nodes with source spans, declared profile and no provider/handle authority.

## Acceptance
Reject unversioned or malformed effect class; no user-supplied authority entry.

## Typed frontend request boundaries (R081)

Preserve source order and stable span attribution for a complete atomic block; retain exact frontend effect class in its versioned node. Reject unconsumed end tokens and unknown effects before handing off a mutation shape. If the second statement is malformed, no valid first statement reaches admission on its own.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedWriteGrammarTag and complete ordered inert statement; output mutation roles plus explicit effect-profile requirement, not authorization. Validate structural key/value and result roles, then pass to shared command binder while preserving all effects and validations. Fixture: syntactic Put succeeds as inert form only; unknown duplicate key role refuses and no replay reservation is created.

## Paired interface R093 · Q07

[Integration rule Q07](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q07) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/write.contract.md).

Q07 consumer of lowered write syntax. Check exact admitted shape and edition before emitting complete unbound mutation role set; preserve prepared guards but do not treat parse-time conditions as write authorization. Fixture: Null supplied stays distinct from no assignment; a request token cannot override host read-only mode or mint mutation identity.

## Implementation acceptance R094-QUERY-21

[Evidence protocol and card register](../../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A21 request is not grant. Construct approved SDL-W1-shaped inert request and pass it through frontend while host explicitly selects read-only mode; retain syntactic validity but reject its effect at authoritative binding with zero mutation/retry reservations. Control suitable authorized selected mode only permits a bounded bind, not a commit by surface. Record declared effect vs derived effect disposition separately.

## End-to-end schedule R102-L04-3

[Implementation schedule L04](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l04) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/write.contract.md#end-to-end-schedule-r102-l04-1) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/ast/write.contract.md#end-to-end-schedule-r102-l04-2). Documentary acceptance only; not executed.

L04 · Step 3 of 3. Check the inert normalized L04 request against matching edition and host write capability, keeping explicit Null distinct from absence. Then hold the request fixed and retest with read-only host authority. Assert no accepted effect route, retry identity or mutation reservation; in the permitted case the surface emits at most the complete inert role set, never a commit.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use a manually specified role comparison distinguishing UPDATE note = NULL from an absent assignment in L04, with no surface-owned effect rights. The write-surface owner must record the qualified inert handoff and the same request's refusal under read-only authority. Any mutation/retry reservation, commit, or disappearance of the explicit Null role blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Connect the qualified SDL-W1 syntax handoff only after its complete statement/assignment roles and edition have been validated. Pass the inert ordered mutation set, key equality and guard semantics to independent write binding, preserving explicit Null. A mismatched host write mode or incomplete role set stops admission; staging and retry identity belong to authoritative transaction processing, not this surface.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A matching SDL-W1 write mode may emit inert ordered roles with explicit Null; a missing assignment or read-only host mode admits no effect. Discard the rejected request without opening transaction staging, allocating replay identity or exposing protected fields. Retry with a corrected complete request and independent current write authority; the original syntax or policy preview cannot grant execution.

## Master clause reconciliation R119 M14-003

[Pinned master clause M14-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L701-L701) · [Reconciliation register](../../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m14-003). Reviewed-partial; design only, runtime NotRun.

The SDL-W1 surface is not an ACID authority: retain one complete validated mutation block with its explicit Null, key-target equality and guard roles for the transaction owner. No surface request carries a commit, durable receipt or write-retry identity, and host read-only scope cannot be overridden by an apparently valid transaction body.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-W1 may target separately qualified volatile G1-V or durable D1C, but neither runtime makes native write syntax available by itself. Require exact grammar/edition, full mutation roles, explicit write mode and independent transaction-owner binding/terminal evidence. A syntax-only authorization or partially staged block stops release; disable SDL-W1 without delegating it to SQL or promising durable receipts for volatile inputs.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Carry one complete unbound mutation role set, preserving explicit Null, point key and guard. Do not import catalog/transaction owners to prepare or mint retry identities at the surface. The host/query bind and transaction owner enforce write mode, scope and receipts. Without matching mode or complete syntax proof, refuse and leave all authority-bearing operations unstarted.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use complete SDL-W1 TRANSACTION { UPDATE items SET note = NULL WHERE id = $key; }; with a nullable field and compare a missing assignment child and read-only host selections. The positive surface retains explicit Null and sends unbound intent once; controls produce no effect route or retry identity. Retain host selection, shape and independent transaction owner evidence, never equating syntax with execution.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L69: Dependency and authority boundary R127 | Review section |
| Does not own | L5: Boundary | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L37: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/write.rs | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L15: Implementation handoff R088 | Review section |
| Concurrency | L6: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R113 | Review section |
| Recovery | L51: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R122 | Review section |
| Observability | L39: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-81050FC9D9D995364A65-F7A86C685F | 8 | evidence_group |
| TEST-81050FC9D9D995364A65-521A5466F5 | 39 | evidence_group |
| TEST-81050FC9D9D995364A65-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R088; L20: Input AdmittedWriteGrammarTag and complete ordered inert statement; output mutation roles plus explicit effect-profile requirement, not authorization. Validate structural key/value and result roles, then pass to shared command binder while preserving all effects and validations. Fixture: syntactic Put succeeds as inert form only; unknown duplicate key role refuses and no replay reservation is created. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Carry one complete unbound mutation role set, preserving explicit Null, point key and guard. Do not import catalog/transaction owners to prepare or mint retry identities at the surface. The host/query bind and transaction owner enforce write mode, scope and receipts. Without matching mode or complete syntax proof, refuse and leave all authority-bearing operations unstarted.; existing IDs TEST-81050FC9D9D995364A65-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R113; L56: A matching SDL-W1 write mode may emit inert ordered roles with explicit Null; a missing assignment or read-only host mode admits no effect. Discard the rejected request without opening transaction staging, allocating replay identity or exposing protected fields. Retry with a corrected complete request and independent current write authority; the original syntax or policy preview cannot grant execution. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: Use complete SDL-W1 TRANSACTION { UPDATE items SET note = NULL WHERE id = $key; }; with a nullable field and compare a missing assignment child and read-only host selections. The positive surface retains explicit Null and sends unbound intent once; controls produce no effect route or retry identity. Retain host selection, shape and independent transaction owner evidence, never equating syntax with execution.; existing IDs TEST-81050FC9D9D995364A65-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Unbound create or atomic block intent, ordered children and exact guards.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [write.contract.md](../../../samueldb-sdl/src/parser/write.contract.md).

### Normative behaviour and paired acceptance

**REQ-81050FC9D9D995364A65-R153-01.** MUST preserve source order and span of every operation until authoritative binding; never collapse duplicate-looking assignments

**TEST-81050FC9D9D995364A65-R153-01 (NotRun; verifies REQ-81050FC9D9D995364A65-R153-01).** NotRun: construct ordered assignments with repeated lexical target and confirm both syntax records remain for binding validation

**REQ-81050FC9D9D995364A65-R153-02.** MUST refuse malformed second operation in an atomic candidate before exposing the first as an independent request

**TEST-81050FC9D9D995364A65-R153-02 (NotRun; verifies REQ-81050FC9D9D995364A65-R153-02).** NotRun: build block with valid update followed by unregistered effect variant and assert zero accepted mutation requests

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Represent creation and atomic point operations as mutually exclusive command shapes. Ordered mutations and guard references are retained even if they name the same entity. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md).

**REQ-81050FC9D9D995364A65-R193-01.** Represent creation and atomic point operations as mutually exclusive command shapes; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-81050FC9D9D995364A65-R193-01 (NotRun; verifies REQ-81050FC9D9D995364A65-R193-01).** Two guarded edits to one key remain two planned operations; a create plus mutation is not normalized into one effect.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** W1 binder, prepared transaction identity and commit authority.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-W1-syntax: Own only the positively constructible selected inert neutral variant. Retain mutually exclusive CreateCollection or complete Transaction block AST, ordered field declarations/mutations/assignments and point guards, typed lexical literals, enclosing spans. No DDL/data mixing, nested transactions, unqualified range mutation, partial execution or effect identity. Lower as neutral inert write request only. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral write variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [write.contract.md](../../../samueldb-sdl/src/parser/write.contract.md).

**REQ-81050FC9D9D995364A65-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-81050FC9D9D995364A65-R195-01 (NotRun; verifies REQ-81050FC9D9D995364A65-R195-01).** Neutral write carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse TRANSACTION { DELETE FROM items WHERE id = INT "1"; }; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example CREATE COLLECTION items AS RELATION { id INTEGER PRIMARY KEY, label TEXT NOT NULL }; negative TRANSACTION { DELETE FROM items WHERE id = INT "1";; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/write.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-W1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-81050FC9D9D995364A65-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/write.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-81050FC9D9D995364A65-R196-01 (NotRun; verifies REQ-81050FC9D9D995364A65-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/write.contract.md membership and scope SDL-W1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-81050FC9D9D995364A65-R237-01: This role MUST preserve mutually exclusive create relation descriptor or complete transaction block, typed lexical values, assignments with optional binary +/- and point-equality guards; inert exact source only. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-81050FC9D9D995364A65-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
