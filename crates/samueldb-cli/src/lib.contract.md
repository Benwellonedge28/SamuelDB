---
document_id: "SDB-DOC-16A8FC509347363FE410"
title: "Rust contract: crates/samueldb-cli/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/lib.contract.md"
implementation_path: "crates/samueldb-cli/src/lib.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-16A8FC509347363FE410-813FFB0E44","REQ-16A8FC509347363FE410-6D2BA34116","REQ-16A8FC509347363FE410-R154-01","REQ-16A8FC509347363FE410-R154-02","REQ-16A8FC509347363FE410-R193-01","REQ-16A8FC509347363FE410-R195-01","REQ-16A8FC509347363FE410-R196-01","REQ-16A8FC509347363FE410-R196-02","REQ-16A8FC509347363FE410-R235-01"]
test_ids: ["TEST-16A8FC509347363FE410-A2E94225D0","TEST-16A8FC509347363FE410-E3641F06A0","TEST-16A8FC509347363FE410-83E15902D6","TEST-16A8FC509347363FE410-R154-01","TEST-16A8FC509347363FE410-R154-02","TEST-16A8FC509347363FE410-R193-01","TEST-16A8FC509347363FE410-R195-01","TEST-16A8FC509347363FE410-R196-01","TEST-16A8FC509347363FE410-R196-02","TEST-16A8FC509347363FE410-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58"]
prior_document_sha256: "270f899c8456e55a8921c9d85b0feb4c5eee42350e600fb741e8ddaae1051f34"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39bd29108390aee2a8ab67e64c22ca090cf33a12c24e18b85c8075a8e499be1f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-16A8FC509347363FE410-813FFB0E44","REQ-16A8FC509347363FE410-6D2BA34116"],"dependency":["TEST-16A8FC509347363FE410-83E15902D6"],"verification":["TEST-16A8FC509347363FE410-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-16A8FC509347363FE410-R154-01","test":"TEST-16A8FC509347363FE410-R154-01","status":"NotRun"},{"requirement":"REQ-16A8FC509347363FE410-R154-02","test":"TEST-16A8FC509347363FE410-R154-02","status":"NotRun"},{"requirement":"REQ-16A8FC509347363FE410-R193-01","test":"TEST-16A8FC509347363FE410-R193-01","status":"NotRun"},{"requirement":"REQ-16A8FC509347363FE410-R195-01","test":"TEST-16A8FC509347363FE410-R195-01","status":"NotRun"},{"requirement":"REQ-16A8FC509347363FE410-R196-01","test":"TEST-16A8FC509347363FE410-R196-01","status":"NotRun"},{"requirement":"REQ-16A8FC509347363FE410-R196-02","test":"TEST-16A8FC509347363FE410-R196-02","status":"NotRun"},{"requirement":"REQ-16A8FC509347363FE410-R235-01","test":"TEST-16A8FC509347363FE410-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact selected public export inventory and safe graph/profile closure."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/lib.rs` · **Owner:** [cli authority](../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../docs/implementation/features/F20.md), [F26](../../../docs/implementation/features/F26.md), [F55](../../../docs/implementation/features/F55.md), [F58](../../../docs/implementation/features/F58.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for cli; bind declared sibling modules (commands, main, output), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Keep typed command construction and projection free from implicit shell/config discovery, engine startup and signal installation. Minimal API build must expose no raw provider handles or grant constructors.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**DescribeCommand(registered command key, qualified catalog view, requested projection) → inert description or unsupported.** Resolve version and redact operational data before handing the description to a presenter. Introspecting a backup command never opens a data directory; absent restore capability stays unsupported rather than loading an optional implementation on inspection. No runtime resource outlives the description path.

## Paired interface R092 · U02

[Integration rule U02](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u02) · [Counterpart](../../../crates/samueldb-cli/src/commands/database.contract.md).

**U02 consumer ← CLI Database (crates/samueldb-cli/src/commands/database.rs).** Project DatabaseInspection only under supported formatting and visibility scope; expose no constructor that lets an embeddor turn the returned summary into open authority. Summary for incarnation A cannot approve a later invocation targeting replacement B at the same display path. Release observation data when presenter closes.

## Implementation acceptance R097-OPS-02

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D02.** Import only the finite read formatting façade with a factory instrumented to report every provider open. Formatting an authorized exact integer leaves provider open count zero; passing an unsupported projection returns explicit refusal with the same zero count. A consumed error buffer is released regardless of formatting.

## End-to-end schedule R102-O01-3

