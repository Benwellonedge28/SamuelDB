---
document_id: "SDB-DOC-22C35EB30E78154914C7"
title: "Contract: crates/languages/samueldb-sdl/src/ast/write.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/ast/write.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/ast/write.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/ast/write.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-22C35EB30E78154914C7-R153-01","REQ-22C35EB30E78154914C7-R153-02","REQ-22C35EB30E78154914C7-R193-01","REQ-22C35EB30E78154914C7-R195-01","REQ-22C35EB30E78154914C7-R196-01","REQ-22C35EB30E78154914C7-R237-01"]
test_ids: ["TEST-22C35EB30E78154914C7-F7A86C685F","TEST-22C35EB30E78154914C7-BED7DE933A","TEST-22C35EB30E78154914C7-0DE88809FB","TEST-22C35EB30E78154914C7-R153-01","TEST-22C35EB30E78154914C7-R153-02","TEST-22C35EB30E78154914C7-R193-01","TEST-22C35EB30E78154914C7-R195-01","TEST-22C35EB30E78154914C7-R196-01","TEST-22C35EB30E78154914C7-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "d4e73049bfd680d0ebeb1323dc4c978e21f758cd1a18ce7ba797c4f416af025c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bd6b050a8d397c4419150acce8b2bd165fd2537e4b605afd26303a527549c117"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-22C35EB30E78154914C7-0DE88809FB"],"verification":["TEST-22C35EB30E78154914C7-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-22C35EB30E78154914C7-R153-01","test":"TEST-22C35EB30E78154914C7-R153-01","status":"NotRun"},{"requirement":"REQ-22C35EB30E78154914C7-R153-02","test":"TEST-22C35EB30E78154914C7-R153-02","status":"NotRun"},{"requirement":"REQ-22C35EB30E78154914C7-R193-01","test":"TEST-22C35EB30E78154914C7-R193-01","status":"NotRun"},{"requirement":"REQ-22C35EB30E78154914C7-R195-01","test":"TEST-22C35EB30E78154914C7-R195-01","status":"NotRun"},{"requirement":"REQ-22C35EB30E78154914C7-R196-01","test":"TEST-22C35EB30E78154914C7-R196-01","status":"NotRun"},{"requirement":"REQ-22C35EB30E78154914C7-R237-01","test":"TEST-22C35EB30E78154914C7-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"W1 grammar qualification and bound write semantics"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-W1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/ast/write.rs

**Proposed Safe Rust source; design only.** Owner: sdl. [SDL-W1 grammar](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Boundary
Represent exact field declarations and ordered atomic operations with guarded keys. Preserve source locations and lexical literals; leave types and keys unresolved.

## Acceptance
Verify assignments remain distinct syntax values; no mutable runtime handles.

## Explicit SDL registry and inert syntax (R079)

Preserve assignment targets, read expressions and lexical order as separate fields. Do not coalesce duplicate lexical targets or claim safety. Distinct aliases binding same field refuse with no effects.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-W1 typed-syntax candidate; output inert DDL-create or ordered mutation block, never a mixed syntax batch. Store exact assignment order, key equality and independent optional guard so later bind can check them separately. Valid short transaction has one ordered mutation; a parser recovery sentinel for a missing mutation must not become an executable empty commit.

## Paired interface R091 · J03

[Integration rule J03](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j03) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/lowering/write.contract.md).

J03 producer for SDL lowering/write. Preserve complete admitted write-kind, object/field/key role identities as syntax and exact parameter references before normalization. Require a single grammatical operation, keeping source order where visible. Fixture: explicit typed null and omitted field remain different AST states; invalid structure creates no repair-by-default write AST.

## Implementation acceptance R097-LANGUAGE-17

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

For SDL-W1 preserve an UPDATE with assignments b then a, a separate exact primary-key equality and an independent parenthesized guard in an ordered one-mutation block. Present a recovered TRANSACTION body with no mutation: assert no completed block, no fabricated no-op and zero write lowering.

## End-to-end schedule R102-L04-2

[Implementation schedule L04](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l04) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/write.contract.md#end-to-end-schedule-r102-l04-1) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/surface/write.contract.md#end-to-end-schedule-r102-l04-3). Documentary acceptance only; not executed.

L04 · Step 2 of 3. Seal only the complete L04 syntax and preserve the assignment slot as explicit Null, exact key parameter and order. Inject a recovery node with a missing assignment expression. It must not be represented as legal Null or as an omitted column; record zero completed write ASTs for the injected control.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use a hand-built expectation for L04: single UPDATE note assignment with explicit Null, separate point-target parameter $key, and original assignment order. The write AST owner must capture both the completed shape and the recovery-node rejection. A completed AST for a missing assignment child, a generated Null, or an omitted field accepted as repair blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Accept only the SDL-W1 parser owner's EOF-checked CREATE or nonempty transaction shape with ordered assignment and separate point equality and guard roles. Keep explicit Null distinct from a missing child. Hand the completed variant to write lowering as inert syntax; missing mutation, mixed operation kind or recovery node stops construction with no empty commit surrogate.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An EOF-checked W1 mutation with explicit Null and separate key/guard can form a completed write AST. A recovery node with missing assignment, empty block or mixed command yields no usable tree or no-op receipt. Retire incomplete branch state without staging effects; require complete corrected grammar and a fresh authorization path downstream for any new submission.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

In the completed SDL-W1 block retain declaration/assignment order, primary-key equality and residual guard as independently inspectable syntax roles. If a source UPDATE declares the same assignment name twice, the AST must not collapse those occurrences into a last-wins map; preserve enough original spans for the authoritative binder to reject duplicates without preparing effects.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-W1's proposed write AST remains independently gated from typed G1-V operations. The SDL owner must show one intact ordered write block with explicit Null distinct from missing syntax and complete key/guard roles. A recovered mutation that seals as a no-op or rewrite blocks release; leave W1 syntax unavailable and use only separately qualified typed paths.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build the inert W1 declaration or ordered transaction variant from certified syntax, using the existing SDL crate edges only. Avoid direct catalog and transaction dependencies for key resolution, guard evaluation or stage/commit. Downstream binding owns these checks; missing mutation or a recovery placeholder must stop construction rather than becoming an empty transaction.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For completed W1 TRANSACTION { UPDATE items SET note = NULL WHERE id = $key; }, compare explicit Null assignment and distinct key reference to a fixed AST oracle. A recovery node with missing assignment operand must not become Null or produce a complete tree. Retain ordered role snapshots and actual lowerer counts for each input.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L73: literal candidate | Review context |
| Ownership | L69: Dependency and authority boundary R127 | Review section |
| Does not own | L5: Boundary | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L61: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L53: literal candidate | Review context |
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
| TEST-22C35EB30E78154914C7-F7A86C685F | 8 | evidence_group |
| TEST-22C35EB30E78154914C7-BED7DE933A | 39 | evidence_group |
| TEST-22C35EB30E78154914C7-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input SDL-W1 typed-syntax candidate; output inert DDL-create or ordered mutation block, never a mixed syntax batch. Store exact assignment order, key equality and independent optional guard so later bind can check them separately. Valid short transaction has one ordered mutation; a parser recovery sentinel for a missing mutation must not become an executable empty commit. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Build the inert W1 declaration or ordered transaction variant from certified syntax, using the existing SDL crate edges only. Avoid direct catalog and transaction dependencies for key resolution, guard evaluation or stage/commit. Downstream binding owns these checks; missing mutation or a recovery placeholder must stop construction rather than becoming an empty transaction.; existing IDs TEST-22C35EB30E78154914C7-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R113; L56: An EOF-checked W1 mutation with explicit Null and separate key/guard can form a completed write AST. A recovery node with missing assignment, empty block or mixed command yields no usable tree or no-op receipt. Retire incomplete branch state without staging effects; require complete corrected grammar and a fresh authorization path downstream for any new submission. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: For completed W1 TRANSACTION { UPDATE items SET note = NULL WHERE id = $key; }, compare explicit Null assignment and distinct key reference to a fixed AST oracle. A recovery node with missing assignment operand must not become Null or produce a complete tree. Retain ordered role snapshots and actual lowerer counts for each input.; existing IDs TEST-22C35EB30E78154914C7-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Ordered syntax of field declarations/atomic operations and guarded keys, not resolved effects.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [write.contract.md](../lowering/write.contract.md).

### Normative behaviour and paired acceptance

**REQ-22C35EB30E78154914C7-R153-01.** MUST preserve all lexical assignment targets and source locations without coalescing repeated identities before binder

**TEST-22C35EB30E78154914C7-R153-01 (NotRun; verifies REQ-22C35EB30E78154914C7-R153-01).** NotRun: build two assignments targeting equivalent textual names at different source offsets and assert both nodes are retained

**REQ-22C35EB30E78154914C7-R153-02.** MUST separate key-target syntax from residual guard and prevent AST nodes from storing mutable runtime handles

**TEST-22C35EB30E78154914C7-R153-02 (NotRun; verifies REQ-22C35EB30E78154914C7-R153-02).** NotRun: construct keyed candidate with attached explicit residual guard and attempt storage handle injection; verify no authorized effect object

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Preserve occurrence-specific source spans for each guard and assignment, including repeated textual target names. AST copies use fallible storage before appending ordered operation entries. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md).

