---
document_id: "SDB-DOC-7E4A3EFA5CE8A8F6EC4F"
title: "SDL versioning, sandbox, tooling and release sequence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 169
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/109-sdl-evolution-and-conformance"
contract_level: 3
design_path: "docs/implementation/109-sdl-evolution-and-conformance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7E4A3EFA5CE8A8F6EC4F-R167-01","REQ-7E4A3EFA5CE8A8F6EC4F-R169-01"]
test_ids: ["TEST-7E4A3EFA5CE8A8F6EC4F-R167-01","TEST-7E4A3EFA5CE8A8F6EC4F-R169-01"]
referenced_requirement_ids: []
prior_document_sha256: "0b79151e41a06dc3107bf1050a03fd174483e46e864c9234ca3c35ff4d1316a8"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0ff4f9d98061276c7c0c31572f8c1b6e9b95f62c48fac7e6b2f52f6ba3aeed26"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7E4A3EFA5CE8A8F6EC4F-R167-01","test":"TEST-7E4A3EFA5CE8A8F6EC4F-R167-01","status":"NotRun"},{"requirement":"REQ-7E4A3EFA5CE8A8F6EC4F-R169-01","test":"TEST-7E4A3EFA5CE8A8F6EC4F-R169-01","status":"NotRun"}]
---

# SDL versioning, sandbox, tooling and release sequence

