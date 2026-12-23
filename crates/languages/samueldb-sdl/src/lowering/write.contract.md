---
document_id: "SDB-DOC-4E1CBF304D3DC06D6E44"
title: "Contract: crates/languages/samueldb-sdl/src/lowering/write.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/lowering/write.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/lowering/write.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/lowering/write.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4E1CBF304D3DC06D6E44-R152-01","REQ-4E1CBF304D3DC06D6E44-R152-02","REQ-4E1CBF304D3DC06D6E44-R193-01","REQ-4E1CBF304D3DC06D6E44-R195-01","REQ-4E1CBF304D3DC06D6E44-R196-01","REQ-4E1CBF304D3DC06D6E44-R197-01","REQ-4E1CBF304D3DC06D6E44-R237-01"]
test_ids: ["TEST-4E1CBF304D3DC06D6E44-F7A86C685F","TEST-4E1CBF304D3DC06D6E44-BED7DE933A","TEST-4E1CBF304D3DC06D6E44-0DE88809FB","TEST-4E1CBF304D3DC06D6E44-R152-01","TEST-4E1CBF304D3DC06D6E44-R152-02","TEST-4E1CBF304D3DC06D6E44-R193-01","TEST-4E1CBF304D3DC06D6E44-R195-01","TEST-4E1CBF304D3DC06D6E44-R196-01","TEST-4E1CBF304D3DC06D6E44-R197-01","TEST-4E1CBF304D3DC06D6E44-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "cc8b4a7e6f6bbca005755f40ad845d533f84dcc780a75df44900acc42ab26f08"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "245f8493a7a9ee95e8fd24ac1273ed1b6b241d61e3109569a1207bc11a4be843"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-4E1CBF304D3DC06D6E44-0DE88809FB"],"verification":["TEST-4E1CBF304D3DC06D6E44-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-4E1CBF304D3DC06D6E44-R152-01","test":"TEST-4E1CBF304D3DC06D6E44-R152-01","status":"NotRun"},{"requirement":"REQ-4E1CBF304D3DC06D6E44-R152-02","test":"TEST-4E1CBF304D3DC06D6E44-R152-02","status":"NotRun"},{"requirement":"REQ-4E1CBF304D3DC06D6E44-R193-01","test":"TEST-4E1CBF304D3DC06D6E44-R193-01","status":"NotRun"},{"requirement":"REQ-4E1CBF304D3DC06D6E44-R195-01","test":"TEST-4E1CBF304D3DC06D6E44-R195-01","status":"NotRun"},{"requirement":"REQ-4E1CBF304D3DC06D6E44-R196-01","test":"TEST-4E1CBF304D3DC06D6E44-R196-01","status":"NotRun"},{"requirement":"REQ-4E1CBF304D3DC06D6E44-R197-01","test":"TEST-4E1CBF304D3DC06D6E44-R197-01","status":"NotRun"},{"requirement":"REQ-4E1CBF304D3DC06D6E44-R237-01","test":"TEST-4E1CBF304D3DC06D6E44-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"W1 authority-approved semantics and transaction preparation"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-W1-syntax: D4 scoped; runtime NotRun"]
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL conditional KV, SQL DML constraints/grouping language profile, transactions and policy effect authority remain held."}
---

# Contract: crates/languages/samueldb-sdl/src/lowering/write.rs

**Proposed Safe Rust source; design only.** Owner: sdl. [SDL-W1 grammar](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Boundary
Lower syntax to neutral unbound write request; pass all guards and scope references for later binding. Never freeze effects in parser or mint retry identity.

## Acceptance
Unbound code cannot issue commit, ignore guards or evaluate raw text after uncertain Apply.

## Explicit SDL registry and inert syntax (R079)

Capture stable target descriptors, guard and exact assignments as intent, not committed effect. Ordinary transaction binds base and original canonical effect. Equal AST against two different base versions cannot authorize duplicate resolution.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input frozen successful write syntax, parameter values, scope and exact descriptor evidence; output authorized staged request to the transaction authority or refusal. Resolve stable IDs and validate all bound statements before any operation effects, preserve declared order and do not perform the retained receipt resolution as a new write. Invalid final assignment must leave no first-effect publication. SDL-W1 syntax qualification grants neither G1-V nor D1C automatic SQL/SDL write enablement.

## Paired interface R091 · J03

[Integration rule J03](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j03) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/ast/write.contract.md).

J03 consumer of SDL ast/write. Require validated matching grammar and write-kind, preserve ordered role/parameter distinctions into the inert request, and make no DDL or staged write call. Fixture: an explicit Null stays named in lowered full row; a missing required syntax role never transfers authority or acquires a replay reservation.

## Implementation acceptance R097-LANGUAGE-20

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Bind a two-mutation SDL-W1 block with authorized descriptors, valid keys and assignments; assert one staged transaction handoff with the two mutations in source order, not two independent commits. Make the final assignment type incompatible: assert refusal before staging any effect, zero commit/receipt publication, and no first-row change.

## End-to-end schedule R102-L05-3

[Implementation schedule L05](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l05) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#end-to-end-schedule-r102-l05-1) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#end-to-end-schedule-r102-l05-2). Documentary acceptance only; not executed.

