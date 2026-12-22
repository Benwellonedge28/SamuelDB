---
document_id: "SDB-DOC-587B1CE75825A5054B94"
title: "Implementation contract: samueldb-cli"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "cli"
contract_level: 2
design_path: "docs/implementation/crates/cli.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["client","core","config","backup","migration","observability","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-587B1CE75825A5054B94-R154-01","REQ-587B1CE75825A5054B94-R154-02","REQ-587B1CE75825A5054B94-R195-01","REQ-587B1CE75825A5054B94-R196-01"]
test_ids: ["TEST-587B1CE75825A5054B94-EFF5EF978D","TEST-587B1CE75825A5054B94-R154-01","TEST-587B1CE75825A5054B94-R154-02","TEST-587B1CE75825A5054B94-R195-01","TEST-587B1CE75825A5054B94-R196-01"]
referenced_requirement_ids: ["F20","F26","F55","F58"]
prior_document_sha256: "3d72827b0702373937924f8a913d1f4690884ba06c76e0cd3ebfce4635e429fd"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3d925906594ebacb0c19077c294b5fd75f1d49cc547a4b8a71977e3e05ddca98"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-587B1CE75825A5054B94-EFF5EF978D"],"dependency":["TEST-587B1CE75825A5054B94-EFF5EF978D"],"failure":["TEST-587B1CE75825A5054B94-EFF5EF978D"],"verification":["TEST-587B1CE75825A5054B94-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-587B1CE75825A5054B94-R154-01","test":"TEST-587B1CE75825A5054B94-R154-01","status":"NotRun"},{"requirement":"REQ-587B1CE75825A5054B94-R154-02","test":"TEST-587B1CE75825A5054B94-R154-02","status":"NotRun"},{"requirement":"REQ-587B1CE75825A5054B94-R195-01","test":"TEST-587B1CE75825A5054B94-R195-01","status":"NotRun"},{"requirement":"REQ-587B1CE75825A5054B94-R196-01","test":"TEST-587B1CE75825A5054B94-R196-01","status":"NotRun"}]
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Implementation contract: samueldb-cli

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Command,TypedExit,Preview,OperationReceipt.
**Behavior:** Parse reproducible public commands; pass actual scopes and outcome, never edit store files behind engine.
**Allowed direct internal dependencies:** [client](client.md), [core](core.md), [config](config.md), [backup](backup.md), [migration](migration.md), [observability](observability.md), [error](error.md).
**Feature work:** [F20](../FEATURE-REGISTER.md#f20), [F26](../FEATURE-REGISTER.md#f26), [F55](../FEATURE-REGISTER.md#f55), [F58](../FEATURE-REGISTER.md#f58).
**Authority contracts:** [10-wire-sdk-and-studio](../10-wire-sdk-and-studio.md), [17-hardware-and-deployment-automation](../17-hardware-and-deployment-automation.md).

## Acceptance and failure handling
Denied admin, JSON exact output, staged preview and canceled job distinction.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-cli/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-cli/src/main.rs` | **main:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-cli/src/commands/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-cli/src/commands/database.rs` | **database:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/commands/schema.rs` | **schema:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-cli/src/commands/query.rs` | **query:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/commands/user.rs` | **user:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-cli/src/commands/backup.rs` | **backup:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-cli/src/commands/restore.rs` | **restore:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-cli/src/commands/cluster.rs` | **cluster:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/commands/status.rs` | **status:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | **diagnostics:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-cli/src/output.rs` | **output:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L10: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L8: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L10: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-587B1CE75825A5054B94-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `client`, `core`, `config`, `backup`, `migration`, `observability`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Command,TypedExit,Preview,OperationReceipt.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Command,TypedExit,Preview,OperationReceipt.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Denied admin, JSON exact output, staged preview and canceled job distinction.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Denied admin, JSON exact output, staged preview and canceled job distinction.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Public CLI adapter projects owner operations, previews and typed receipts.

Controlling and related design paths: [10-wire-sdk-and-studio.md](../10-wire-sdk-and-studio.md) · [197-scope-preserving-cli-rest.md](../197-scope-preserving-cli-rest.md).

### Normative behaviour and paired acceptance

**REQ-587B1CE75825A5054B94-R154-01.** MUST route all mutation effects through owner-authorized interfaces, never direct disk changes behind engine

**TEST-587B1CE75825A5054B94-R154-01 (NotRun; verifies REQ-587B1CE75825A5054B94-R154-01).** NotRun: run schema command with rejected owner authorization and assert store bytes unchanged

**REQ-587B1CE75825A5054B94-R154-02.** MUST distinguish previews, submitted unknown outcomes and proven receipts in public command responses

**TEST-587B1CE75825A5054B94-R154-02 (NotRun; verifies REQ-587B1CE75825A5054B94-R154-02).** NotRun: simulate lost mutation response following a completed preview, assert no preview token is treated as commit evidence

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

### CLI0-CATALOG — standalone parser and local descriptor presentation

Existing CLI owner already names nine command groups and separates parse, preview, effect admission and typed presentation. The first candidate is a strict parser of a borrowed UTF-8 token sequence, returning only a closed CommandShape descriptor; parsing does not authorize command execution. All nine group tags selected below; no target, identifier, data location, query text, actual evidence or remote call. This is a command-catalog introspection grammar, NOT the deployed operation grammar. Request grammar exactly two tokens: one of lowercase ASCII backup, cluster, database, diagnostics, query, restore, schema, status, user; second token exact literal "describe". A valid descriptor names group's semantic read-only catalogue and separately lists its effect modes, never builds actual owner request. The candidate introduces no effect-bearing grammar or selected command. More/fewer tokens -> WrongArity before keyword tests. First token unknown -> UnknownGroup. Second token unsupported -> UnsupportedVerb. Check token byte lengths against registry max for this scope before exact comparison (group max 11 bytes diagnostics, verb exactly 8); compare exact case-sensitive bytes only, no trim/case fold, paths/flags/aliases, shell evaluation, dynamic dispatch, temporary string allocation. Returned fixed descriptor contains group enum, typed ordered ModeList (static const slice with max four entries for this registry), descriptive capability category, and executable=false always; catalog metadata is not actual Ready/availability or a grant. Shape may display Inspect, Preview, Stage, Apply, Promote, Resolve, Execute, Create or Open as listed per group, without asserting eligibility. Output is a fixed scalar record; no JSON/terminal I/O or error-code publication. Typed parse refusal local to candidate; actual CLI Error/exit/command dispatch remains held. No public binary/main target selected; same-source private tests invoke library route; no real filesystem/env/network/secret, allocation or callback. All input bounded by arity and fixed per-token length; static label registry not a general CLI semantic cap. All output deterministic, no persistence/serialization/host synchronization involved; route leaf modules supply their predeclared group and modes, not hard-coded consumers.


 Proposed isolated default-off cli0-catalog feature. Exact selected existing source roles: commands/backup.rs, commands/cluster.rs, commands/database.rs, commands/diagnostics.rs, commands/query.rs, commands/restore.rs, commands/schema.rs, commands/status.rs, commands/user.rs, commands/mod.rs, lib.rs, output.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-cli/Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../295-p067-cli-machine-output.md) · [backup.contract.md](../../../crates/samueldb-cli/src/commands/backup.contract.md) · [cluster.contract.md](../../../crates/samueldb-cli/src/commands/cluster.contract.md) · [database.contract.md](../../../crates/samueldb-cli/src/commands/database.contract.md) · [diagnostics.contract.md](../../../crates/samueldb-cli/src/commands/diagnostics.contract.md) · [query.contract.md](../../../crates/samueldb-cli/src/commands/query.contract.md) · [restore.contract.md](../../../crates/samueldb-cli/src/commands/restore.contract.md) · [schema.contract.md](../../../crates/samueldb-cli/src/commands/schema.contract.md) · [status.contract.md](../../../crates/samueldb-cli/src/commands/status.contract.md) · [user.contract.md](../../../crates/samueldb-cli/src/commands/user.contract.md) · [mod.contract.md](../../../crates/samueldb-cli/src/commands/mod.contract.md) · [lib.contract.md](../../../crates/samueldb-cli/src/lib.contract.md) · [output.contract.md](../../../crates/samueldb-cli/src/output.contract.md).

