---
document_id: "SDB-DOC-68555148D57D9DF79BD5"
title: "Contract: crates/languages/samueldb-sdl/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/lib.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/lib.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/lib.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-68555148D57D9DF79BD5-51038F76EB","REQ-68555148D57D9DF79BD5-R153-01","REQ-68555148D57D9DF79BD5-R153-02","REQ-68555148D57D9DF79BD5-R168-01","REQ-68555148D57D9DF79BD5-R169-01","REQ-68555148D57D9DF79BD5-R194-01","REQ-68555148D57D9DF79BD5-R197-01","REQ-68555148D57D9DF79BD5-R219-01","REQ-68555148D57D9DF79BD5-R221-01","REQ-68555148D57D9DF79BD5-R236-01","REQ-68555148D57D9DF79BD5-R237-01"]
test_ids: ["TEST-68555148D57D9DF79BD5-0021C35443","TEST-68555148D57D9DF79BD5-25F34F3EB6","TEST-68555148D57D9DF79BD5-78BE544D20","TEST-68555148D57D9DF79BD5-R153-01","TEST-68555148D57D9DF79BD5-R153-02","TEST-68555148D57D9DF79BD5-R168-01","TEST-68555148D57D9DF79BD5-R169-01","TEST-68555148D57D9DF79BD5-R194-01","TEST-68555148D57D9DF79BD5-R197-01","TEST-68555148D57D9DF79BD5-R219-01","TEST-68555148D57D9DF79BD5-R221-01","TEST-68555148D57D9DF79BD5-R236-01","TEST-68555148D57D9DF79BD5-R237-01"]
referenced_requirement_ids: ["P059"]
prior_document_sha256: "4d298a953b3cc56961e48bc4a70a79110ca56108f240954f077e22060607fe5a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f4c0e2372850ebd4d830b2e14552bbfa3c6ac6604614ccffe8b63db6fd9c07d9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-68555148D57D9DF79BD5-51038F76EB","TEST-68555148D57D9DF79BD5-0021C35443"],"dependency":["TEST-68555148D57D9DF79BD5-78BE544D20"],"verification":["TEST-68555148D57D9DF79BD5-78BE544D20"]}}
paired_requirement_tests: [{"requirement":"REQ-68555148D57D9DF79BD5-R153-01","test":"TEST-68555148D57D9DF79BD5-R153-01","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R153-02","test":"TEST-68555148D57D9DF79BD5-R153-02","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R168-01","test":"TEST-68555148D57D9DF79BD5-R168-01","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R169-01","test":"TEST-68555148D57D9DF79BD5-R169-01","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R194-01","test":"TEST-68555148D57D9DF79BD5-R194-01","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R197-01","test":"TEST-68555148D57D9DF79BD5-R197-01","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R219-01","test":"TEST-68555148D57D9DF79BD5-R219-01","status":"Pass"},{"requirement":"REQ-68555148D57D9DF79BD5-R221-01","test":"TEST-68555148D57D9DF79BD5-R221-01","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R236-01","test":"TEST-68555148D57D9DF79BD5-R236-01","status":"NotRun"},{"requirement":"REQ-68555148D57D9DF79BD5-R237-01","test":"TEST-68555148D57D9DF79BD5-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/lib.rs

**Revision 044 P059:** [Candidate refinement](../../../../docs/implementation/259-p059-readonly-language-server.md). Existing authority remains controlling.

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
SDL frontend façade.

## Behavior and authority
Expose the explicitly negotiated SDL edition and parser adapter; no type engine, provider, I/O or execution dependency.

## Acceptance
Old edition unsupported and disabled capability do not select SQL.

## Explicit SDL registry and inert syntax (R079)

Freeze admitted grammar/lowering registry per compilation. Changing registry A→B cannot yield mixed parser/lowerer result. Disabled profile blocks fresh compilations, and an existing inert AST still requires current execution admission.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input explicit edition/profile selection, immutable UTF-8 source and bounded diagnostic/parse grant; output a plan candidate carrying all three identities, or scoped frontend failure. Select one frontend and registry snapshot first, then lex and parse to exact EOF; no plan may be promoted from parser success alone. Run identical bytes against enabled SDL-G1 and disabled SDL-G1: the second dispatches no graph bind even if another parser could recognize fragments.

## Paired interface R093 · Q04

[Integration rule Q04](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q04) · [Counterpart](../../../../crates/samueldb-query/src/language/mod.contract.md).

Q04 producer for host's query language route. Register a frozen SDL dialect/profile shape and expose inert parser/lowering capability as an injected port, without a catalog handle. Fixture: two apps can share qualified parser contract while selecting disjoint allowed features; disabled SDL-W1 syntax cannot enable itself by requesting its feature token.

## Implementation acceptance R097-LANGUAGE-19

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Select SDL-MEDIA1 and parse READ MEDIA $asset AT REVISION $rev RETURN METADATA; assert one inert candidate carries declared edition/profile, original source and request roles, and zero provider calls. Use the same bytes in an otherwise identical host registry without SDL-MEDIA1: assert no candidate, no alternate frontend and no media binding.

## End-to-end schedule R102-L01-2

[Implementation schedule L01](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l01) · [Step 1](../../../../crates/languages/samueldb-language-api/src/lib.contract.md#end-to-end-schedule-r102-l01-1) · [Step 3](../../../../crates/samueldb-query/src/language/mod.contract.md#end-to-end-schedule-r102-l01-3). Documentary acceptance only; not executed.

L01 · Step 2 of 3. Submit identical bytes FROM SERIES sensor TIME observed RANGE [$lo,$hi) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS under A and B. B produces one inert selected-profile candidate after EOF; A refuses without trying another SDL grammar or SQL. Record selected registry identities, dispatched grammar counts and zero catalog/provider access in both runs.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use the same exact series source in both frozen SDL 0.1 registries and a host-owned route matrix: A without TS1 yields no candidate; B with TS1 dispatches one grammar and yields one inert candidate. The SDL owner must attach grammar counts, candidate edition and provider counters. Any SQL trial, alternative SDL grammar or catalog/provider access on either syntax path is blocking.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Receive the host composition owner's frozen explicit SDL edition/profile admission and a scoped immutable source before choosing a scanner or parser. Run only that selected frontend, then give query's language dispatcher an inert candidate carrying edition/profile and source identity. Missing registration or unsupported edition stops dispatch; parser success itself never opens a binder or provider.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Under host registry B admitting TS1, matching source bytes can produce one inert candidate after EOF; the same bytes under registry A without TS1 yield unsupported with no alternate SDL or SQL dispatch. Discard parse work without a provider handle or hidden catalogue disclosure. Retry only under a fresh explicit registered host selection, not a feature claimed by query text.

## Master clause reconciliation R117 M15-037

[Pinned master clause M15-037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L866-L866) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-037). Reviewed-partial; design only, runtime NotRun.

To satisfy the frontend portion of deterministic execution, freeze chosen SDL edition, enabled profile snapshot and immutable source before dispatch. Equal inputs with the same qualified grant must not depend on parser trial order, provider discovery or machine state; a disabled capability keeps its refusal rather than selecting another grammar.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Require the SDL owner and host composition to show frozen exact edition/profile routing, complete EOF and inert transfer into the shared binder before offering any native route. Unsupported profile dispatch or SQL fallback after SDL refusal blocks its release. SDL registration is not part of G1-V by default; retain explicit disabled capability until the actual selected route's evidence exists.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The SDL façade's direct crate allowlist is language-api, error and resource. Expose the inert frontend through the selected host route; do not import query or SQL to try alternate grammars or acquire catalogue handles. Absent qualified edition/shape stops frontend handoff; query binding and scope remain independent on the consuming side.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Feed identical valid series syntax through host registry A without TS1 and B with separately registered TS1. The former cannot trial SQL or SDL-0, and the latter produces one inert profile/edition/source-tagged request. Retain frozen registry/dispatch evidence and verify zero query-provider access during frontend work.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Scope | Review section |
| Ownership | L10: Behavior and authority | Review section |
| Does not own | L10: Behavior and authority | Review section |
| Requirements | L10: Behavior and authority | Review section |
| Invariants | L54: literal candidate | Review context |
| Dependencies | L50: Build prerequisites and handoff R109 | Review section |
| Data model | L11: literal candidate | Review context |
| Interfaces | L20: Implementation handoff R086 | Review section |
| Behaviour | L10: Behavior and authority | Review section |
| Integration | L20: Implementation handoff R086 | Review section |
| Concurrency | L24: literal candidate | Review context |
| Scalability | L24: literal candidate | Review context |
| Determinism | L66: literal candidate | Review context |
| Resource safety | L58: literal candidate | Review context |
| Security | L78: literal candidate | Review context |
| Errors | L56: Failure decisions R113 | Review section |
| Recovery | L56: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L68: Release qualification relevance R123 | Review section |
| Observability | L44: Implementation sign-off evidence R105 | Review section |
| Testing | L13: Acceptance | Review section |
| Acceptance criteria | L13: Acceptance | Review section |
| Traceability | L22: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-68555148D57D9DF79BD5-51038F76EB | 10 | requirement_group |
| TEST-68555148D57D9DF79BD5-0021C35443 | 13 | evidence_group |
| TEST-68555148D57D9DF79BD5-25F34F3EB6 | 44 | evidence_group |
| TEST-68555148D57D9DF79BD5-78BE544D20 | 80 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L21–26, Implementation handoff R086; L25: Input explicit edition/profile selection, immutable UTF-8 source and bounded diagnostic/parse grant; output a plan candidate carrying all three identities, or scoped frontend failure. Select one frontend and registry snapshot first, then lex and parse to exact EOF; no plan may be promoted from parser success alone. Run identical bytes against enabled SDL-G1 and disabled SDL-G1: the second dispatches no graph bind even if another parser could recognize fragments. | Review applicability and completeness |
| Required behaviour | L11–13, Behavior and authority; L12: Expose the explicitly negotiated SDL edition and parser adapter; no type engine, provider, I/O or execution dependency.; existing IDs REQ-68555148D57D9DF79BD5-51038F76EB, TEST-68555148D57D9DF79BD5-0021C35443 | Review applicability and completeness |
| Ownership/dependency | L75–80, Dependency and authority boundary R127; L79: The SDL façade's direct crate allowlist is language-api, error and resource. Expose the inert frontend through the selected host route; do not import query or SQL to try alternate grammars or acquire catalogue handles. Absent qualified edition/shape stops frontend handoff; query binding and scope remain independent on the consuming side.; existing IDs TEST-68555148D57D9DF79BD5-78BE544D20 | Review applicability and completeness |
| Failure/recovery | L57–62, Failure decisions R113; L61: Under host registry B admitting TS1, matching source bytes can produce one inert candidate after EOF; the same bytes under registry A without TS1 yield unsupported with no alternate SDL or SQL dispatch. Discard parse work without a provider handle or hidden catalogue disclosure. Retry only under a fresh explicit registered host selection, not a feature claimed by query text. | Review applicability and completeness |
| Acceptance evidence | L81–87, Implementation evidence packet R132; L85: Feed identical valid series syntax through host registry A without TS1 and B with separately registered TS1. The former cannot trial SQL or SDL-0, and the latter produces one inert profile/edition/source-tagged request. Retain frozen registry/dispatch evidence and verify zero query-provider access during frontend work.; existing IDs TEST-68555148D57D9DF79BD5-78BE544D20 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-68555148D57D9DF79BD5-51038F76EB, TEST-68555148D57D9DF79BD5-0021C35443 and existing verification identifiers TEST-68555148D57D9DF79BD5-78BE544D20 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL public frontend façade and optional read-only tooling, not binder or database.

Controlling and related design paths: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [259-p059-readonly-language-server.md](../../../../docs/implementation/259-p059-readonly-language-server.md) · [mod.contract.md](../../../samueldb-query/src/language/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-68555148D57D9DF79BD5-R153-01.** MUST expose only admitted syntax/lowering and diagnostics under qualified grammar, without re-exporting bound plan or engine authority

**TEST-68555148D57D9DF79BD5-R153-01 (NotRun; verifies REQ-68555148D57D9DF79BD5-R153-01).** NotRun: attempt importing transaction admission handle from public SDL API in a boundary compilation test and assert unavailable

**REQ-68555148D57D9DF79BD5-R153-02.** MUST keep read-only language tooling separate from execution, so formatting or diagnostics cannot issue commands

**TEST-68555148D57D9DF79BD5-R153-02 (NotRun; verifies REQ-68555148D57D9DF79BD5-R153-02).** NotRun: send a write-like statement to tooling for diagnostics and assert zero mutation dispatch callbacks

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Opt-in one explicitly selected SDL0 grammar and edition registry per parse. Candidate present request shape is inert, no executing plan; optional syntax modules and formatter are not in this closure. Central check for externally requested subset checks registry before lexer.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [108-sdl-capabilities-and-adapters.md](../../../../docs/implementation/108-sdl-capabilities-and-adapters.md).

**REQ-68555148D57D9DF79BD5-R168-01.** SDL library MUST either return one complete inert candidate for requested explicit grammar or a non-executing refusal; no fallback or dynamic parser registration.

**TEST-68555148D57D9DF79BD5-R168-01 (NotRun; verifies REQ-68555148D57D9DF79BD5-R168-01).** NotRun: Provide SDL-G1 request and valid SDL0-looking bytes while only SDL0 planned selector eligible; refuse before lexer dispatch, no alternate grammar.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Scope first reference bridge to nine existing SDL paths only: lib, ast/mod, ast/statement, lexer/mod, lexer/scanner, parser/mod, parser/expression, parser/statement, lowering. Formatter, write AST/lowering and every specialized parser are deliberately absent, not unimplemented stubs to pull into the cell. Existing broader registry remains independent and no design is activated.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [109-sdl-evolution-and-conformance.md](../../../../docs/implementation/109-sdl-evolution-and-conformance.md).

**REQ-68555148D57D9DF79BD5-R169-01.** Selected SDL crate source closure MUST fail unavailable grammar before a different lexer/parser/provider is tried and keep nonselected source surfaces unreachable.

**TEST-68555148D57D9DF79BD5-R169-01 (NotRun; verifies REQ-68555148D57D9DF79BD5-R169-01).** NotRun: Select narrow profile and submit graph READ or write request; unsupported and no declaration/callback into graph/write modules. Validate named nine paths, not generic all-features collection.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Select inert K1 parse/lower entry explicitly; shared source roles do not enable formatter or other frontend capability.

Controlling design references: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](parser/key_lookup.contract.md) · [lookup.contract.md](../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-68555148D57D9DF79BD5-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-68555148D57D9DF79BD5-R194-01 (NotRun; verifies REQ-68555148D57D9DF79BD5-R194-01).** FROM under K1-only entry unavailable without fallback; no provider access.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

Expose private parser-only entry inside selected unit profile; no public procedure reexport or language registration. Existing approved façade unchanged. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-68555148D57D9DF79BD5-R197-01.** SDL root MUST keep private ProcedureFixtureSyntax inaccessible from ordinary public façade.

**TEST-68555148D57D9DF79BD5-R197-01 (NotRun; verifies REQ-68555148D57D9DF79BD5-R197-01).** NotRun: selected private unit test invokes grammar; public import of ProcedureFixtureSyntax absent in all ordinary profile surfaces.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-68555148D57D9DF79BD5-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. One explicit default-off sdl0-q0 frontend facade; no other frontend route. sdl0_refuses_malformed_and_broader_without_lowering and selected/off builds passed.

**TEST-68555148D57D9DF79BD5-R219-01 (Pass; verifies REQ-68555148D57D9DF79BD5-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-68555148D57D9DF79BD5-R221-01.** Expose parse_sdl_k1 and ParsedK1 only under explicit sdl-k1-local. Shared scanner/parser/AST roles remain separate from SDL0 relation parsing; no execution or typed owner authority.

**TEST-68555148D57D9DF79BD5-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-68555148D57D9DF79BD5-R236-01: This role MUST preserve one selected profile public surface, compile-time exclusion of mixed selectors, no runtime, typed binding, model, storage or authority. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-68555148D57D9DF79BD5-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-68555148D57D9DF79BD5-R237-01: This role MUST preserve selected inert grammar exports and mutual-exclusion checks; PROC0 remains private and no lowering module in that selected cell. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-68555148D57D9DF79BD5-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