L05 · Step 3 of 3. With a separate, properly qualified SDL-W1 block UPDATE items SET enabled = TRUE WHERE id = $id inside TRANSACTION, lower to ordered unbound write roles using an independently supplied host grant. In the paired control use a requester denied by live policy and offer the unactivated L05 ALLOW proposal as purported permission. Lowering must never redeem it; at the authoritative bind/stage boundary assert denial, zero staging/retry reservation and zero commits.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Compare the positive inert W1 output against the independent UPDATE enablement fixture: one ordered assignment enabled=TRUE and point key $id. The lowering owner and authoritative bind witness must distinguish this role transfer from the control using the unactivated ALLOW proposal for a denied caller. A staging operation, retry reservation or commit in the denied trace blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require the write AST owner's completed matching SDL-W1 variant, ordered clauses, parameter references and point-target/guard separation before normalizing anything. Pass the result as an unbound complete mutation role set to independent catalog/transaction binding. Missing shape or edition proof stops before effects; an unactivated policy proposal is not a live write grant and cannot substitute for binding.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An exact W1 AST and matching selected shape can yield inert ordered mutation roles; missing syntax or an unactivated ALLOW candidate cannot yield staged effects for a caller denied by live policy. Drop private lowering state and retain no new retry reservation or receipt. Submit corrected full syntax and current trusted authority to the separate writer gate before any new attempt.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/113-sdl-w1-atomic-bind-and-apply.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Lower each source assignment and key/guard operand into its exact ordered neutral role without evaluating against live rows. Preserve separate field and parameter references across all mutations so the authoritative binder can validate every statement against one immutable descriptor before any stage. A final invalid assignment cannot be removed while retaining an authorized prefix.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-W1 release needs proof that exact parsed write and guards lower to one inert typed candidate and that actual authorization and binding remain with qualified owners. Unauthorized or mismatched base/scope must open no writer or manufacture retry identity; leave Apply closed before all witnesses are observed. No G1-V language readiness is implied.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Transform completed syntactic SDL-W1 roles into language-api's unbound write request; the allowed frontend side has no direct transaction, catalog or query dependency. Exact identifiers, writable descriptors, idempotency reservations and terminal decisions belong to independent bind/transaction owners. Without their qualified route, no staged effect or replay identity may be issued from lowering.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Lower a qualified W1 block of two ordered point assignments and compare the unbound shape to the original assignments. Give the authoritative binder a mismatched type for the final assignment: no first-stage effect or receipt. Retain distinct lowering/validation/transaction counters and compare corrected input's one staging handoff rather than two commits.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-010

**Sdl write large delta.**

- **Input and exact expected result:** In admitted SDL-W1 preserve TRANSACTION { UPDATE items SET balance = balance + INT "18446744073709551616" WHERE id = $k; }; as one ordered assignment, tagged delta and separate point target. For Integer balance 1, qualified exact execution expects 18446744073709551617.
- **Scope, failure and reviewer evidence:** With Decimal balance or failed work grant, the transaction owner must refuse before publication, not truncate the delta or split the operation. Keep lowering, binding and original effect witnesses separate.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L69: Dependency and authority boundary R126 | Review section |
| Does not own | L5: Boundary | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L6: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L55: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L25: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R113 | Review section |
| Recovery | L51: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-4E1CBF304D3DC06D6E44-F7A86C685F | 8 | evidence_group |
| TEST-4E1CBF304D3DC06D6E44-BED7DE933A | 39 | evidence_group |
| TEST-4E1CBF304D3DC06D6E44-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input frozen successful write syntax, parameter values, scope and exact descriptor evidence; output authorized staged request to the transaction authority or refusal. Resolve stable IDs and validate all bound statements before any operation effects, preserve declared order and do not perform the retained receipt resolution as a new write. Invalid final assignment must leave no first-effect publication. SDL-W1 syntax qualification grants neither G1-V nor D1C automatic SQL/SDL write enablement. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R126; L74: Transform completed syntactic SDL-W1 roles into language-api's unbound write request; the allowed frontend side has no direct transaction, catalog or query dependency. Exact identifiers, writable descriptors, idempotency reservations and terminal decisions belong to independent bind/transaction owners. Without their qualified route, no staged effect or replay identity may be issued from lowering.; existing IDs TEST-4E1CBF304D3DC06D6E44-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R113; L56: An exact W1 AST and matching selected shape can yield inert ordered mutation roles; missing syntax or an unactivated ALLOW candidate cannot yield staged effects for a caller denied by live policy. Drop private lowering state and retain no new retry reservation or receipt. Submit corrected full syntax and current trusted authority to the separate writer gate before any new attempt. | Review applicability and completeness |
| Acceptance evidence | L76–81, Implementation evidence packet R132; L80: Lower a qualified W1 block of two ordered point assignments and compare the unbound shape to the original assignments. Give the authoritative binder a mismatched type for the final assignment: no first-stage effect or receipt. Retain distinct lowering/validation/transaction counters and compare corrected input's one staging handoff rather than two commits.; existing IDs TEST-4E1CBF304D3DC06D6E44-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

