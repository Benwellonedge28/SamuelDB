---
document_id: "SDB-DOC-34B830CB920F9B6AFDD0"
title: "SamuelDB Language and the multi-language foundation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 169
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/105-sdl-foundation-and-workspace"
contract_level: 3
design_path: "docs/implementation/105-sdl-foundation-and-workspace.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-34B830CB920F9B6AFDD0-R168-01","REQ-34B830CB920F9B6AFDD0-R169-01"]
test_ids: ["TEST-34B830CB920F9B6AFDD0-R168-01","TEST-34B830CB920F9B6AFDD0-R169-01"]
referenced_requirement_ids: ["F83"]
prior_document_sha256: "52b3790cea5860d47620a4f8a6e31316ed2dd286fac7b9da2506abe3f91c3a07"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "284156fd13038a45893a900610fe6fea5f3f5802d9919537f43c8bc9feaf9c32"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-34B830CB920F9B6AFDD0-R168-01","test":"TEST-34B830CB920F9B6AFDD0-R168-01","status":"NotRun"},{"requirement":"REQ-34B830CB920F9B6AFDD0-R169-01","test":"TEST-34B830CB920F9B6AFDD0-R169-01","status":"NotRun"}]
---

# SamuelDB Language and the multi-language foundation

**Revision 023 proposal · feature F83 · design only.** SamuelDB Language (SDL) is the native declarative language, not a replacement for SQL or the typed Rust API. The native surface can grow beyond common SQL dialects, while all frontends remain consumers of the same catalog, exact types, policies, snapshots, planners and transaction authority. All language implementations in the SamuelDB workspace are Safe Rust. Neither the grammar nor an adapter imports or runs unqualified native code.

## Reconciled placement

The GitHub baseline [main at 7f3fa817](https://github.com/Benwellonedge28/SamuelDB/commit/7f3fa81720bb4f64adade9c1f4fef7de55958b6e) has the umbrella design, not implemented frontend sources. Revision 022 already plans SQL in `crates/samueldb-query/src/language/sql/`, model-specific syntax seams inside the query crate, and extension/runtime ports elsewhere. Preserve those paths. Introduce a **grouping directory**, `crates/languages/`, with two proposed Cargo members:

| Proposed crate | Owns | Allowed dependency direction |
|---|---|---|
| `samueldb-language-api` | Frontend input/version envelope, neutral *unbound* surface request vocabulary, spans and diagnostics. No executable plan, privileges or commits. | candidate direct internal edge: error |
| `samueldb-sdl` | SDL lexer, parser, AST, literal syntax and translation to neutral surface request. Formatter support is separate from execution. | language-api, error, resource |

The existing `samueldb-query` is the sole owner of authorized binding, the typed Universal IR (UIR), plan creation and query execution. It may adopt an optional dependency on language-api; **not** on the SDL parser. A host/app chooses a frontend explicitly and injects it or submits its surface request. Existing SQL can stay in place and normalize into the same internal binder, without runtime SDL dependency or changes to its approved dialect. Do not create independent grammar engines under every DQL/DDL/GQL module, duplicate the type system, spin up a second transaction path, or move all existing files just to rearrange a tree. [Exact paths and contracts](111-sdl-path-overlay.md) govern the two additions.

| Suggested directory concept | Revision 023 resolution |
|---|---|
| languages/core and intermediate-representation | language-api is neutral frontend input; typed UIR stays under query, where the authoritative binder already lives. |
| sdl/lexer, parser, AST, grammar, expressions and statements | Lexer/parser/AST are explicit SDL modules. Grammar is published in Markdown; expressions and statements are AST/parser forms, not a second executor. |
| semantics, type-system, compiler, interpreter | SDL lowering is syntax/normalization only. Binding uses query/types/numeric/catalog. Query compiles and runs typed plans. No independent SDL storage engine or interpreter for database effects. |
| functions, procedures, modules, standard-library | Future version-scoped catalog declarations and qualified extension host; pure built-ins use shared contracts, not parser eval. |
| sql, graphql, sparql, cypher and compatibility | SQL stays in existing query paths. External adapters are distinct profiles, staged only when their semantic mappings and tests qualify. No empty crates for placeholders. |
| diagnostics, formatter, language-server, tooling, conformance | Typed bounded diagnostics now, formatter proposed as tooling; language server and adapter suites are milestones, not implicit Cargo members. Keep correctness evidence in existing test areas. |

## Flow and invariant

**SDL / SQL / adapter / Rust API → their own validation and an unbound operation request → shared identity/policy and catalog binder → sealed typed UIR → planner or authorized command router → execution / transaction / CDC / distributed ports.** DDL, policy changes, migrations and subscription requests use their owning command ports rather than being forced into a relational operator. Model plans consume the same exact values and snapshots. A parser’s output cannot authorize execution, negotiate a weaker profile, publish a mutation, or change comparator semantics. No dependency on Vimbai or a hosted service.

Read [SDL-0 grammar](106-sdl0-grammar-and-type-rules.md), [typed UIR](107-sdl-universal-ir-and-authority.md), [full capability and adapter plan](108-sdl-capabilities-and-adapters.md), [evolution and conformance](109-sdl-evolution-and-conformance.md) and [acceptance vectors](110-sdl-reference-cases.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L27: literal candidate | Review context |
| Ownership | L14: literal candidate | Review context |
| Does not own | L27: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L25: Flow and invariant | Review section |
| Dependencies | L14: literal candidate | Review context |
| Data model | L14: literal candidate | Review context |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | L27: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L14: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L27: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L29: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

First-read SDL is a separate syntax/inert lowering cell beside, not compiled into, initial G1-V-Q0. Preserve existing dependency graph direction: SDL→language-api/error/resource ceiling; no SDL→Query/Core/Transaction, no Query→SDL; external future host composition independently reviewed. No change to full workspace roadmap.

Controlling design references: [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [108-sdl-capabilities-and-adapters.md](108-sdl-capabilities-and-adapters.md).

**REQ-34B830CB920F9B6AFDD0-R168-01.** A first-source plan MUST avoid a new package or graph edge, and hold activation if inert neutral carrier and exact host ownership cannot be verified.

**TEST-34B830CB920F9B6AFDD0-R168-01 (NotRun; verifies REQ-34B830CB920F9B6AFDD0-R168-01).** NotRun: Review manifest with no direct SDL→Query edge and attempt to add it to solve slot binding. Refuse; binder belongs to explicitly reviewed host/shared owner, not parser.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

SDL-Q0 is a separately requested local read using existing SDL-0 edition 0.1, not the complete SDL-0 feature set. Host uses the original admitted Q0 borrowed read and explicitly authorized typed relation, invokes the named existing inert SDL frontend under bounded work and forwards the returned neutral request by its inferred public type. Typed args go from host to Query, never through language-api. Query checks exact edition/structure/scope and alone lowers/query-executes. Neutral packet is not an authorization, owner snapshot or relaunchable command. No SQL frontends or fallback; full SDL remains unchanged.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md).

**REQ-34B830CB920F9B6AFDD0-R169-01.** Host MUST compose only the explicit qualified SDL path with the same original borrowed Q0 read and single authorized relation scope, without coupling frontend and execution packages.

**TEST-34B830CB920F9B6AFDD0-R169-01 (NotRun; verifies REQ-34B830CB920F9B6AFDD0-R169-01).** NotRun: pass syntactically valid inert SDL under a wrong host read/scope; no scanner. Only the separately qualified equivalent executes one Q0 attempt.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