**REQ-22C35EB30E78154914C7-R193-01.** Preserve occurrence-specific source spans for each guard and assignment, including repeated textual target names; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-22C35EB30E78154914C7-R193-01 (NotRun; verifies REQ-22C35EB30E78154914C7-R193-01).** Two assignments on different lines preserve their distinct spans; malformed closing block exposes no valid partial AST to execution.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** W1 grammar qualification and bound write semantics.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

W1-syntax: write AST has private separate CreateCollection and TransactionBlock variants. Create stores ordered field declarations including lexical type and explicit nullability/key annotation. Block owns all mutation nodes in lexical order, each with original target/point/guard/assignment spans; no bound key, writer handle or effect identity. Capture complete block delimiters before releasing AST.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [write.contract.md](../parser/write.contract.md) · [write.contract.md](../../../samueldb-language-api/src/surface/write.contract.md).

**REQ-22C35EB30E78154914C7-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-22C35EB30E78154914C7-R195-01 (NotRun; verifies REQ-22C35EB30E78154914C7-R195-01).** Parse TRANSACTION { DELETE FROM items WHERE id = INT "1"; } to one block with one Delete node and exact tagged key/point spans. Missing closing brace exposes no complete AST. Record node ownership and source extent; no transaction dispatch.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/ast/write.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-W1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-22C35EB30E78154914C7-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/ast/write.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-22C35EB30E78154914C7-R196-01 (NotRun; verifies REQ-22C35EB30E78154914C7-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/ast/write.contract.md membership and scope SDL-W1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-22C35EB30E78154914C7-R237-01: This role MUST preserve mutually exclusive create relation descriptor or complete transaction block, typed lexical values, assignments with optional binary +/- and point-equality guards; inert exact source only. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-22C35EB30E78154914C7-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
