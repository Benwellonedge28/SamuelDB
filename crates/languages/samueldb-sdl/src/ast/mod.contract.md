---
document_id: "SDB-DOC-E525FD828E4E501EBC64"
title: "Contract: crates/languages/samueldb-sdl/src/ast/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/ast/mod.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/ast/mod.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/ast/mod.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E525FD828E4E501EBC64-7F3E86DD5E","REQ-E525FD828E4E501EBC64-R153-01","REQ-E525FD828E4E501EBC64-R153-02","REQ-E525FD828E4E501EBC64-R194-01","REQ-E525FD828E4E501EBC64-R197-01","REQ-E525FD828E4E501EBC64-R219-01","REQ-E525FD828E4E501EBC64-R221-01","REQ-E525FD828E4E501EBC64-R236-01","REQ-E525FD828E4E501EBC64-R237-01"]
test_ids: ["TEST-E525FD828E4E501EBC64-822A5B4516","TEST-E525FD828E4E501EBC64-88F5CC3D8B","TEST-E525FD828E4E501EBC64-9F9797D6C9","TEST-E525FD828E4E501EBC64-R153-01","TEST-E525FD828E4E501EBC64-R153-02","TEST-E525FD828E4E501EBC64-R194-01","TEST-E525FD828E4E501EBC64-R197-01","TEST-E525FD828E4E501EBC64-R219-01","TEST-E525FD828E4E501EBC64-R221-01","TEST-E525FD828E4E501EBC64-R236-01","TEST-E525FD828E4E501EBC64-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "eea5c841666b47643f9f65cae24396c806439e6f807fa8cd98bea2982eff0957"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8bce24888a091b1fbe56b89a9f3d6acd0d510720650843b020f041e0d7ae2cb7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E525FD828E4E501EBC64-7F3E86DD5E","TEST-E525FD828E4E501EBC64-822A5B4516"],"dependency":["TEST-E525FD828E4E501EBC64-9F9797D6C9"],"verification":["TEST-E525FD828E4E501EBC64-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-E525FD828E4E501EBC64-R153-01","test":"TEST-E525FD828E4E501EBC64-R153-01","status":"NotRun"},{"requirement":"REQ-E525FD828E4E501EBC64-R153-02","test":"TEST-E525FD828E4E501EBC64-R153-02","status":"NotRun"},{"requirement":"REQ-E525FD828E4E501EBC64-R194-01","test":"TEST-E525FD828E4E501EBC64-R194-01","status":"NotRun"},{"requirement":"REQ-E525FD828E4E501EBC64-R197-01","test":"TEST-E525FD828E4E501EBC64-R197-01","status":"NotRun"},{"requirement":"REQ-E525FD828E4E501EBC64-R219-01","test":"TEST-E525FD828E4E501EBC64-R219-01","status":"Pass"},{"requirement":"REQ-E525FD828E4E501EBC64-R221-01","test":"TEST-E525FD828E4E501EBC64-R221-01","status":"NotRun"},{"requirement":"REQ-E525FD828E4E501EBC64-R236-01","test":"TEST-E525FD828E4E501EBC64-R236-01","status":"NotRun"},{"requirement":"REQ-E525FD828E4E501EBC64-R237-01","test":"TEST-E525FD828E4E501EBC64-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/ast/mod.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Versioned syntax tree boundary.

## Behavior and authority
Make nodes bounded and immutable after parse; retain lexical identity needed for diagnostics or compatible formatting.

## Acceptance
AST construction has no provider or executable typed-plan API.

## Explicit SDL registry and inert syntax (R079)

Distinguish incomplete/recovered editor AST from syntax-checked executable input in typing. Missing brace yields diagnostics tree but not an object accepted by lowering or execution.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input bounded parsed nodes and edition/source identity; output inert tree with explicit statement and clause variants, child order and source spans. Construct only after checking required roles are present; validation authority is not serialized into AST. Swapping operands of EXCEPT or endpoints of a directed edge changes shape even when visible names/types coincide. Missing child cannot be reconstructed from a reviewer-facing pretty print.

## Paired interface R093 · Q03

[Integration rule Q03](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q03) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/mod.contract.md).

Q03 producer of the private parser AST construction boundary. Keep variant constructors edition/profile scoped and preserve explicit absence roles; diagnostic recovery cannot call the completed-AST constructor. Fixture: matching read-role tree can seal after EOF, while recovered missing-expression node stays diagnostic only.

