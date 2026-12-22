---
document_id: "SDB-DOC-E56148A65B7F41CDEC87"
title: "SDL workspace and file overlay"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/111-sdl-path-overlay"
contract_level: 3
design_path: "docs/implementation/111-sdl-path-overlay.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F84"]
prior_document_sha256: "c91ac2c842073fbd0a523acf30f5fc93be1369ea7ac51c7345d0835727dcc3b7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ce5badad6ef28215a694f544dc0a82f4e9b3e238c3d709418ca53e0b990750a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL workspace and file overlay

**Revision 034 extension:** ten additional proposed Safe Rust file pairs support model media, ingestion, SDL and typed reads; see [F84 overlay](158-multimodal-fixtures-and-paths.md). No new crate.

**Revision 033 extension:** three planned tensor request/parser/executor paths and siblings are in the [tensor file plan](152-sdl-tensor1-fixtures-and-paths.md). No new crate.

**Revision 032 extension:** [SDL-SP1 path plan](148-sdl-sp1-fixtures-and-paths.md) adds three proposed Safe Rust source/contract pairs with no new crate.

**Revision 031 extension:** three paired files are proposed in the [time-series path plan](144-sdl-ts1-fixtures-and-paths.md). No new crate.

**Revision 030 extension:** [document/KV planned paths](140-sdl-document-kv-fixtures-and-paths.md) adds four proposal pairs without a new crate or provider dependency.

**Revision 029 extension:** three proposed vector request/parser/executor paths are in [SDL-V1 planned files](135-sdl-v1-fixtures-and-paths.md). No new crate.

**Revision 028 extension:** four CDC/stream/test source and companion proposals are in [the STREAM2 plan](131-stream2-fixtures-and-paths.md). No new crate.

**Revision 027 extension:** three subscription source/contract pairs are listed in the [SDL-STREAM1 path plan](127-sdl-stream1-fixtures-and-paths.md). No new crate or change in CDC ownership.

**Revision 026 extension:** three more proposed file contracts for SDL-G1 are in the [graph path section](123-sdl-g1-fixtures-and-paths.md). No additional crate.

**Revision 025 extension:** [SDL-T1 file plan](119-sdl-t1-fixtures-and-paths.md) adds three proposed Safe Rust file contracts; query consumes a sealed injected view, not backup implementation.

**Revision 024 extension:** four more proposed SDL-W1 source/contract pairs are listed under [the write-profile file plan](115-sdl-w1-acceptance-and-paths.md); neither original crate changes ownership.

**Revision 023 proposal.** These are planned workspace entries, not files committed to GitHub and not actual compiled Cargo members. All existing SQL paths remain. Both crates are physically grouped under `crates/languages/`; group directory holds no build authority. Only the listed paths are added; later adapters, language-server and qualified procedure runtime remain milestones rather than speculative empty members.

The allowed new edges are SDL → language-api/error/resource, language-api → error, and optionally workflow/query assembly → language-api when the shared port is adopted. As separately reviewed, a host app or SDK adapter may depend on the SDL frontend from above; the existing query/core/transaction/storage implementation must not depend on SDL. The [Safe Rust rules](52-safe-rust-and-contract-governance.md) and per-file companion convention apply to every addition including tests. Keep explicit feature markers separate from manifest/planned source presence. Use the [architecture tree](../ARCHITECTURE.md) as the navigable full inventory.

| Proposed path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/Cargo.toml` | samueldb-language-api | Planned Cargo manifest; no implicit workspace activation. |
| `crates/languages/samueldb-sdl/Cargo.toml` | samueldb-sdl | Planned Cargo manifest; no implicit workspace activation. |
| `crates/languages/samueldb-language-api/src/lib.rs` | language-api | Neutral façade. [Sibling contract](../../crates/languages/samueldb-language-api/src/lib.contract.md). |
| `crates/languages/samueldb-language-api/src/request.rs` | language-api | Version and profile envelope. [Sibling contract](../../crates/languages/samueldb-language-api/src/request.contract.md). |
| `crates/languages/samueldb-language-api/src/frontend.rs` | language-api | Frontend parse/lower port. [Sibling contract](../../crates/languages/samueldb-language-api/src/frontend.contract.md). |
| `crates/languages/samueldb-language-api/src/diagnostics.rs` | language-api | Bounded syntax and mapping diagnostics. [Sibling contract](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md). |
| `crates/languages/samueldb-language-api/src/surface/mod.rs` | language-api | Neutral unbound operation shape. [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md). |
| `crates/languages/samueldb-language-api/src/surface/expression.rs` | language-api | Unbound predicate and literal vocabulary. [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md). |
| `crates/languages/samueldb-sdl/src/lib.rs` | sdl | SDL frontend façade. [Sibling contract](../../crates/languages/samueldb-sdl/src/lib.contract.md). |
| `crates/languages/samueldb-sdl/src/lexer/mod.rs` | sdl | Lexer profile selection. [Sibling contract](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md). |
| `crates/languages/samueldb-sdl/src/lexer/scanner.rs` | sdl | Bounded token scanner. [Sibling contract](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md). |
| `crates/languages/samueldb-sdl/src/parser/mod.rs` | sdl | Parser entry and bounded limits. [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md). |
| `crates/languages/samueldb-sdl/src/parser/statement.rs` | sdl | SDL-0 read grammar. [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md). |
| `crates/languages/samueldb-sdl/src/parser/expression.rs` | sdl | Predicate precedence and literal spans. [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md). |
| `crates/languages/samueldb-sdl/src/ast/mod.rs` | sdl | Versioned syntax tree boundary. [Sibling contract](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md). |
| `crates/languages/samueldb-sdl/src/ast/statement.rs` | sdl | SDL-0 statement AST nodes. [Sibling contract](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md). |
| `crates/languages/samueldb-sdl/src/lowering.rs` | sdl | SDL syntax to unbound surface request. [Sibling contract](../../crates/languages/samueldb-sdl/src/lowering.contract.md). |
| `crates/languages/samueldb-sdl/src/formatter.rs` | sdl | Future grammar-preserving formatter seam. [Sibling contract](../../crates/languages/samueldb-sdl/src/formatter.contract.md). |
| `tests/integration/sdl_conformance.rs` | testkit | Cross-frontend conformance. [Sibling contract](../../tests/integration/sdl_conformance.contract.md). |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L27: literal candidate | Review context |
| Requirements | L27: literal candidate | Review context |
| Invariants | L27: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L27: literal candidate | Review context |
| Behaviour | L27: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L27: literal candidate | Review context |
| Security | L27: literal candidate | Review context |
| Errors | L27: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L27: literal candidate | Review context |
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