[Implementation schedule O01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o01) · [Step 1](../../../crates/samueldb-cli/src/commands/mod.contract.md#end-to-end-schedule-r102-o01-1) · [Step 2](../../../crates/samueldb-cli/src/commands/database.contract.md#end-to-end-schedule-r102-o01-2). Documentary acceptance only; not executed.

**O01 · Render inspection.** Project permitted immutable observation returned for incarnation 7 without exposing a writable handle. Unsupported projection or scope drift before rendering suppresses the summary and releases report-stage ownership. A rendered summary cannot be fed back as an authorized target context for incarnation 8.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Inspect report sign-off.** Bind immutable target identity/incarnation at owner and independently observe allowed finite projection bytes. Replace live target behind same name before a new command; older summary cannot grant access to new incarnation. Scope failure must emit no unrelated data and report leases return without creating any writer.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Keep Command, Preview and TypedExit as the CLI boundary; consume checked OperationReceipt only through admitted owner façades. Project scoped facts after mode classification and transfer output responsibility to caller-selected sink. No inert preview, parsed output or displayed incarnation constructs writable context; missing exact profile support refuses without importing implementation-owned provider handles.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Asking the CLI façade to render a disallowed status or exact value encoding returns scoped projection refusal without acquiring owner/write resources. If sink fails after authority completed, surface local error while retaining original disposition. A presentation-only retry uses authorized result/projection, not another command execution or reconstruction of a lost privileged grant.

## Master clause reconciliation R119 M28-007

[Pinned master clause M28-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1228-L1228) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m28-007). Reviewed-partial; design only, runtime NotRun.

Database Inspector integration consumes scoped inert read views and projects them with explicit generation and cutoff, independent of mutating CLI modes. The inspector may verify or describe data only within the admitted profile and cannot convert path visibility, catalog names or accessible backup metadata into a writer or promotion grant.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** CLI facade is optional, including CLI-MACHINE1, whereas G1-V first native typed path has its own gate. Require independently checked exact display and no provider or mutation from inspect/preview. Missing effect or projection proof disables affected adapter route; repeat fixture against changed output version, profile and exact owner binding rather than equating compile/export success with qualification.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Retain own Command, Preview, OperationReceipt projection and TypedExit over allowed client, config, core and owner adapters. Public CLI exports cannot tunnel raw transaction/security or provider handles or new OS control. Unsupported command/profile stays unavailable; inspection does not borrow a writer or infer hidden privilege from receipt bytes.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**CLI façade worksheet.** Approved inert inspection result can be rendered without owner/writer factory; request wrong incarnation or unsupported output using same printable target. Independent read-counter/format sink instrumentation must show no state mutation or public mismatched facts. Retain exact command/result version and zero late dispatch on local output failure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-16A8FC509347363FE410-813FFB0E44 | 12 | requirement_group |
| REQ-16A8FC509347363FE410-6D2BA34116 | 17 | requirement_group |
| TEST-16A8FC509347363FE410-A2E94225D0 | 22 | evidence_group |
| TEST-16A8FC509347363FE410-E3641F06A0 | 55 | evidence_group |
| TEST-16A8FC509347363FE410-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **DescribeCommand(registered command key, qualified catalog view, requested projection) → inert description or unsupported.** Resolve version and redact operational data before handing the description to a presenter. Introspecting a backup command never opens a data directory; absent restore capability stays unsupported rather than loading an optional implementation on inspection. No runtime resource outlives the description path. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for cli; bind declared sibling modules (commands, main, output), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-16A8FC509347363FE410-813FFB0E44, REQ-16A8FC509347363FE410-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: **Dependency guard:** Retain own Command, Preview, OperationReceipt projection and TypedExit over allowed client, config, core and owner adapters. Public CLI exports cannot tunnel raw transaction/security or provider handles or new OS control. Unsupported command/profile stays unavailable; inspection does not borrow a writer or infer hidden privilege from receipt bytes.; existing IDs TEST-16A8FC509347363FE410-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: **Failure decisions:** Asking the CLI façade to render a disallowed status or exact value encoding returns scoped projection refusal without acquiring owner/write resources. If sink fails after authority completed, surface local error while retaining original disposition. A presentation-only retry uses authorized result/projection, not another command execution or reconstruction of a lost privileged grant. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: **CLI façade worksheet.** Approved inert inspection result can be rendered without owner/writer factory; request wrong incarnation or unsupported output using same printable target. Independent read-counter/format sink instrumentation must show no state mutation or public mismatched facts. Retain exact command/result version and zero late dispatch on local output failure.; existing IDs TEST-16A8FC509347363FE410-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-16A8FC509347363FE410-813FFB0E44, REQ-16A8FC509347363FE410-6D2BA34116 and existing verification identifiers TEST-16A8FC509347363FE410-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Explicit public CLI façade over owned command/main/output modules.