## Implementation acceptance R097-LANGUAGE-15

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Seal a complete source-tagged SDL-0 read with WHERE NOT FALSE and verify one unary child inside the completed AST. Construct the editor-diagnostic tree for WHERE NOT followed by SELECT: retain recovery only in diagnostics, with zero completed constructors or lowerings.

## End-to-end schedule R101-L02-1

[Implementation schedule L02](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l02) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#end-to-end-schedule-r101-l02-2) · [Step 3](../../../../../crates/languages/samueldb-sdl/src/formatter.contract.md#end-to-end-schedule-r101-l02-3). Documentary acceptance only; not executed.

L02 · Step 1 of 3. Under SDL 0.1 read, seal EOF-checked FROM items WHERE price = DEC "1.2300" SELECT label, id into inert syntax. Retain source generation, explicit typed literal token spelling and child positions. In the control omit the closing quote; lexical/diagnostic material may remain, but there is no completed AST and no ordinary statement handoff for that attempt.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For L02 compare completed SDL 0.1 read syntax with a manually enumerated tree: items source, price equality, exact typed Decimal lexeme DEC "1.2300", and ordered projection label then id, all tied to one source generation. The AST owner must retain one successful EOF seal and a separate control omitting the Decimal literal's closing quote; that control may report diagnostics, but any completed AST or ordinary statement handoff blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Start with the parser owner's completed role tree, exact edition and immutable source spans. Seal only after required children and EOF are proven; hand statement and lowering owners the ordered inert tree, without binder or execution authority. Editor recovery forest stays diagnostic-only; missing child or completion proof stops sealing rather than filling a default.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A same-edition parse with required children and proven EOF can seal an inert AST. Missing required syntax or an editor recovery branch may yield bounded diagnostics only, not a completed node or lowerable fragment. Retire incomplete private tree state under its parse grant; rebuild only from a complete fresh parse, never by promoting recovery placeholders to semantic values.

## Master clause reconciliation R119 M39-157

[Pinned master clause M39-157](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2664-L2664) · [Reconciliation register](../../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-157). Reviewed-partial; design only, runtime NotRun.

For query correctness the completed AST must prove the exact edition, immutable source evidence, ordered variant roles and full parse completion. An incomplete editor tree remains diagnostic-only even if its prefix looks executable; shape repair must never manufacture a missing expression or an authority-bearing node at the boundary.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

For an independently admitted SDL-0 frontend, the SDL AST owner must demonstrate complete EOF seal and source/edition-tagged roles, keeping recovered editor trees outside lowering. Any malformed or recovered tree that becomes a completed AST blocks language release. G1-V typed access is unchanged; keep native text admission disabled until syntax-only evidence is qualified.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build the inert tree from the SDL parser's completed child roles, exact spans and edition under the crate's existing error/resource seams. No query/catalog/type dependency may resolve names or upgrade editor recovery fragments into execution inputs. Without exact EOF or complete children, the AST boundary retains diagnostics only and transfers no completed tree.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under SDL-0 parse FROM items WHERE price = DEC "1.2300" SELECT label, id and capture one EOF-sealed inert tree with literal provenance. Remove the closing quote; recovery material may appear only in diagnostics, never lowering. Retain constructor counts and source extent/edition evidence, independently of editor rendering.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-003

**Sdl typed literal tree.**

