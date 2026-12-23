---
document_id: "SDB-DOC-8185AF887F0F4263A268"
title: "Build contract: crates/languages/samueldb-sdl/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/Cargo.toml"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/Cargo.toml.contract.md"
implementation_path: "crates/languages/samueldb-sdl/Cargo.toml"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: ["language-api","error","resource"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-8185AF887F0F4263A268-074848E0F6","REQ-8185AF887F0F4263A268-2649C12C29","REQ-8185AF887F0F4263A268-39988937F7","REQ-8185AF887F0F4263A268-BBFC16FDE3","REQ-8185AF887F0F4263A268-8BDBFFB283","REQ-8185AF887F0F4263A268-5831A23246","REQ-8185AF887F0F4263A268-FA19F47C71","REQ-8185AF887F0F4263A268-R153-01","REQ-8185AF887F0F4263A268-R153-02","REQ-8185AF887F0F4263A268-R168-01","REQ-8185AF887F0F4263A268-R169-01","REQ-8185AF887F0F4263A268-R194-01","REQ-8185AF887F0F4263A268-R195-01","REQ-8185AF887F0F4263A268-R196-01","REQ-8185AF887F0F4263A268-R197-01","REQ-8185AF887F0F4263A268-R219-01","REQ-8185AF887F0F4263A268-R221-01","REQ-8185AF887F0F4263A268-R236-01","REQ-8185AF887F0F4263A268-R237-01"]
test_ids: ["TEST-8185AF887F0F4263A268-9A8163E88B","TEST-8185AF887F0F4263A268-R153-01","TEST-8185AF887F0F4263A268-R153-02","TEST-8185AF887F0F4263A268-R168-01","TEST-8185AF887F0F4263A268-R169-01","TEST-8185AF887F0F4263A268-R194-01","TEST-8185AF887F0F4263A268-R195-01","TEST-8185AF887F0F4263A268-R196-01","TEST-8185AF887F0F4263A268-R197-01","TEST-8185AF887F0F4263A268-R219-01","TEST-8185AF887F0F4263A268-R221-01","TEST-8185AF887F0F4263A268-R236-01","TEST-8185AF887F0F4263A268-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "f6810866f7d17c5bdf66df15cc62c8ea74440eeda7e4f1799d0e868d3ba9e365"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "59bf96f9207a7f50240e873157d5d2e0bb11b4389a38546dde04b1a6d99a2f32"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-8185AF887F0F4263A268-074848E0F6","REQ-8185AF887F0F4263A268-2649C12C29"],"requirements":["REQ-8185AF887F0F4263A268-39988937F7","REQ-8185AF887F0F4263A268-BBFC16FDE3"],"dependency":["REQ-8185AF887F0F4263A268-074848E0F6","REQ-8185AF887F0F4263A268-2649C12C29"],"failure":["REQ-8185AF887F0F4263A268-5831A23246","REQ-8185AF887F0F4263A268-FA19F47C71"],"verification":["TEST-8185AF887F0F4263A268-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-8185AF887F0F4263A268-R153-01","test":"TEST-8185AF887F0F4263A268-R153-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R153-02","test":"TEST-8185AF887F0F4263A268-R153-02","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R168-01","test":"TEST-8185AF887F0F4263A268-R168-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R169-01","test":"TEST-8185AF887F0F4263A268-R169-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R194-01","test":"TEST-8185AF887F0F4263A268-R194-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R195-01","test":"TEST-8185AF887F0F4263A268-R195-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R196-01","test":"TEST-8185AF887F0F4263A268-R196-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R197-01","test":"TEST-8185AF887F0F4263A268-R197-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R219-01","test":"TEST-8185AF887F0F4263A268-R219-01","status":"Pass"},{"requirement":"REQ-8185AF887F0F4263A268-R221-01","test":"TEST-8185AF887F0F4263A268-R221-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R236-01","test":"TEST-8185AF887F0F4263A268-R236-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R237-01","test":"TEST-8185AF887F0F4263A268-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Ownership

This file owns the planned package declaration at `crates/languages/samueldb-sdl/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-sdl`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../../docs/implementation/crates/sdl.md) governs implementation. The planned crate role is: Lex, parse and lower SDL to neutral unbound requests without catalog lookup, policy or execution.

Public boundary: SDL lexer, AST, parser and lowering.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-query` or transfer that owner’s authority into `samueldb-sdl`. Compiling this crate does not activate SDL in baseline G1-V. SQL is independent.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-language-api`, `samueldb-error`, `samueldb-resource`. Compiling this crate does not activate SDL in baseline G1-V. SQL is independent.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed sdl activation record + pinned workspace policy
   ↓
crates/languages/samueldb-sdl/Cargo.toml
   ↓
locked resolved package units + sdl crate root
```

[Activation policy](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-sdl`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-sdl` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-SDL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-SDL-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-SDL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Lex, parse and lower SDL to neutral unbound requests without catalog lookup, policy or execution. All runtime and Cargo execution remain NotRun.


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
| Interfaces | L27: literal candidate | Review context |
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
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8185AF887F0F4263A268-074848E0F6 | 1 | requirement_group |
| REQ-8185AF887F0F4263A268-2649C12C29 | 7 | requirement_group |
| REQ-8185AF887F0F4263A268-39988937F7 | 11 | requirement_group |
| REQ-8185AF887F0F4263A268-BBFC16FDE3 | 17 | requirement_group |
| REQ-8185AF887F0F4263A268-8BDBFFB283 | 37 | requirement_group |
| REQ-8185AF887F0F4263A268-5831A23246 | 41 | requirement_group |
| REQ-8185AF887F0F4263A268-FA19F47C71 | 45 | requirement_group |
| TEST-8185AF887F0F4263A268-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `language-api`, `error`, `resource`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/languages/samueldb-sdl/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-sdl`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../../docs/implementation/crates/sdl.md) governs implementation. The planned crate role is: Lex, parse and lower SDL to neutral unbound requests without catalog lookup, policy or execution […]; existing IDs REQ-8185AF887F0F4263A268-074848E0F6, REQ-8185AF887F0F4263A268-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-language-api`, `samueldb-error`, `samueldb-resource`. Compiling this crate does not activate SDL in baseline G1-V. SQL is independent.; existing IDs REQ-8185AF887F0F4263A268-39988937F7, REQ-8185AF887F0F4263A268-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/languages/samueldb-sdl/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-sdl`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../../docs/implementation/crates/sdl.md) governs implementation. The planned crate role is: Lex, parse and lower SDL to neutral unbound requests without catalog lookup, policy or execution […]; existing IDs REQ-8185AF887F0F4263A268-074848E0F6, REQ-8185AF887F0F4263A268-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-sdl` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-8185AF887F0F4263A268-5831A23246, REQ-8185AF887F0F4263A268-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-SDL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-SDL-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-SDL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged […]; existing IDs TEST-8185AF887F0F4263A268-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8185AF887F0F4263A268-39988937F7, REQ-8185AF887F0F4263A268-BBFC16FDE3 and existing verification identifiers TEST-8185AF887F0F4263A268-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned package identity, source target and candidate dependency ceiling for SDL frontend.

Controlling and related design paths: [sdl.md](../../../docs/implementation/crates/sdl.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-8185AF887F0F4263A268-R153-01.** MUST only activate declared and reviewed language-api, error and resource edges in the correct feature/target kind; do not add binder dependencies

**TEST-8185AF887F0F4263A268-R153-01 (NotRun; verifies REQ-8185AF887F0F4263A268-R153-01).** NotRun: add query crate as optional normal edge with SDL grammar feature and assert admission rejects it

**REQ-8185AF887F0F4263A268-R153-02.** MUST prevent target activation if required grammar implementation or its source companion is missing rather than allowing a successful stub target

**TEST-8185AF887F0F4263A268-R153-02 (NotRun; verifies REQ-8185AF887F0F4263A268-R153-02).** NotRun: remove the parser companion from a proposed target inventory and verify the qualification cell blocks

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed logical selector SDL0 first-read frontend, off by default. Design library-only closure is exactly lib, ast/mod, ast/statement, lexer/mod, lexer/scanner, parser/mod, parser/expression, parser/statement, lowering. Normal edge ceiling unchanged: language-api, error, resource; intended use is inert surface/diagnostics, typed fault reporting and grants respectively. Exact Cargo feature spelling, bound neutral carrier and host graph owner review are held, not inferred. No Query/SQL/Core/Transaction, direct numeric/types, provider, external/build or testkit runtime edge.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [108-sdl-capabilities-and-adapters.md](../../../docs/implementation/108-sdl-capabilities-and-adapters.md) · [lib.contract.md](src/lib.contract.md).

**REQ-8185AF887F0F4263A268-R168-01.** Proposed closure MUST compile-negative any forbidden normal edge even through a feature and preserve previous non-SDL cells; no empty stubs and no all-features union.

**TEST-8185AF887F0F4263A268-R168-01 (NotRun; verifies REQ-8185AF887F0F4263A268-R168-01).** NotRun: Check planned minimal feature against nine module paths and exact three intended roles. Inject sdl→query and formatter module; refuse candidate closure independently of parser output.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Default-off SDL sdl0-q0 selects existing sources crates/languages/samueldb-sdl/src/lib.rs, crates/languages/samueldb-sdl/src/ast/mod.rs, crates/languages/samueldb-sdl/src/ast/statement.rs, crates/languages/samueldb-sdl/src/lexer/mod.rs, crates/languages/samueldb-sdl/src/lexer/scanner.rs, crates/languages/samueldb-sdl/src/parser/mod.rs, crates/languages/samueldb-sdl/src/parser/expression.rs, crates/languages/samueldb-sdl/src/parser/statement.rs, crates/languages/samueldb-sdl/src/lowering.rs. Select only language-api/neutral-sdl0-q0 and existing G1-V error/resource owners; no Query/SQL, numeric/type direct edge, formatter or sibling parsers. Inert result only, no runtime activation.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [Cargo.toml.contract.md](../samueldb-language-api/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md).

**REQ-8185AF887F0F4263A268-R169-01.** The SDL manifest design MUST select exactly the nine named modules and three declared normal roles for sdl0-q0, with no Parser→Query or implicit formatter.

**TEST-8185AF887F0F4263A268-R169-01 (NotRun; verifies REQ-8185AF887F0F4263A268-R169-01).** NotRun: resolve the named SDL cell, reject hidden direct numeric/model, formatter, write or execution unit before reporting the design target as matched.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Default-off sdl-k1-local cell (neutral-sdl-k1-local for language-api) selects exactly src/lib.rs, src/ast/mod.rs, src/ast/statement.rs, src/lexer/mod.rs, src/lexer/scanner.rs, src/parser/mod.rs, src/parser/expression.rs, src/parser/statement.rs, src/lowering.rs, src/parser/key_lookup.rs. Normal roles: language-api,error,resource. Nine original source roles plus key_lookup parser. No other parser/formatter. No new target, actual manifest, build/test or dependency allowance. See Doc138 exact graph.

Controlling design references: [sdl.md](../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [mod.contract.md](src/ast/mod.contract.md) · [statement.contract.md](src/ast/statement.contract.md) · [mod.contract.md](src/lexer/mod.contract.md) · [scanner.contract.md](src/lexer/scanner.contract.md) · [mod.contract.md](src/parser/mod.contract.md) · [expression.contract.md](src/parser/expression.contract.md) · [statement.contract.md](src/parser/statement.contract.md) · [lowering.contract.md](src/lowering.contract.md) · [key_lookup.contract.md](src/parser/key_lookup.contract.md).

**REQ-8185AF887F0F4263A268-R194-01.** Manifest design MUST preserve exact selected K1 roles and direct normal edges without selecting unrelated capability.

**TEST-8185AF887F0F4263A268-R194-01 (NotRun; verifies REQ-8185AF887F0F4263A268-R194-01).** K1-SGRAPH: verify ten SDL modules incl parser/key_lookup and exactly three normal edges; omit key_lookup or add formatter, graph parser or Query dependency and require candidate graph refusal before fixture execution.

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

SDL-FMT1-Q0-syntax: A positive, scoped formatter over the already specified SDL-Q0 single-read grammar only. Select existing SDL lib + original nine source roles and formatter.rs; neutral lib original six roles; no extra dependency or target. Parse complete source once before formatting. For this no-comments/no-script grammar, place exactly one U+0020 between consecutive lexical tokens except a comma or terminal semicolon attaches to preceding token; opening parenthesis followed without space and closing parenthesis attached to preceding token; preserve every token exact original bytes including quoted literals/backticks and punctuation, and add one terminal LF. Preserve whether terminal semicolon was present. No comments, other profile, grammar recovery or source mutation. For deterministic span mapping record each token original and formatted UTF-8 byte half-open spans, in lexical order; synthetic whitespace has no original span. Check output capacity before writing each token/space; stage complete output, reparse under same Q0 grammar, compare ordered token kinds/exact token bytes and AST semantic structure excluding source positions, then return complete output and map only after budget/cancel check. If lexical token boundaries change, fail rather than add posthoc semantics. Byte-idempotence by deterministic rule; formatter never opens a database or executes AST.

SDL manifest owns parser/library selection; choose exact mode-specific AST, lexer, parser, lowering roles and optional formatter; request exact corresponding neutral variant only. Never select a second parser through default features.

Exact inherited normal source closure for these inert library cells is the 8 Resource and 7 Error library roles already in approved SDL-K1-local. The neutral library edge is Error only; SDL adds Resource (Resource→Error). No other package or target selected. Unchanged prior qualified branches only.

Controlling design references: [sdl.md](../../../docs/implementation/crates/sdl.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [120-sdl-g1-property-graph-profile.md](../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [132-sdl-v1-exact-vector-profile.md](../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [145-sdl-sp1-spatial-query-profile.md](../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [141-sdl-ts1-time-series-profile.md](../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [149-sdl-tensor1-slice-profile.md](../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [116-sdl-t1-historical-query-profile.md](../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [156-sdl-media1-authorized-asset-reads.md](../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [164-sdl-mediaq1-exact-cross-modal-search.md](../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [176-sdl-pol1-syntax.md](../../../docs/implementation/176-sdl-pol1-syntax.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [258-p058-canonical-sdl-formatter.md](../../../docs/implementation/258-p058-canonical-sdl-formatter.md) · [formatter.contract.md](src/formatter.contract.md).

**REQ-8185AF887F0F4263A268-R195-01.** The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. The exact separately selected syntax-only source role and edge set MUST match this profile without selecting an execution package. Formatter MUST preserve every lexical token, exact grammar and complete mapped output, with deterministic idempotent layout and no effects.

**TEST-8185AF887F0F4263A268-R195-01 (NotRun; verifies REQ-8185AF887F0F4263A268-R195-01).** SDL manifest: compare declared library selections per scope with exact SDL source role set. Attempt a sibling parser, hidden formatter dependency or Query/Model edge; reject the SDL selected target. Confirm neutral dependency selects matching variant, not all-features union. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun. Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. sdl-fmt1-q0-syntax: tests/integration/sdl_editor_and_migration_profiles.rs from crates/languages/samueldb-sdl/src/formatter.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [sdl.md](../../../docs/implementation/crates/sdl.md) · [formatter.contract.md](src/formatter.contract.md) · [sdl_editor_and_migration_profiles.contract.md](../../../tests/integration/sdl_editor_and_migration_profiles.contract.md).

**REQ-8185AF887F0F4263A268-R196-01.** crates/languages/samueldb-sdl/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-8185AF887F0F4263A268-R196-01 (NotRun; verifies REQ-8185AF887F0F4263A268-R196-01).** NotRun: select crates/languages/samueldb-sdl's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/sdl_editor_and_migration_profiles.rs appear only as child module(s) of crates/languages/samueldb-sdl/src/formatter.rs. Add tests/integration/sdl_editor_and_migration_profiles.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Proposed default-off sdl-proc0-syntax SDL-private parser cell, exact existing native library roles src/lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs (eight). No new paths or neutral public procedure variant. Existing SDL direct normal language-api (neutral-sdl0-q0 six source roles, not a live route), Resource and Error through existing g1-v owner support; neutral Language API→Error, Resource→Error, Error→none. 8 SDL +6 neutral+8 Resource+7 Error =29 exact ordinary planned source roles. Zero dev/build/external or other package; no lowering/formatter/model/Query/extension/provider. Existing SDL0 and SDL-W1 typed grammar unaffected; explicit selector mutually exclusive, default absent. Proposed private cfg(test) child tests/integration/sdl_bounded_procedure.rs of parser/statement.rs, relative ../../../../../tests/integration/sdl_bounded_procedure.rs, exact normal graph unchanged, only unit test build adds this source; no independent integration target or public reexport. P052 already defines PROCEDURE qualified "(" formal ")" RETURNS type PURE "{" RETURN expr ";" "}" EOF as a superset. Narrow local subset only: PROCEDURE main.<bare_name>(<bare_name>: BOOLEAN) RETURNS BOOLEAN PURE { RETURN <bare_name-or-TRUE-or-FALSE>; } EOF. Exactly one nonreserved ASCII bare formal and nonreserved ASCII procedure name, canonical bare identifiers ASCII-folded under existing Doc106 rules, namespace exactly main, keyword matching ASCII-insensitive. ASCII whitespace separators, no comments/quoted identifiers/literals, no LET/CALL/operators/folds/effects/recursive constructs, no optional trailing semicolon in this exact header/block form. Add only needed punctuation "." ":" "(" ")" "{" "}" ";" in this selected lexer mode and lexical keyword PROCEDURE/RETURNS/PURE/RETURN/BOOLEAN/TRUE/FALSE; other accepted bare names cannot be these canonical reserved tokens. Use full UTF-8 validation and complete extent, one single parser route, no fallback. Parser checks formal and return names by canonical exact equality; return references only declared one formal, otherwise Invalid/unsupported selected syntax. Private inert ProcedureFixtureSyntax record contains namespace/name/formal preserved token spans, exact BOOLEAN type tags and return either Formal-slot0 or Boolean literal with source spans, full-source identity. This is a parser/descriptor only; even identity return expression is not evaluated against supplied argument and no PEX1 graph/neutral callable procedure/registry write, invocation, permission or lowering. No output prefix. Charge work for token read and checked comparisons/spans, stage measured token/AST backing and complete result privately under existing Resource/Error owner; fixed node shape but no semantic length cap on checked bare identifiers, actual extent and resource grant govern lengths. Stop/refusal has one typed error/no partial syntax; no allocation after transfer; dispose before releasing charges.

Controlling design references: [sdl.md](../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../tests/integration/sdl_bounded_procedure.contract.md) · [statement.contract.md](src/parser/statement.contract.md).

**REQ-8185AF887F0F4263A268-R197-01.** SDL procedure syntax manifest MUST select only exact isolated private parser library roles and support graph; no lowering/provider or mixed selector.

**TEST-8185AF887F0F4263A268-R197-01 (NotRun; verifies REQ-8185AF887F0F4263A268-R197-01).** NotRun: select sdl-proc0-syntax exact eight SDL, six neutral API and 15 support roles, unit test adds only tests/integration/sdl_bounded_procedure.rs; extra lowering module or duplicate integration target fails.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-8185AF887F0F4263A268-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Selected sdl0-q0 library has nine source roles and direct normal Language API, Resource and Error edges; no formatter, specialized parser, Query/SQL or other edges. Actual selected/off Cargo tree, check and Clippy passed.

**TEST-8185AF887F0F4263A268-R219-01 (Pass; verifies REQ-8185AF887F0F4263A268-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-8185AF887F0F4263A268-R221-01.** Default-off sdl-k1-local uses only the existing optional neutral language-api with neutral-sdl-k1-local, Error and Resource owners. Exact ten selected source roles include parser/key_lookup.rs and retained common source positions. No SDL0-Q0 or additional external/dev/build edge.

**TEST-8185AF887F0F4263A268-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-8185AF887F0F4263A268-R236-01: This role MUST preserve eight mutually exclusive default-off matched selectors, each with exactly its approved Resource/Error graph and, for SDL, matching Language API edge, no workspace or lock amendment. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-8185AF887F0F4263A268-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-8185AF887F0F4263A268-R237-01: This role MUST preserve six independent default-off selectors and existing graph only; no new packages, edges, targets or lock change. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-8185AF887F0F4263A268-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