Controlling and related design paths: [cli.md](../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-16A8FC509347363FE410-R154-01.** MUST limit public exports to owned typed command interfaces and avoid exposing private target-provider operations

**TEST-16A8FC509347363FE410-R154-01 (NotRun; verifies REQ-16A8FC509347363FE410-R154-01).** NotRun: compile against intended façade and attempt direct restore writer handle import; assert it is not publicly exportable

**REQ-16A8FC509347363FE410-R154-02.** MUST keep package import side effect free and feature qualification independent of namespace visibility

**TEST-16A8FC509347363FE410-R154-02 (NotRun; verifies REQ-16A8FC509347363FE410-R154-02).** NotRun: import CLI under default selection with diagnostics capability unavailable; assert no provider opens and capability remains unsupported

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep parsed command descriptors and bounded presentation types as the crate's only documented public routes, with dispatch encapsulated behind a selected capability. Exposing a type must not imply runtime construction of provider handles, or grant operation admission by importing it.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [mod.contract.md](commands/mod.contract.md) · [output.contract.md](output.contract.md).

**REQ-16A8FC509347363FE410-R193-01.** Namespace eligibility and operation admission are independent.

**TEST-16A8FC509347363FE410-R193-01 (NotRun; verifies REQ-16A8FC509347363FE410-R193-01).** Import the documented route in a hypothetical disabled-profile build; importing triggers no host I/O and constructing a command descriptor gives no owner activation; private provider handle remains inaccessible.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact selected public export inventory and safe graph/profile closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Select only catalog modules and output descriptor under cli0-catalog. One typed inspect route receives borrowed tokens, parser classifies, leaf builds immutable static descriptor, output converts to local presentation value. No public command execution, host opener or CLI main. Empty/default and live command profiles do not activate this selection.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](commands/backup.contract.md) · [cluster.contract.md](commands/cluster.contract.md) · [database.contract.md](commands/database.contract.md) · [diagnostics.contract.md](commands/diagnostics.contract.md) · [query.contract.md](commands/query.contract.md) · [restore.contract.md](commands/restore.contract.md) · [schema.contract.md](commands/schema.contract.md) · [status.contract.md](commands/status.contract.md) · [user.contract.md](commands/user.contract.md) · [mod.contract.md](commands/mod.contract.md) · [output.contract.md](output.contract.md).

**REQ-16A8FC509347363FE410-R195-01.** The selected façade MUST expose only catalogue shape, never owner-operation handle.

**TEST-16A8FC509347363FE410-R195-01 (NotRun; verifies REQ-16A8FC509347363FE410-R195-01).** Known valid group produces typed descriptor; attempt to use descriptor to open/apply has no reachable interface. Inspect actual graph after implementation; no main, provider, external effects.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-16A8FC509347363FE410-R196-01.** Preserve exact approved role crates/samueldb-cli/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-16A8FC509347363FE410-R196-01 (NotRun; verifies REQ-16A8FC509347363FE410-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/lib.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 uses the exact already-approved CLI0 typed catalog facade, with same public operation-free descriptor and no additional dependency. Binary is the consumer, but this crate remains independent of OS stdin, stdout and process lifetime.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [mod.contract.md](commands/mod.contract.md) · [backup.contract.md](commands/backup.contract.md) · [cluster.contract.md](commands/cluster.contract.md) · [database.contract.md](commands/database.contract.md) · [diagnostics.contract.md](commands/diagnostics.contract.md) · [query.contract.md](commands/query.contract.md) · [restore.contract.md](commands/restore.contract.md) · [schema.contract.md](commands/schema.contract.md) · [status.contract.md](commands/status.contract.md) · [user.contract.md](commands/user.contract.md) · [output.contract.md](output.contract.md) · [main.contract.md](main.contract.md) · [295-p067-cli-machine-output.md](../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-16A8FC509347363FE410-R196-02.** CLI1 inherited lib role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-16A8FC509347363FE410-R196-02 (NotRun; verifies REQ-16A8FC509347363FE410-R196-02).** CLI1-INHERIT-lib: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Selected CLI0 catalogue library

**REQ-16A8FC509347363FE410-R235-01.** Default off, only named existing catalogue parser/static descriptor modules, no dependency or operational effect. CLI1 is separate explicit bin feature requiring CLI0; library exposes no sink or actual dispatch.

**TEST-16A8FC509347363FE410-R235-01 (NotRun; verifies REQ-16A8FC509347363FE410-R235-01).** All nine fixtures actual selected library plus native bin tests under separate selector.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