- **Input and exact expected result:** Seal the selected read predicate id = INT "18446744073709551616" only as a complete syntactic tagged Integer node with recorded spelling and source. EOF evidence stays with the tree; there is no bound value or authority yet.
- **Scope, failure and reviewer evidence:** Missing closing quote produces no normal tree even if editor recovery records the digits. Review completed/recovered constructor counts and zero lowering on failure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L58: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L56: literal candidate | Review context |
| Security | L86: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R106 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L20: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E525FD828E4E501EBC64-7F3E86DD5E | 8 | requirement_group |
| TEST-E525FD828E4E501EBC64-822A5B4516 | 11 | evidence_group |
| TEST-E525FD828E4E501EBC64-88F5CC3D8B | 42 | evidence_group |
| TEST-E525FD828E4E501EBC64-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Input bounded parsed nodes and edition/source identity; output inert tree with explicit statement and clause variants, child order and source spans. Construct only after checking required roles are present; validation authority is not serialized into AST. Swapping operands of EXCEPT or endpoints of a directed edge changes shape even when visible names/types coincide. Missing child cannot be reconstructed from a reviewer-facing pretty print. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Make nodes bounded and immutable after parse; retain lexical identity needed for diagnostics or compatible formatting.; existing IDs REQ-E525FD828E4E501EBC64-7F3E86DD5E, TEST-E525FD828E4E501EBC64-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Build the inert tree from the SDL parser's completed child roles, exact spans and edition under the crate's existing error/resource seams. No query/catalog/type dependency may resolve names or upgrade editor recovery fragments into execution inputs. Without exact EOF or complete children, the AST boundary retains diagnostics only and transfers no completed tree.; existing IDs TEST-E525FD828E4E501EBC64-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: A same-edition parse with required children and proven EOF can seal an inert AST. Missing required syntax or an editor recovery branch may yield bounded diagnostics only, not a completed node or lowerable fragment. Retire incomplete private tree state under its parse grant; rebuild only from a complete fresh parse, never by promoting recovery placeholders to semantic values. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R132; L83: Under SDL-0 parse FROM items WHERE price = DEC "1.2300" SELECT label, id and capture one EOF-sealed inert tree with literal provenance. Remove the closing quote; recovery material may appear only in diagnostics, never lowering. Retain constructor counts and source extent/edition evidence, independently of editor rendering.; existing IDs TEST-E525FD828E4E501EBC64-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E525FD828E4E501EBC64-7F3E86DD5E, TEST-E525FD828E4E501EBC64-822A5B4516 and existing verification identifiers TEST-E525FD828E4E501EBC64-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Versioned syntax tree boundary carrying immutable source identity and separate editor recovery.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [mod.contract.md](../parser/mod.contract.md) · [432-r101-end-to-end-schedules-round-four.md](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

### Normative behaviour and paired acceptance

**REQ-E525FD828E4E501EBC64-R153-01.** MUST mark recovered/incomplete AST distinctly so its apparent node structure can never substitute for fully parsed syntax at lowering

**TEST-E525FD828E4E501EBC64-R153-01 (NotRun; verifies REQ-E525FD828E4E501EBC64-R153-01).** NotRun: recover missing closing brace around otherwise valid block and assert diagnostic tree cannot be lowered as complete

**REQ-E525FD828E4E501EBC64-R153-02.** MUST retain exact source span identity with immutable syntax nodes rather than allowing mutation to detach their source meaning

**TEST-E525FD828E4E501EBC64-R153-02 (NotRun; verifies REQ-E525FD828E4E501EBC64-R153-02).** NotRun: construct complete AST at source generation A, attempt reuse of a span against generation B with same length and assert rejected

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

Provide private bounded Lookup alternative under admitted K1; seal only after EOF.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](../parser/key_lookup.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-E525FD828E4E501EBC64-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-E525FD828E4E501EBC64-R194-01 (NotRun; verifies REQ-E525FD828E4E501EBC64-R194-01).** Malformed suffix discards private AST, never valid prefix.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

Select only existing statement syntax role for local private candidate; no wider neutral/public AST or added source role. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-E525FD828E4E501EBC64-R197-01.** AST module MUST not expose procedure candidate as callable plan.

**TEST-E525FD828E4E501EBC64-R197-01 (NotRun; verifies REQ-E525FD828E4E501EBC64-R197-01).** NotRun: local typed candidate retained only as inert private record; ordinary AST surface has no procedure execution constructor.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-E525FD828E4E501EBC64-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Frontend owns charged Parsed syntax, no metadata or result authority. Selected check and sdl0_checked_depth_resource_and_foreign_ledger passed.

**TEST-E525FD828E4E501EBC64-R219-01 (Pass; verifies REQ-E525FD828E4E501EBC64-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-E525FD828E4E501EBC64-R221-01.** Expose separate fixed ParsedK1 shape under K1 with shared AST ownership in existing statement file; existing SDL0 Parsed relation syntax remains independently selected.

**TEST-E525FD828E4E501EBC64-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-E525FD828E4E501EBC64-R236-01: This role MUST preserve selector-controlled module registration, no unconditional admission of other profiles. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-E525FD828E4E501EBC64-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-E525FD828E4E501EBC64-R237-01: This role MUST preserve conditional role registration and one source graph per selected cell; no extra ordinary or test target. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-E525FD828E4E501EBC64-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
