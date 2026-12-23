---
document_id: "SDB-DOC-824E954A34699D6E4F94"
title: "Contract: crates/languages/samueldb-sdl/src/ast/statement.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/ast/statement.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/ast/statement.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/ast/statement.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-824E954A34699D6E4F94-7F3E86DD5E","REQ-824E954A34699D6E4F94-R153-01","REQ-824E954A34699D6E4F94-R153-02","REQ-824E954A34699D6E4F94-R194-01","REQ-824E954A34699D6E4F94-R197-01","REQ-824E954A34699D6E4F94-R219-01","REQ-824E954A34699D6E4F94-R221-01","REQ-824E954A34699D6E4F94-R236-01","REQ-824E954A34699D6E4F94-R237-01"]
test_ids: ["TEST-824E954A34699D6E4F94-822A5B4516","TEST-824E954A34699D6E4F94-CA0B7888D9","TEST-824E954A34699D6E4F94-9F9797D6C9","TEST-824E954A34699D6E4F94-R153-01","TEST-824E954A34699D6E4F94-R153-02","TEST-824E954A34699D6E4F94-R194-01","TEST-824E954A34699D6E4F94-R197-01","TEST-824E954A34699D6E4F94-R219-01","TEST-824E954A34699D6E4F94-R221-01","TEST-824E954A34699D6E4F94-R236-01","TEST-824E954A34699D6E4F94-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "6765eabef8ab94e322e11f6ca7f22f51fd0999770255490a4f4f8df9cc7c3ed8"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "216d8caa5cd3f9268f05d06ae4d674d2e02e2676d68e91a7484d3b5e026e66c6"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-824E954A34699D6E4F94-7F3E86DD5E","TEST-824E954A34699D6E4F94-822A5B4516"],"dependency":["TEST-824E954A34699D6E4F94-9F9797D6C9"],"verification":["TEST-824E954A34699D6E4F94-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-824E954A34699D6E4F94-R153-01","test":"TEST-824E954A34699D6E4F94-R153-01","status":"NotRun"},{"requirement":"REQ-824E954A34699D6E4F94-R153-02","test":"TEST-824E954A34699D6E4F94-R153-02","status":"NotRun"},{"requirement":"REQ-824E954A34699D6E4F94-R194-01","test":"TEST-824E954A34699D6E4F94-R194-01","status":"NotRun"},{"requirement":"REQ-824E954A34699D6E4F94-R197-01","test":"TEST-824E954A34699D6E4F94-R197-01","status":"NotRun"},{"requirement":"REQ-824E954A34699D6E4F94-R219-01","test":"TEST-824E954A34699D6E4F94-R219-01","status":"Pass"},{"requirement":"REQ-824E954A34699D6E4F94-R221-01","test":"TEST-824E954A34699D6E4F94-R221-01","status":"NotRun"},{"requirement":"REQ-824E954A34699D6E4F94-R236-01","test":"TEST-824E954A34699D6E4F94-R236-01","status":"NotRun"},{"requirement":"REQ-824E954A34699D6E4F94-R237-01","test":"TEST-824E954A34699D6E4F94-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/ast/statement.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
SDL-0 statement AST nodes.

## Behavior and authority
Represent legal source, filter, projection, order, limit and spans; no catalog IDs or committed effects.

## Acceptance
Unsupported command cannot inhabit SDL-0 read AST with fabricated defaults.

## Exact source and dialect boundary (R078)

Retain edition, exact source revision fingerprint, statement family and placeholder offsets. Structural equivalence is not version or extent evidence. Reformatting invalidates old diagnostic spans even when normalized AST meaning is unchanged.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input one completed profile-specific parse; output exactly one intent class with ordered projection/parameter occurrences and explicit target-role variants. Preserve source-local separate historical, subscription and mutation roles; ordinary scalar values cannot replace any capability-bearing role. A second statement or unsupported grammar suffix invalidates the whole syntax result before scope/provider calls.

## Paired interface R092 · Q02

[Integration rule Q02](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q02) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/formatter.contract.md).

Q02 producer for SDL formatter. Supply complete immutable edition-tagged syntax tree with semantic surface roles intact; diagnostic recovery fragments are not qualified normal statements. Fixture: ordered projection id,label survives the AST handoff; malformed recovered expression refuses ordinary canonical formatting.

## Implementation acceptance R097-LANGUAGE-16

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