**REQ-587B1CE75825A5054B94-R195-01.** Exact CLI0-CATALOG selected boundary MUST preserve its typed result authority and scope-defined validation, ordering and refusals without importing live capability.

**TEST-587B1CE75825A5054B94-R195-01 (NotRun; verifies REQ-587B1CE75825A5054B94-R195-01).** CATALOG-OWNER: run all nine describe requests and compare exact group/mode descriptors. Wrong arity outranks unknown group; non-describe refusal; no executable flag or owner request. NotRun.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

### CLI1-CATALOG-BIN native catalog front door

This is an actual independently usable, read-only command catalogue executable, separate from machine operational typed-json-v1 and owner dispatch. Accept executable name ignored and exactly two OS args as prior approved CLI0-CATALOG grammar (group describe). Acquire only OS argument adapter and output sink; no database or config/environment provider, credential, filesystem path opening or execution route. Host qualification must establish that its startup arguments and std::env::args_os collection fit actual process-admitted memory envelope; no claim that standard-library internal allocation is fallible or bounded by our parser after the fact. Inspect argument arity before decoding; if !=2 returns code 2 and static WRONG_ARITY + LF on stderr. Exactly two require both valid UTF-8; invalid UTF-8 code 2 static INVALID_TOKEN stderr, no raw token. CLI0 parser's unknown group / unsupported verb code 2 with corresponding ASCII label, no echo. Success takes prior static descriptor and writes a single ASCII record to stdout: "catalog-v1|<group>|<capability-category>|<comma-separated exact ordered ModeList>|executable=false
". Group lowercase from CLI0, category and modes exact enum spelling from its accepted table (e.g., restore|RestoreWorkflow|Inspect,Stage,Promote,Resolve). No actual authority, readiness or status claim; record is explicitly catalogue-only. Serialization fixed registry strings, no string formatting arbitrary input. Preselected static byte fragments; write each fragment using bounded progress loop, zero-byte write, Interrupted or error ends local delivery code7 (no rerun; no retry on interrupted); flush once, failing flush code7. Stdout partial record never claimed complete, no contradictory diagnostic success marker. Successful full write+flush exits 0. Error diagnostic writes also bounded static fragments; if fails, code7. No JSON machine-operation format or additional exit meanings. These are existing CLI code 0,2,7 categories used for separate catalogue result; no request_id, durable result or receipt. No untrusted args after grammar, no raw data. No resource allocation outside qualified host adapter; conversion uses borrowed OS strings and checked bounded comparisons, no heap output buffer or unbounded loop. Synchronous call, no threads, no runtime provider or mutable owner state. A sink may block according to qualified host; no wall-time guarantee. Exact build: existing CLI package library under cli0-catalog + one existing src/main.rs binary target explicitly gated by cli1-catalog-bin feature depending on cli0-catalog. No package edges changed, same-source tests only, explicit bin target, no automatic default/all-target selection. Native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 proposed 1.97.1. Actual OS adapter, source, graph, lock and Safe Rust checks NotRun. Existing CLI0 library alone unchanged.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-cli/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-cli/src/lib.contract.md) · [mod.contract.md](../../../crates/samueldb-cli/src/commands/mod.contract.md) · [backup.contract.md](../../../crates/samueldb-cli/src/commands/backup.contract.md) · [cluster.contract.md](../../../crates/samueldb-cli/src/commands/cluster.contract.md) · [database.contract.md](../../../crates/samueldb-cli/src/commands/database.contract.md) · [diagnostics.contract.md](../../../crates/samueldb-cli/src/commands/diagnostics.contract.md) · [query.contract.md](../../../crates/samueldb-cli/src/commands/query.contract.md) · [restore.contract.md](../../../crates/samueldb-cli/src/commands/restore.contract.md) · [schema.contract.md](../../../crates/samueldb-cli/src/commands/schema.contract.md) · [status.contract.md](../../../crates/samueldb-cli/src/commands/status.contract.md) · [user.contract.md](../../../crates/samueldb-cli/src/commands/user.contract.md) · [output.contract.md](../../../crates/samueldb-cli/src/output.contract.md) · [main.contract.md](../../../crates/samueldb-cli/src/main.contract.md) · [295-p067-cli-machine-output.md](../295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../197-scope-preserving-cli-rest.md).

**REQ-587B1CE75825A5054B94-R196-01.** CLI1 catalog binary MUST route only CLI0 describe syntax, static presentation and separate delivery disposition without any live owner dispatch.

**TEST-587B1CE75825A5054B94-R196-01 (NotRun; verifies REQ-587B1CE75825A5054B94-R196-01).** CLI1-OWNER: restore describe prints exact catalogue record and returns 0, unknown group 2, sink short write 7; verify no data/config/provider open; operational typed-json-v1 unavailable.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