**Revision 086:** [Optional SDL implementation handoff](417-r086-optional-profile-implementation-handoff.md#language) pins parser, binder and formatter responsibilities without activating dialects.

**Revision 079:** [Frozen SDL registry](../../crates/languages/samueldb-sdl/src/lib.contract.md) and inert profile-specific syntax contracts keep a single admitted compilation basis.

**Revision 047:** [Scoped design refinement](317-r047-query-wire-evolution.md); this takes precedence for its named first profiles only.

**Design only.** Native language adoption does not imply a shipped runtime. A language version is independent of storage format, wire revision, type registry, extension manifest, runtime, authorization policy and typed UIR implementation versions.

## Compatibility and qualification rules

Expose language/version/profile capabilities explicitly. Parse only requested admitted grammar version, with separately versioned syntax, semantic contexts and selected features. A parser upgrade cannot silently reinterpret stored definitions. Persist later registered definitions as immutable source + exact declared edition, dependency/type/numeric versions, semantic digest, validation record and required capabilities; rebind under catalog/authorization as required. Schema migration steps are explicit plans with validation, rollback/refusal and review; not executed by a formatter. Honor forward incompatibilities by typed refusal or explicitly negotiated fallback to a proven equivalent edition; never an automatic switch to a different language.

Safe Rust covers frontend, compiler, conformance and build/test/generated dependencies. Formal grammar and independent expected-result/negative tests qualify a documented subset, not all dialects. Emit redacted stable diagnostic code, bounded source span, phase and permitted explanation. Formatters must preserve behavior, comments when a qualified grammar later supports them, and exact literal identity; a formatter does not authorize, bind or execute. Offline language-server tooling must qualify schema access explicitly, avoid reading private rows, and not send queries as incidental completion. Build qualified IDE/SDK interfaces after stable grammar and diagnostics, not before.

## User-defined functions and procedures

Start after independent authority/extension qualification. Declare exact input/output types, determinism, effect class, semantic version, memory and fuel/resource contract, test vectors and explicit capabilities. Default pure function profile has no network, filesystem, clock, host entropy, database mutation or privilege side channels. Evaluate only on authorized values, yield typed trap or result, and stop on exhaustion with no hidden effects. A future procedure capable of proposing mutations routes through checked atomic transaction and policy ports; registry does not bypass coordinator. Reproducibility pins approved module digest and all effect inputs; lossy or nondeterministic operations must be explicit and separately qualified.

Reuse [portable function architecture](24-portable-data-functions.md) and [extension permissions](../../crates/samueldb-extension-api/src/permission.contract.md). A WebAssembly-like format can be considered with a qualified Safe Rust runtime and capability mediation; the [WebAssembly core validation spec](https://webassembly.github.io/spec/core/) describes module validity, not SamuelDB’s host sandbox proof. No promise to use unsafe, JIT, native FFI, or arbitrary host imports. No evaluator in SDL lexer or parser.

## Ordered milestones

| Phase | Deliverable | Exit evidence |
|---|---|---|
| 0 | Published architecture, grammar, version pin and feature descriptions | Reviewable grammar, explicit errors and Safe Rust boundaries |
| 1 | Exact numerical/type semantics and formal grammar | Canonical CV1 and type equivalence against independent vectors |
| 2 | Lexer, recoverable tooling parser, fail-closed execution AST | Bounded token/depth guards, no statement-prefix execution, deterministic spans |
| 3 | Shared binder and typed UIR | Safe explicit compatibility, unknown opcode/version refusal, profile/snapshot coherence |
| 4 | Query execution for SDL-0 | Exact result and authorization parity on embedded G1-V then separately D1C |
| 5 | SQL compatibility parity for overlapping capabilities | Independent SQL0/SQL-J1 results still pass; no SDL dependency introduced for SQL |
| 6 | Multi-model, temporal, schema and policy modules | Qualified external/type/effect contracts and standalone tests per module |
| 7 | Sandbox and procedures | Capability denial, fuel, trap, noninterference and atomicity checked independently |
| 8 | Distribution, streaming, federation | Explicit ordering/consistency/coverage and cross-node failure behavior |
| 9 | Formatter, language server, developer tooling, SDKs | Offline operation and behavior-preserving tooling; compatibility across client/server versions |
| 10 | Formal verification, independent conformance qualification | Publish exact supported subset/target; list failures and exclusions. Formal model is not filesystem/device proof. |

Recommended dependency order means Phase 5 validates SQL coexistence without delaying existing SQL design/implementation work. No foundational design decision presumes all ten phases ship together.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L19: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L11: Compatibility and qualification rules | Review section |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L13: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | L19: literal candidate | Review context |
| Behaviour | L23: Ordered milestones | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L19: literal candidate | Review context |
| Scalability | L15: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L1: SDL versioning, sandbox, tooling and release sequence | Review section |
| Observability | L15: literal candidate | Review context |
| Testing | L15: literal candidate | Review context |
| Acceptance criteria | L15: literal candidate | Review context |
| Traceability | L13: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Separate independent syntax qualification from exact overlap parity and host authority. Each language has own exact selected-module/graph evidence; neither proves the other nor activates Q0.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [110-sdl-reference-cases.md](110-sdl-reference-cases.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md).

**REQ-7E4A3EFA5CE8A8F6EC4F-R167-01.** Qualification MUST pin grammar version and adapter mapping distinct from storage, provider and runtime evidence.

**TEST-7E4A3EFA5CE8A8F6EC4F-R167-01 (NotRun; verifies REQ-7E4A3EFA5CE8A8F6EC4F-R167-01).** NotRun: Parser passes fixture but checked host adapter absent. Do not promote execution or sibling language profile.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Conformance now explicitly stages syntax, inert transport and authorized Q0 execution as three evidence classes. Exact lexical case and byte spans are SDL-specific, while parity applies only after both frontends and direct typed Q0 produce independently bound equivalent authorized requests at the same snapshot. Keep original profile versions unchanged.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [110-sdl-reference-cases.md](110-sdl-reference-cases.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md).

**REQ-7E4A3EFA5CE8A8F6EC4F-R169-01.** Independent tests MUST compare qualified exact projection order, types, truth/refusal phase and owner completion without treating syntactic match, schema shape or simple row equality as runtime evidence.

**TEST-7E4A3EFA5CE8A8F6EC4F-R169-01 (NotRun; verifies REQ-7E4A3EFA5CE8A8F6EC4F-R169-01).** NotRun: Two otherwise identical SDL requests bind relation labels to different scoped owners; inert syntax matches but owner binding refuses the foreign scope. Valid parser test alone leaves owner runtime qualification NotRun.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