The SDL lowering stage receives a validated SDL-W1 AST and preserves ordered syntax roles, parameter references and guard descriptors in an inert language-api write request. The subsequent checked binder/transaction handoff in R086 is not a second authority inside SDL; descriptor resolution, staging and effect identity remain with downstream owners.

Related controlling paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [write.contract.md](../ast/write.contract.md) · [query.md](../../../../../docs/implementation/crates/query.md).


**REQ-4E1CBF304D3DC06D6E44-R152-01.** MUST preserve full source order and point-guard syntax without resolving catalog IDs, staging effects or minting commit/replay identity in SDL lowering.

**TEST-4E1CBF304D3DC06D6E44-R152-01 (NotRun; verifies REQ-4E1CBF304D3DC06D6E44-R152-01).** NotRun: lower a two-mutation block with a guarded UPDATE followed by DELETE and compare preserved role order; provide an unresolved field label and confirm the inert output does not acquire a catalog lease, transaction handle or replay reservation.

**REQ-4E1CBF304D3DC06D6E44-R152-02.** MUST preserve the semantic distinction between an explicit NULL atom, an absent required role and a supplied typed parameter reference through AST-to-request lowering.

**TEST-4E1CBF304D3DC06D6E44-R152-02 (NotRun; verifies REQ-4E1CBF304D3DC06D6E44-R152-02).** NotRun: compare a valid nullable assignment with explicit NULL to an AST missing its assignment value and an AST carrying a declared parameter; assert explicit Null, refusal, and immutable slot reference respectively, with zero writes from this boundary.

**Applicability:** SDL-W1 is optional and separately qualified for G1-V and D1C; SDL itself depends only on language-api, error and resource, and does not resolve type/catalog authority or authorize operations. End-to-end mutation effects remain a transaction concern.

**Open before D4:** The R086 wording about resolved stable IDs and staged handoff is broader than the SDL owner boundary; implementation review must interpret it as downstream integration acceptance, not as additional SDL responsibilities. Verify actual binder/staging call graph when available.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Lower each ordered operation and its original guard as one neutral request record; never convert guard evaluation failure into absent guard. Retain source span for later semantic diagnostics without effects. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md).

**REQ-4E1CBF304D3DC06D6E44-R193-01.** Lower each ordered operation and its original guard as one neutral request record; never convert guard evaluation failure into absent guard; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-4E1CBF304D3DC06D6E44-R193-01 (NotRun; verifies REQ-4E1CBF304D3DC06D6E44-R193-01).** Lower a block whose second operation has a guard; compare exact operation order and guard presence, with zero transaction starts.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** W1 authority-approved semantics and transaction preparation.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

W1-syntax: lower one sealed write AST into the neutral write variant preserving ordered create fields or ordered block mutations plus point/guard/assignment roles and original spans. Does not canonicalize typed values, evaluate guards, reserve write stage or construct retry ID. Scope and execution remain owner-bound downstream.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [write.contract.md](../parser/write.contract.md) · [write.contract.md](../../../samueldb-language-api/src/surface/write.contract.md).

**REQ-4E1CBF304D3DC06D6E44-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-4E1CBF304D3DC06D6E44-R195-01 (NotRun; verifies REQ-4E1CBF304D3DC06D6E44-R195-01).** Lower a complete block with ordered INSERT then DELETE of same lexical target: compare two neutral operation records, exact preserved operand order/spans and guard presence; no transaction/effect record exists.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/lowering/write.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-W1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4E1CBF304D3DC06D6E44-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/lowering/write.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-4E1CBF304D3DC06D6E44-R196-01 (NotRun; verifies REQ-4E1CBF304D3DC06D6E44-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/lowering/write.contract.md membership and scope SDL-W1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

New private verification source proposal: exact tests/integration/typed_language_effects.rs relative ../../../../../tests/integration/typed_language_effects.rs to crates/languages/samueldb-sdl/src/lowering/write.rs as one private cfg(test)-only child under existing native sdl-w1-syntax selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [typed_language_effects.contract.md](../../../../../tests/integration/typed_language_effects.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-4E1CBF304D3DC06D6E44-R197-01.** crates/languages/samueldb-sdl/src/lowering/write.contract.md MUST admit exactly one new private child only under sdl-w1-syntax cfg(test) for the stated named scope.

**TEST-4E1CBF304D3DC06D6E44-R197-01 (NotRun; verifies REQ-4E1CBF304D3DC06D6E44-R197-01).** NotRun: inspect crates/languages/samueldb-sdl/src/lowering/write.contract.md normal/selected test source units, verify tests/integration/typed_language_effects.rs only as one private child. Reject duplicate external tests/integration/typed_language_effects.rs target or ordinary inclusion.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL conditional KV, SQL DML constraints/grouping language profile, transactions and policy effect authority remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-4E1CBF304D3DC06D6E44-R237-01: This role MUST preserve mutually exclusive create relation descriptor or complete transaction block, typed lexical values, assignments with optional binary +/- and point-equality guards; inert exact source only. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-4E1CBF304D3DC06D6E44-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