After EOF, emit no effects from the statement AST for FROM items WHERE id = $k SELECT label, id; assert SDL 0.1 tag, source identity, ordered projection label then id and parameter span [22,24). Add a semicolon and a second read: assert no completed AST or formatter handoff for the surviving prefix.

## End-to-end schedule R101-L02-2

[Implementation schedule L02](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l02) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#end-to-end-schedule-r101-l02-1) · [Step 3](../../../../../crates/languages/samueldb-sdl/src/formatter.contract.md#end-to-end-schedule-r101-l02-3). Documentary acceptance only; not executed.

L02 · Step 2 of 3. Deliver the qualified immutable L02 statement as one read, ordered projection label then id, one typed Decimal literal whose retained lexeme includes the trailing zeros, exact edition and source generation A. Confirm that a byte-equivalent reopening as generation B does not make spans from A current. Preserve the immutable A witness separately from the host's revision for any requested edit.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Compare the completed L02 intent to a fixture-defined tuple: one read, label then id, typed Decimal and original lexeme DEC "1.2300", edition SDL 0.1 and source generation A. The AST owner must retain original A span evidence and independently show that a byte-identical B attachment has no authority for A mappings. Substituted spans, reordered fields or normalized lexeme block sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take the AST owner's sealed read and its exact edition, source generation, ordered roles and literal spans. Freeze the statement view before offering it to lowering and SDL-FMT1; the formatter receives original lexemes and projection order, not authority to edit another generation. An incomplete or stale source witness cannot be rebased on equivalent-looking text.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A sealed statement with ordered label/id projection and original DEC "1.2300" lexeme yields inert statement evidence for source A. A byte-identical source B cannot receive spans proven for A, and an unsealed fragment yields no statement. Drop stale mappings without editing or executing either source; obtain a fresh same-edition parse against B before handing off to formatting or lowering.

## Master clause reconciliation R117 M15-038

[Pinned master clause M15-038](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L867-L867) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-038). Reviewed-partial; design only, runtime NotRun.

Preserve requested projection order separately from result ordering in the completed SDL-0 statement. Pass explicit ordering clauses and omission intact to lowering; do not infer an order from AST storage, parse traversal or a provider's incidental output. Statement spans and literal spelling remain bound to the original source generation.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

The SDL-0 statement owner needs exact source identity, edition and ordered projection/literal witnesses before giving them to independent lowering or SDL-FMT1 authoring. Mixed-source spans or a reordered output tree block this path even when visible results might coincide. Volatile G1-V typed queries need no formatter or native statement AST; omit unqualified authoring capability.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Retain ordered clause roles and literal spans from the completed parse for existing SDL lowering/formatting consumers. Do not import numeric normalization, query plan or effect owners to rewrite logical meaning here. Source revision and grammar identity must match before passing a normal statement; stale or incomplete provenance withholds the AST or edit mapping.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use FROM items WHERE id = INT "2" SELECT label, id with one generation A and a byte-equivalent generation B. Verify the completed A tree preserves projection order, but its spans are not applicable to B. Retain the statement tuple and both source identities separately from the formatter applicability decision.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-004

**Sdl scale bearing statement.**

