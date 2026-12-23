---
document_id: "SDB-DOC-F7369EC95E80F45998FF"
title: "Build contract: crates/samueldb-cli/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-cli/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-cli/Cargo.toml"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: ["client","core","config","backup","migration","observability","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-F7369EC95E80F45998FF-074848E0F6","REQ-F7369EC95E80F45998FF-2649C12C29","REQ-F7369EC95E80F45998FF-39988937F7","REQ-F7369EC95E80F45998FF-BBFC16FDE3","REQ-F7369EC95E80F45998FF-8BDBFFB283","REQ-F7369EC95E80F45998FF-5831A23246","REQ-F7369EC95E80F45998FF-FA19F47C71","REQ-F7369EC95E80F45998FF-R154-01","REQ-F7369EC95E80F45998FF-R154-02","REQ-F7369EC95E80F45998FF-R195-01","REQ-F7369EC95E80F45998FF-R196-01","REQ-F7369EC95E80F45998FF-R235-01"]
test_ids: ["TEST-F7369EC95E80F45998FF-9A8163E88B","TEST-F7369EC95E80F45998FF-R154-01","TEST-F7369EC95E80F45998FF-R154-02","TEST-F7369EC95E80F45998FF-R195-01","TEST-F7369EC95E80F45998FF-R196-01","TEST-F7369EC95E80F45998FF-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "c4109ee4d1c68b6c17073cce1ae48360312ad4fdfaa3262c638fe84404d5d2d2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88d1b91b263c7ca8ef095de71495118817691bae72ec0b7be342154ae9796c71"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-F7369EC95E80F45998FF-074848E0F6","REQ-F7369EC95E80F45998FF-2649C12C29"],"requirements":["REQ-F7369EC95E80F45998FF-39988937F7","REQ-F7369EC95E80F45998FF-BBFC16FDE3"],"dependency":["REQ-F7369EC95E80F45998FF-074848E0F6","REQ-F7369EC95E80F45998FF-2649C12C29"],"failure":["REQ-F7369EC95E80F45998FF-5831A23246","REQ-F7369EC95E80F45998FF-FA19F47C71"],"verification":["TEST-F7369EC95E80F45998FF-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-F7369EC95E80F45998FF-R154-01","test":"TEST-F7369EC95E80F45998FF-R154-01","status":"NotRun"},{"requirement":"REQ-F7369EC95E80F45998FF-R154-02","test":"TEST-F7369EC95E80F45998FF-R154-02","status":"NotRun"},{"requirement":"REQ-F7369EC95E80F45998FF-R195-01","test":"TEST-F7369EC95E80F45998FF-R195-01","status":"NotRun"},{"requirement":"REQ-F7369EC95E80F45998FF-R196-01","test":"TEST-F7369EC95E80F45998FF-R196-01","status":"NotRun"},{"requirement":"REQ-F7369EC95E80F45998FF-R235-01","test":"TEST-F7369EC95E80F45998FF-R235-01","status":"NotRun"}]
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-cli/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cli`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cli.md) governs implementation. The planned crate role is: Parse reproducible public commands; pass actual scopes and outcome, never edit store files behind engine.

Public boundary: Command,TypedExit,Preview,OperationReceipt.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-cli`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-client`, `samueldb-core`, `samueldb-config`, `samueldb-backup`, `samueldb-migration`, `samueldb-observability`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed cli activation record + pinned workspace policy
   ↓
crates/samueldb-cli/Cargo.toml
   ↓
locked resolved package units + cli crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-cli`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-cli` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CLI-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CLI-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CLI-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Parse reproducible public commands; pass actual scopes and outcome, never edit store files behind engine. All runtime and Cargo execution remain NotRun.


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
| REQ-F7369EC95E80F45998FF-074848E0F6 | 1 | requirement_group |
| REQ-F7369EC95E80F45998FF-2649C12C29 | 7 | requirement_group |
| REQ-F7369EC95E80F45998FF-39988937F7 | 11 | requirement_group |
| REQ-F7369EC95E80F45998FF-BBFC16FDE3 | 17 | requirement_group |
| REQ-F7369EC95E80F45998FF-8BDBFFB283 | 37 | requirement_group |
| REQ-F7369EC95E80F45998FF-5831A23246 | 41 | requirement_group |
| REQ-F7369EC95E80F45998FF-FA19F47C71 | 45 | requirement_group |
| TEST-F7369EC95E80F45998FF-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `client`, `core`, `config`, `backup`, `migration`, `observability`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-cli/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cli`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cli.md) governs implementation. The planned crate role is: Parse reproducible public commands; pass actual scopes and outcome, never edit store files behind engine.; existing IDs REQ-F7369EC95E80F45998FF-074848E0F6, REQ-F7369EC95E80F45998FF-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-client`, `samueldb-core`, `samueldb-config`, `samueldb-backup`, `samueldb-migration`, `samueldb-observability`, `samueldb-error`.; existing IDs REQ-F7369EC95E80F45998FF-39988937F7, REQ-F7369EC95E80F45998FF-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-cli/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cli`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cli.md) governs implementation. The planned crate role is: Parse reproducible public commands; pass actual scopes and outcome, never edit store files behind engine.; existing IDs REQ-F7369EC95E80F45998FF-074848E0F6, REQ-F7369EC95E80F45998FF-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-cli` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-F7369EC95E80F45998FF-5831A23246, REQ-F7369EC95E80F45998FF-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-CLI-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CLI-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CLI-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently  […]; existing IDs TEST-F7369EC95E80F45998FF-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F7369EC95E80F45998FF-39988937F7, REQ-F7369EC95E80F45998FF-BBFC16FDE3 and existing verification identifiers TEST-F7369EC95E80F45998FF-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned CLI package declaration and activation boundary; no live manifest.

Controlling and related design paths: [cli.md](../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-F7369EC95E80F45998FF-R154-01.** MUST confine selected direct dependency edges to the owner ceiling and approved edge kind, excluding native storage bypass

**TEST-F7369EC95E80F45998FF-R154-01 (NotRun; verifies REQ-F7369EC95E80F45998FF-R154-01).** NotRun: inject a storage-native dev edge for CLI tests and verify graph qualification refuses this cell

**REQ-F7369EC95E80F45998FF-R154-02.** MUST qualify the selected target and feature independently before exposing a supported command family

**TEST-F7369EC95E80F45998FF-R154-02 (NotRun; verifies REQ-F7369EC95E80F45998FF-R154-02).** NotRun: select an unreviewed restore feature target and assert no successful activation despite valid default target

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

Proposed isolated default-off cli0-catalog feature. Exact selected existing source roles: commands/backup.rs, commands/cluster.rs, commands/database.rs, commands/diagnostics.rs, commands/query.rs, commands/restore.rs, commands/schema.rs, commands/status.rs, commands/user.rs, commands/mod.rs, lib.rs, output.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [cli.md](../../docs/implementation/crates/cli.md) · [197-scope-preserving-cli-rest.md](../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](src/commands/backup.contract.md) · [cluster.contract.md](src/commands/cluster.contract.md) · [database.contract.md](src/commands/database.contract.md) · [diagnostics.contract.md](src/commands/diagnostics.contract.md) · [query.contract.md](src/commands/query.contract.md) · [restore.contract.md](src/commands/restore.contract.md) · [schema.contract.md](src/commands/schema.contract.md) · [status.contract.md](src/commands/status.contract.md) · [user.contract.md](src/commands/user.contract.md) · [mod.contract.md](src/commands/mod.contract.md) · [lib.contract.md](src/lib.contract.md) · [output.contract.md](src/output.contract.md).

**REQ-F7369EC95E80F45998FF-R195-01.** Exact CLI0-CATALOG build candidate MUST select its listed source positions and declared graph independently, not implicitly import existing default or runtime roles.

**TEST-F7369EC95E80F45998FF-R195-01 (NotRun; verifies REQ-F7369EC95E80F45998FF-R195-01).** CATALOG-GRAPH: exact nine leaves, commands/mod, lib, output only; injecting main or client dependency breaks selected graph; no operational binary or dispatch. NotRun.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Select exact inherited CLI0 lib/modules and additionally src/main.rs as named existing binary, separate default-off cli1-catalog-bin depends on cli0-catalog. Zero extra normal/dev/build dependency edges; no new CLI app/target file, no runtime graph. Explicit bin selector, host/toolchain as owner contract. Same-source tests only.

Controlling design references: [cli.md](../../docs/implementation/crates/cli.md) · [lib.contract.md](src/lib.contract.md) · [mod.contract.md](src/commands/mod.contract.md) · [backup.contract.md](src/commands/backup.contract.md) · [cluster.contract.md](src/commands/cluster.contract.md) · [database.contract.md](src/commands/database.contract.md) · [diagnostics.contract.md](src/commands/diagnostics.contract.md) · [query.contract.md](src/commands/query.contract.md) · [restore.contract.md](src/commands/restore.contract.md) · [schema.contract.md](src/commands/schema.contract.md) · [status.contract.md](src/commands/status.contract.md) · [user.contract.md](src/commands/user.contract.md) · [output.contract.md](src/output.contract.md) · [main.contract.md](src/main.contract.md) · [295-p067-cli-machine-output.md](../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-F7369EC95E80F45998FF-R196-01.** CLI1 manifest MUST add only the existing binary target to the independently selected CLI0 source graph.

**TEST-F7369EC95E80F45998FF-R196-01 (NotRun; verifies REQ-F7369EC95E80F45998FF-R196-01).** CLI1-GRAPH: CLI0 alone has no binary. CLI1 selects one binary + inherited twelve library roles; adding client/core dependency or other binary fails, no operational typed-json graph.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Actual default-off cli crate manifest

**REQ-F7369EC95E80F45998FF-R235-01.** Integrate the exact prior selected source and approved feature/edge graph into the repository manifest, default features empty, no implicit all-features union or new activation. Select cli0-catalog and cli1-catalog-bin (explicit bin requires CLI0, no dependency); preserve root governance, exact edition/toolchain, no extra dev/build dependency or automatic target.

**TEST-F7369EC95E80F45998FF-R235-01 (NotRun; verifies REQ-F7369EC95E80F45998FF-R235-01).** Build/test selected actual crate from workspace with locked offline graph and strict Clippy; default-off remains inactive, no production release.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
