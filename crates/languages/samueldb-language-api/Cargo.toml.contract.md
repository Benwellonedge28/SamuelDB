---
document_id: "SDB-DOC-0885F6BCF5B33BB85582"
title: "Build contract: crates/languages/samueldb-language-api/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/Cargo.toml"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/Cargo.toml.contract.md"
implementation_path: "crates/languages/samueldb-language-api/Cargo.toml"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: ["error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-0885F6BCF5B33BB85582-074848E0F6","REQ-0885F6BCF5B33BB85582-2649C12C29","REQ-0885F6BCF5B33BB85582-39988937F7","REQ-0885F6BCF5B33BB85582-BBFC16FDE3","REQ-0885F6BCF5B33BB85582-8BDBFFB283","REQ-0885F6BCF5B33BB85582-5831A23246","REQ-0885F6BCF5B33BB85582-FA19F47C71","REQ-0885F6BCF5B33BB85582-R153-01","REQ-0885F6BCF5B33BB85582-R153-02","REQ-0885F6BCF5B33BB85582-R168-01","REQ-0885F6BCF5B33BB85582-R169-01","REQ-0885F6BCF5B33BB85582-R194-01","REQ-0885F6BCF5B33BB85582-R195-01","REQ-0885F6BCF5B33BB85582-R219-01","REQ-0885F6BCF5B33BB85582-R221-01","REQ-0885F6BCF5B33BB85582-R236-01","REQ-0885F6BCF5B33BB85582-R237-01"]
test_ids: ["TEST-0885F6BCF5B33BB85582-9A8163E88B","TEST-0885F6BCF5B33BB85582-R153-01","TEST-0885F6BCF5B33BB85582-R153-02","TEST-0885F6BCF5B33BB85582-R168-01","TEST-0885F6BCF5B33BB85582-R169-01","TEST-0885F6BCF5B33BB85582-R194-01","TEST-0885F6BCF5B33BB85582-R195-01","TEST-0885F6BCF5B33BB85582-R219-01","TEST-0885F6BCF5B33BB85582-R221-01","TEST-0885F6BCF5B33BB85582-R236-01","TEST-0885F6BCF5B33BB85582-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "167844863b37a328ec0427f57f610a7ece4dc6a293077ff46d6479bf3ff2dd7d"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e3ea366279c159383024f98d51e966f9f97a6bdff40e5475eb713d5ef4849e55"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-0885F6BCF5B33BB85582-074848E0F6","REQ-0885F6BCF5B33BB85582-2649C12C29"],"requirements":["REQ-0885F6BCF5B33BB85582-39988937F7","REQ-0885F6BCF5B33BB85582-BBFC16FDE3"],"dependency":["REQ-0885F6BCF5B33BB85582-074848E0F6","REQ-0885F6BCF5B33BB85582-2649C12C29"],"failure":["REQ-0885F6BCF5B33BB85582-5831A23246","REQ-0885F6BCF5B33BB85582-FA19F47C71"],"verification":["TEST-0885F6BCF5B33BB85582-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-0885F6BCF5B33BB85582-R153-01","test":"TEST-0885F6BCF5B33BB85582-R153-01","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R153-02","test":"TEST-0885F6BCF5B33BB85582-R153-02","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R168-01","test":"TEST-0885F6BCF5B33BB85582-R168-01","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R169-01","test":"TEST-0885F6BCF5B33BB85582-R169-01","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R194-01","test":"TEST-0885F6BCF5B33BB85582-R194-01","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R195-01","test":"TEST-0885F6BCF5B33BB85582-R195-01","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R219-01","test":"TEST-0885F6BCF5B33BB85582-R219-01","status":"Pass"},{"requirement":"REQ-0885F6BCF5B33BB85582-R221-01","test":"TEST-0885F6BCF5B33BB85582-R221-01","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R236-01","test":"TEST-0885F6BCF5B33BB85582-R236-01","status":"NotRun"},{"requirement":"REQ-0885F6BCF5B33BB85582-R237-01","test":"TEST-0885F6BCF5B33BB85582-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/languages/samueldb-language-api/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-language-api`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../../docs/implementation/crates/language-api.md) governs implementation. The planned crate role is: Represent unbound versioned frontend requests and bounded diagnostic spans; no binder or execution.

Public boundary: Neutral request and diagnostics port.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-query` or transfer that owner’s authority into `samueldb-language-api`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed language-api activation record + pinned workspace policy
   ↓
crates/languages/samueldb-language-api/Cargo.toml
   ↓
locked resolved package units + language-api crate root
```

[Activation policy](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-language-api`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-language-api` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-LANGUAGE-API-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-LANGUAGE-API-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-LANGUAGE-API-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Represent unbound versioned frontend requests and bounded diagnostic spans; no binder or execution. All runtime and Cargo execution remain NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L7: Does not own | Review section |
| Requirements | L11: Invariants | Review section |
| Invariants | L11: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L51: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L9: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0885F6BCF5B33BB85582-074848E0F6 | 1 | requirement_group |
| REQ-0885F6BCF5B33BB85582-2649C12C29 | 7 | requirement_group |
| REQ-0885F6BCF5B33BB85582-39988937F7 | 11 | requirement_group |
| REQ-0885F6BCF5B33BB85582-BBFC16FDE3 | 17 | requirement_group |
| REQ-0885F6BCF5B33BB85582-8BDBFFB283 | 37 | requirement_group |
| REQ-0885F6BCF5B33BB85582-5831A23246 | 41 | requirement_group |
| REQ-0885F6BCF5B33BB85582-FA19F47C71 | 45 | requirement_group |
| TEST-0885F6BCF5B33BB85582-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/languages/samueldb-language-api/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-language-api`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../../docs/implementation/crates/language-api.md) governs implementation. The planned crate role is: Represent unbound versioned frontend requests and bounded diagnostic  […]; existing IDs REQ-0885F6BCF5B33BB85582-074848E0F6, REQ-0885F6BCF5B33BB85582-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-error`.; existing IDs REQ-0885F6BCF5B33BB85582-39988937F7, REQ-0885F6BCF5B33BB85582-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/languages/samueldb-language-api/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-language-api`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../../docs/implementation/crates/language-api.md) governs implementation. The planned crate role is: Represent unbound versioned frontend requests and bounded diagnostic  […]; existing IDs REQ-0885F6BCF5B33BB85582-074848E0F6, REQ-0885F6BCF5B33BB85582-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-language-api` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-0885F6BCF5B33BB85582-5831A23246, REQ-0885F6BCF5B33BB85582-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-LANGUAGE-API-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-LANGUAGE-API-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-LANGUAGE-API-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating […]; existing IDs TEST-0885F6BCF5B33BB85582-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0885F6BCF5B33BB85582-39988937F7, REQ-0885F6BCF5B33BB85582-BBFC16FDE3 and existing verification identifiers TEST-0885F6BCF5B33BB85582-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned Cargo package and activation edges under the language-api owner ceiling.

Controlling and related design paths: [language-api.md](../../../docs/implementation/crates/language-api.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-0885F6BCF5B33BB85582-R153-01.** MUST enforce the sole candidate direct internal edge to error, with kind, target and selected feature review before activation

**TEST-0885F6BCF5B33BB85582-R153-01 (NotRun; verifies REQ-0885F6BCF5B33BB85582-R153-01).** NotRun: introduce a query dependency only in dev selection and require refusal of that selected target

**REQ-0885F6BCF5B33BB85582-R153-02.** MUST prevent target feature selection from exporting an engine or dialect-specific dependency through the neutral library root

**TEST-0885F6BCF5B33BB85582-R153-02 (NotRun; verifies REQ-0885F6BCF5B33BB85582-R153-02).** NotRun: resolve a minimal API feature configuration with an attempted SDL edge and verify graph admission fails

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed optional frontend-neutral handoff over existing typed Q0 only. No new language, provider, format or dependency allowance, no default build or runtime activation; existing dialect semantics remain distinct.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [111-sdl-path-overlay.md](../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [Cargo.toml.contract.md](../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-query/Cargo.toml.contract.md).

**REQ-0885F6BCF5B33BB85582-R168-01.** Manifest qualification MUST retain language-api to error as its sole candidate direct edge; optional existing SDL-neutral and Query-neutral assembly edges require reviewed target/feature/kind. SQL-only local normalization and typed-Q0-only cells MUST NOT require either language crate.

**TEST-0885F6BCF5B33BB85582-R168-01 (NotRun; verifies REQ-0885F6BCF5B33BB85582-R168-01).** NotRun: Compare three isolated proposed graphs: typed-only and SQL-only exclude both language crates; SDL-neutral permits only its predeclared selected edges, and Query to SDL or language-api to model fails.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Proposed SDL-neutral local read composition over existing typed Q0, design only. No new public values, syntax, engine authority, dependency ceiling, wire format, activation or runtime evidence. This clarification does not change existing standalone SDL or SQL dialects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [111-sdl-path-overlay.md](../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-query/Cargo.toml.contract.md).

**REQ-0885F6BCF5B33BB85582-R169-01.** Named SDL-neutral local read MUST select only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs and surface/expression.rs in language-api; Cargo declaration remains separate, dependency ceiling is error only. Query may use the separately selected neutral edge, never SDL parser. No language-api/types/model/resource imports or implicit SQL-only/typed-only activation.

**TEST-0885F6BCF5B33BB85582-R169-01 (NotRun; verifies REQ-0885F6BCF5B33BB85582-R169-01).** NotRun: Toggle separately reviewed SDL-neutral lane: six modules and only reviewed error unit resolve; optional variant module or language-api to model fails selection, while SQL-only and typed Q0 require neither language crate.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Default-off sdl-k1-local cell (neutral-sdl-k1-local for language-api) selects exactly src/diagnostics.rs, src/frontend.rs, src/lib.rs, src/request.rs, src/surface/mod.rs, src/surface/expression.rs, src/surface/lookup.rs. Normal roles: error only. Six original roles plus surface/lookup, admitted only PointKV; document path excluded. No new target, actual manifest, build/test or dependency allowance. See Doc138 exact graph.

Controlling design references: [language-api.md](../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md) · [diagnostics.contract.md](src/diagnostics.contract.md) · [frontend.contract.md](src/frontend.contract.md) · [lib.contract.md](src/lib.contract.md) · [request.contract.md](src/request.contract.md) · [mod.contract.md](src/surface/mod.contract.md) · [expression.contract.md](src/surface/expression.contract.md) · [lookup.contract.md](src/surface/lookup.contract.md).

**REQ-0885F6BCF5B33BB85582-R194-01.** Manifest design MUST preserve exact selected K1 roles and direct normal edges without selecting unrelated capability.

**TEST-0885F6BCF5B33BB85582-R194-01 (NotRun; verifies REQ-0885F6BCF5B33BB85582-R194-01).** K1-LGRAPH: verify seven carrier modules and Error-only normal edge; omit surface/lookup or add document-path/write carrier module, Types or Query edge and require qualification refusal even when neutral fixtures decode.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

SDL-D1-syntax: Exact default-off selector sdl-d1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/document_read.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/lookup.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-G1-syntax: Exact default-off selector sdl-g1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/graph.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/graph.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-V1-syntax: Exact default-off selector sdl-v1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/vector_search.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/vector_search.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-SP1-syntax: Exact default-off selector sdl-sp1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/spatial.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/spatial.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-TS1-syntax: Exact default-off selector sdl-ts1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/time_series.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/time_series.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-TENSOR1-syntax: Exact default-off selector sdl-tensor1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/tensor_slice.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/tensor_slice.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-T1-syntax: Exact default-off selector sdl-t1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/temporal.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/temporal.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-STREAM1-syntax: Exact default-off selector sdl-stream1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/subscription.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/subscription.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-MEDIA1-syntax: Exact default-off selector sdl-media1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/media_read.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/media.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-MEDIAQ1-syntax: Exact default-off selector sdl-mediaq1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/media_search.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/media_search.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-POL1-syntax: Exact default-off selector sdl-pol1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/policy.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/policy.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

SDL-W1-syntax: Exact default-off selector sdl-w1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/write.rs, ast/write.rs, lowering/write.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/write.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Neutral manifest owns only library roles and selected inert surface variant plus error owner; it does not pull SDL parser, model/types, resource or Query through any feature.

Exact inherited normal source closure for these inert library cells is the 8 Resource and 7 Error library roles already in approved SDL-K1-local. The neutral library edge is Error only; SDL adds Resource (Resource→Error). No other package or target selected. Unchanged prior qualified branches only.

Controlling design references: [language-api.md](../../../docs/implementation/crates/language-api.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [120-sdl-g1-property-graph-profile.md](../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [132-sdl-v1-exact-vector-profile.md](../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [145-sdl-sp1-spatial-query-profile.md](../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [141-sdl-ts1-time-series-profile.md](../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [149-sdl-tensor1-slice-profile.md](../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [116-sdl-t1-historical-query-profile.md](../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [156-sdl-media1-authorized-asset-reads.md](../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [164-sdl-mediaq1-exact-cross-modal-search.md](../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [176-sdl-pol1-syntax.md](../../../docs/implementation/176-sdl-pol1-syntax.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md).

**REQ-0885F6BCF5B33BB85582-R195-01.** The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package.

**TEST-0885F6BCF5B33BB85582-R195-01 (NotRun; verifies REQ-0885F6BCF5B33BB85582-R195-01).** Language-api manifest: verify exactly its inert source variant and error edge for each separate selector; inject direct SDL/Query/Model or additional neutral sibling variant, refuse. Formatter uses unchanged six inert roles. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-0885F6BCF5B33BB85582-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Selected neutral-sdl0-q0 library has exactly six source roles and Error-only direct normal edge. Cargo tree and selected/off check passed; no default selection.

**TEST-0885F6BCF5B33BB85582-R219-01 (Pass; verifies REQ-0885F6BCF5B33BB85582-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-0885F6BCF5B33BB85582-R221-01.** Default-off neutral-sdl-k1-local selects the same existing optional Error owner only, not neutral-sdl0-q0 or any parser/runtime/resource edge. Seven exact neutral source roles include surface/lookup.rs and prior common inert roles.

**TEST-0885F6BCF5B33BB85582-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-0885F6BCF5B33BB85582-R236-01: This role MUST preserve eight mutually exclusive default-off matched selectors, each with exactly its approved Resource/Error graph and, for SDL, matching Language API edge, no workspace or lock amendment. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-0885F6BCF5B33BB85582-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-0885F6BCF5B33BB85582-R237-01: This role MUST preserve six independent default-off selectors and existing graph only; no new packages, edges, targets or lock change. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-0885F6BCF5B33BB85582-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