- **Input and exact expected result:** Use FROM items WHERE price = DEC "100000000000000000000.2300" SELECT label, id. Statement AST preserves the original decimal lexeme and projection order; exact numeric equality downstream does not rewrite presentation scale.
- **Scope, failure and reviewer evidence:** A byte-equivalent reopened source generation does not inherit spans for a formatter edit. Retain source/edition, original literal lexeme and projection witnesses separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L40: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L28: literal candidate | Review context |
| Resource safety | L56: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R105 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-824E954A34699D6E4F94-7F3E86DD5E | 8 | requirement_group |
| TEST-824E954A34699D6E4F94-822A5B4516 | 11 | evidence_group |
| TEST-824E954A34699D6E4F94-CA0B7888D9 | 42 | evidence_group |
| TEST-824E954A34699D6E4F94-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Input one completed profile-specific parse; output exactly one intent class with ordered projection/parameter occurrences and explicit target-role variants. Preserve source-local separate historical, subscription and mutation roles; ordinary scalar values cannot replace any capability-bearing role. A second statement or unsupported grammar suffix invalidates the whole syntax result before scope/provider calls. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Represent legal source, filter, projection, order, limit and spans; no catalog IDs or committed effects.; existing IDs REQ-824E954A34699D6E4F94-7F3E86DD5E, TEST-824E954A34699D6E4F94-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Retain ordered clause roles and literal spans from the completed parse for existing SDL lowering/formatting consumers. Do not import numeric normalization, query plan or effect owners to rewrite logical meaning here. Source revision and grammar identity must match before passing a normal statement; stale or incomplete provenance withholds the AST or edit mapping.; existing IDs TEST-824E954A34699D6E4F94-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: A sealed statement with ordered label/id projection and original DEC "1.2300" lexeme yields inert statement evidence for source A. A byte-identical source B cannot receive spans proven for A, and an unsealed fragment yields no statement. Drop stale mappings without editing or executing either source; obtain a fresh same-edition parse against B before handing off to formatting or lowering. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R132; L83: Use FROM items WHERE id = INT "2" SELECT label, id with one generation A and a byte-equivalent generation B. Verify the completed A tree preserves projection order, but its spans are not applicable to B. Retain the statement tuple and both source identities separately from the formatter applicability decision.; existing IDs TEST-824E954A34699D6E4F94-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-824E954A34699D6E4F94-7F3E86DD5E, TEST-824E954A34699D6E4F94-822A5B4516 and existing verification identifiers TEST-824E954A34699D6E4F94-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL-0 statement record of source/filter/projection/order/limit and exact source identity.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [formatter.contract.md](../formatter.contract.md) · [432-r101-end-to-end-schedules-round-four.md](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

### Normative behaviour and paired acceptance

**REQ-824E954A34699D6E4F94-R153-01.** MUST retain ordered clause roles and placeholder offsets without inventing defaults for unsupported statement shapes

**TEST-824E954A34699D6E4F94-R153-01 (NotRun; verifies REQ-824E954A34699D6E4F94-R153-01).** NotRun: build candidate with an unregistered command node and assert it cannot be represented as an SDL-0 read statement

**REQ-824E954A34699D6E4F94-R153-02.** MUST bind syntax provenance to source generation even when reformatted statements normalize to the same structure

**TEST-824E954A34699D6E4F94-R153-02 (NotRun; verifies REQ-824E954A34699D6E4F94-R153-02).** NotRun: compare identical semantic read with extra leading spacing; ensure old source offsets remain invalid for newly formatted bytes

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

Retain namespace and key literal/reference spans separately from any authorized scope.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](../parser/key_lookup.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-824E954A34699D6E4F94-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-824E954A34699D6E4F94-R194-01 (NotRun; verifies REQ-824E954A34699D6E4F94-R194-01).** Quoted Ratios preserves case, bare RATIOS folds; neither creates ObjectRef.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

Own local private ProcedureFixtureSyntax shape exactly stated, capture original source identity and token spans, return Formal(0) or Literal(bool). No identifiers from arbitrary unqualified tree. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-824E954A34699D6E4F94-R197-01.** Procedure AST MUST represent one exact formal and matching declared typed return atom, not assign public IDs.

**TEST-824E954A34699D6E4F94-R197-01 (NotRun; verifies REQ-824E954A34699D6E4F94-R197-01).** NotRun: x matching formal canonical name returns Formal(0), literal TRUE returns Literal(true), y refuses independent of name display.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-824E954A34699D6E4F94-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Charged syntax holds immutable source, relation, projection, flat predicate and retained excluded ORDER/LIMIT; independent settlement. sdl0_tags_quotes_and_named_spans_remain_inert and sdl0_refuses_malformed_and_broader_without_lowering passed.

**TEST-824E954A34699D6E4F94-R219-01 (Pass; verifies REQ-824E954A34699D6E4F94-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-824E954A34699D6E4F94-R221-01.** Own one charged retained ParsedK1 syntax backing borrowing original immutable UTF-8 source. Checked release consumes backing; no live descriptor, key-value, token or provider authority. Existing relation projection/predicate AST unchanged when separately selected.

**TEST-824E954A34699D6E4F94-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-824E954A34699D6E4F94-R236-01: This role MUST preserve dispatch only the selected profile grammar, source-bound shape allocated only after EOF, precharged buffers retained under original grant. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-824E954A34699D6E4F94-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-824E954A34699D6E4F94-R237-01: This role MUST preserve selected typed role registration and shared parser helpers, canonical lexical name comparisons and exact private PROC0 Boolean descriptor, full EOF before final charged buffer. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-824E954A34699D6E4F94-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
