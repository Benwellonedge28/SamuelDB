---
document_id: "SDB-DOC-8185AF887F0F4263A268"
title: "Build contract: crates/languages/samueldb-sdl/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 169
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
requirement_ids: ["REQ-8185AF887F0F4263A268-074848E0F6","REQ-8185AF887F0F4263A268-2649C12C29","REQ-8185AF887F0F4263A268-39988937F7","REQ-8185AF887F0F4263A268-BBFC16FDE3","REQ-8185AF887F0F4263A268-8BDBFFB283","REQ-8185AF887F0F4263A268-5831A23246","REQ-8185AF887F0F4263A268-FA19F47C71","REQ-8185AF887F0F4263A268-R153-01","REQ-8185AF887F0F4263A268-R153-02","REQ-8185AF887F0F4263A268-R168-01","REQ-8185AF887F0F4263A268-R169-01"]
test_ids: ["TEST-8185AF887F0F4263A268-9A8163E88B","TEST-8185AF887F0F4263A268-R153-01","TEST-8185AF887F0F4263A268-R153-02","TEST-8185AF887F0F4263A268-R168-01","TEST-8185AF887F0F4263A268-R169-01"]
referenced_requirement_ids: []
prior_document_sha256: "f6810866f7d17c5bdf66df15cc62c8ea74440eeda7e4f1799d0e868d3ba9e365"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "08e9d43d4146045dd39ee8998d50d7a4e4abb73882139a25232449ac4c276fad"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-8185AF887F0F4263A268-074848E0F6","REQ-8185AF887F0F4263A268-2649C12C29"],"requirements":["REQ-8185AF887F0F4263A268-39988937F7","REQ-8185AF887F0F4263A268-BBFC16FDE3"],"dependency":["REQ-8185AF887F0F4263A268-074848E0F6","REQ-8185AF887F0F4263A268-2649C12C29"],"failure":["REQ-8185AF887F0F4263A268-5831A23246","REQ-8185AF887F0F4263A268-FA19F47C71"],"verification":["TEST-8185AF887F0F4263A268-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-8185AF887F0F4263A268-R153-01","test":"TEST-8185AF887F0F4263A268-R153-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R153-02","test":"TEST-8185AF887F0F4263A268-R153-02","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R168-01","test":"TEST-8185AF887F0F4263A268-R168-01","status":"NotRun"},{"requirement":"REQ-8185AF887F0F4263A268-R169-01","test":"TEST-8185AF887F0F4263A268-R169-01","status":"NotRun"}]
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
