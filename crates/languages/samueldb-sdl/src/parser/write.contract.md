---
document_id: "SDB-DOC-C1151595E63C1F316760"
title: "Contract: crates/languages/samueldb-sdl/src/parser/write.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/write.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/write.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/write.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C1151595E63C1F316760-R153-01","REQ-C1151595E63C1F316760-R153-02"]
test_ids: ["TEST-C1151595E63C1F316760-F7A86C685F","TEST-C1151595E63C1F316760-BED7DE933A","TEST-C1151595E63C1F316760-F64E85B391","TEST-C1151595E63C1F316760-R153-01","TEST-C1151595E63C1F316760-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "da6948ebc730e3c8d79a982fd3da2c8574e03d8bdb5f02157d111211ead5c586"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e2fd52a45075648e67adc2152673fa9952aaf74ccc1b3aca79dca1f82b8aab2a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-C1151595E63C1F316760-F64E85B391"],"verification":["TEST-C1151595E63C1F316760-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-C1151595E63C1F316760-R153-01","test":"TEST-C1151595E63C1F316760-R153-01","status":"NotRun"},{"requirement":"REQ-C1151595E63C1F316760-R153-02","test":"TEST-C1151595E63C1F316760-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-sdl/src/parser/write.rs

**Proposed Safe Rust source; design only.** Owner: sdl. [SDL-W1 grammar](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Boundary
Parse the complete opted-in SDL-W1 grammar, restricted arithmetic and key-targeted guards, with exact EOF.

## Acceptance
Unsupported range, nesting, mixed DDL and statement suffix refuse before preparation.

## Profile-specific parsing and typed binding (R082)

Dispatch only an admitted SDL-W1 request to either CREATE COLLECTION or a nonempty TRANSACTION block; require the internal semicolon after every mutation and at most one optional top-level semicolon followed by EOF. Capture key-target equality separately from the optional parenthesized guard; retain ordered assignments and source spans for binder validation without resolving IDs. Fixture: DELETE followed by an unparenthesized residual OR or by a SELECT suffix yields no preparable prefix.

## Implementation handoff R087

[Build order and qualification evidence](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedSDLWriteTokens and explicit write grammar version; output one inert structured write request, no mutation. Verify complete syntax and EOF prior to shared command binder, keeping assertions/key roles explicit. On unsupported trailing clause discard partial parse. Fixture: one admitted write grammar form yields an AST only; concatenated second operation cannot execute valid prefix.

## Paired interface R093 · Q07

[Integration rule Q07](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q07) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/write.contract.md).

Q07 producer for language-api/surface/write via inert AST/lowering. Check registered effect kind, complete statement and explicit roles before handoff; syntax may name an action but never enters transaction or effect ports. Fixture: valid singular write hands off once; trailing second write cannot issue either request.

## Implementation acceptance R097-LANGUAGE-33

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse TRANSACTION { DELETE FROM items WHERE id = $k AND (enabled); }; assert an ordered single mutation, exact key equality and separate parenthesized guard. Delete only the mutation's internal semicolon: assert syntax refusal before preparation, even though the optional outer semicolon remains.

## End-to-end schedule R102-L04-1

[Implementation schedule L04](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l04) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/ast/write.contract.md#end-to-end-schedule-r102-l04-2) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/surface/write.contract.md#end-to-end-schedule-r102-l04-3). Documentary acceptance only; not executed.

L04 · Step 1 of 3. With SDL-W1 enabled, parse TRANSACTION { UPDATE items SET note = NULL WHERE id = $key; }; to exact EOF. Record ordered one-mutation block, explicit NULL assignment and separate point target. Remove the internal semicolon; require whole-statement refusal with zero AST handoff and no effects regardless of the outer semicolon.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use the hand-listed L04 transaction shape with one mutation, explicit NULL and the $key point target, and count its required internal semicolon separately from the optional outer one. The write parser owner must capture AST handoff only for the complete baseline. Deleting only the inner semicolon must produce refusal, no partial AST and no effect call, or approval is blocked.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Start only after explicit SDL-W1 admission and receipt of complete edition-scoped tokens. Parse one CREATE or nonempty ordered mutation block with required mutation separators, point equality and independent guard, and seal exact EOF before handing off to write AST construction. Missing separator, unrelated tail or mixed operation block prevents a write AST, preparation or effect.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A complete selected SDL-W1 block with internal semicolons and exact EOF may yield one inert ordered mutation AST. Missing internal separator or appended unrelated statement refuses the entire source; retain only a bounded diagnostic, no prefix AST, write reservation or replay identity. Drop parser scratch; retry after supplying corrected whole source under valid selection, not by stripping the rejected suffix.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Treat arithmetic syntax in SDL-W1 separately from row targeting: an assignment may use only one binary addition or subtraction of admitted scalars, and a guard only refines the retained primary-key equality through its required parentheses. Another operator or unparenthesized OR is not an expanded update predicate and must leave no complete write AST.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-W1 release requires exact parser evidence for CREATE or a complete nonempty transaction block, per-mutation separators and EOF; separate catalog/transaction authorities are mandatory. A valid-looking mutation prefix, syntax-only effect handles or false terminal receipts block release. G1-V typed writes or a D1C writer do not qualify this parser; leave native write admission disabled.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Create complete SDL-W1 syntax from bounded selected tokens using the approved language-api/error/resource crate edges only. Do not import catalog, storage or transactions to resolve key, create schema or prepare writes in the parser. Missing internal semicolon, extra statement or unavailable profile stops before AST sealing and cannot mint a mutation identity.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under SDL-W1 parse TRANSACTION { DELETE FROM items WHERE id = $k AND (enabled); }; as one key equality plus independent guard, not a range write. Remove the required internal semicolon or append a second statement; both refuse at syntax before any prepare. Retain exact token extent and inert shape/dispatch counter separately from qualified binder and transaction authority.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L69: Dependency and authority boundary R128 | Review section |
| Does not own | L5: Boundary | Review section |
| Requirements | L43: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L37: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R087 | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: Implementation handoff R087 | Review section |
| Concurrency | L67: literal candidate | Review context |
| Scalability | L55: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L55: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R112 | Review section |
| Recovery | L51: Failure decisions R112 | Review section |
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
| TEST-C1151595E63C1F316760-F7A86C685F | 8 | evidence_group |
| TEST-C1151595E63C1F316760-BED7DE933A | 39 | evidence_group |
| TEST-C1151595E63C1F316760-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R087; L20: Input AdmittedSDLWriteTokens and explicit write grammar version; output one inert structured write request, no mutation. Verify complete syntax and EOF prior to shared command binder, keeping assertions/key roles explicit. On unsupported trailing clause discard partial parse. Fixture: one admitted write grammar form yields an AST only; concatenated second operation cannot execute valid prefix. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Create complete SDL-W1 syntax from bounded selected tokens using the approved language-api/error/resource crate edges only. Do not import catalog, storage or transactions to resolve key, create schema or prepare writes in the parser. Missing internal semicolon, extra statement or unavailable profile stops before AST sealing and cannot mint a mutation identity.; existing IDs TEST-C1151595E63C1F316760-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R112; L56: A complete selected SDL-W1 block with internal semicolons and exact EOF may yield one inert ordered mutation AST. Missing internal separator or appended unrelated statement refuses the entire source; retain only a bounded diagnostic, no prefix AST, write reservation or replay identity. Drop parser scratch; retry after supplying corrected whole source under valid selection, not by stripping the rejected suffix. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: Under SDL-W1 parse TRANSACTION { DELETE FROM items WHERE id = $k AND (enabled); }; as one key equality plus independent guard, not a range write. Remove the required internal semicolon or append a second statement; both refuse at syntax before any prepare. Retain exact token extent and inert shape/dispatch counter separately from qualified binder and transaction authority.; existing IDs TEST-C1151595E63C1F316760-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL-W1 complete create or atomic transaction syntax with guarded mutations.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [write.contract.md](../../../samueldb-language-api/src/surface/write.contract.md).

### Normative behaviour and paired acceptance

**REQ-C1151595E63C1F316760-R153-01.** MUST require internal semicolon per mutation and exact permitted top-level termination, refusing valid prefix on malformed suffix

**TEST-C1151595E63C1F316760-R153-01 (NotRun; verifies REQ-C1151595E63C1F316760-R153-01).** NotRun: give a two-mutation block missing second terminator and verify zero complete transaction candidates

**REQ-C1151595E63C1F316760-R153-02.** MUST preserve equality key target and separately parenthesized guard, refusing unsupported residual syntax without preparation

**TEST-C1151595E63C1F316760-R153-02 (NotRun; verifies REQ-C1151595E63C1F316760-R153-02).** NotRun: supply DELETE with unparenthesized residual OR after key-target and verify parser returns no preparable write shape

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
