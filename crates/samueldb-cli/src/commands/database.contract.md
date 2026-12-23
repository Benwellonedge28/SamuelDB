---
document_id: "SDB-DOC-19357D97211ADEF49ECF"
title: "Rust contract: crates/samueldb-cli/src/commands/database.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/database.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/database.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/database.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-19357D97211ADEF49ECF-813FFB0E44","REQ-19357D97211ADEF49ECF-6D2BA34116","REQ-19357D97211ADEF49ECF-R154-01","REQ-19357D97211ADEF49ECF-R154-02","REQ-19357D97211ADEF49ECF-R193-01","REQ-19357D97211ADEF49ECF-R195-01","REQ-19357D97211ADEF49ECF-R196-01","REQ-19357D97211ADEF49ECF-R196-02","REQ-19357D97211ADEF49ECF-R235-01"]
test_ids: ["TEST-19357D97211ADEF49ECF-A2E94225D0","TEST-19357D97211ADEF49ECF-8B424E012D","TEST-19357D97211ADEF49ECF-988B5DEC8E","TEST-19357D97211ADEF49ECF-R154-01","TEST-19357D97211ADEF49ECF-R154-02","TEST-19357D97211ADEF49ECF-R193-01","TEST-19357D97211ADEF49ECF-R195-01","TEST-19357D97211ADEF49ECF-R196-01","TEST-19357D97211ADEF49ECF-R196-02","TEST-19357D97211ADEF49ECF-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "a79ce7439d6b1ad106a6712223a7473e7c8d9c2b088a088f1fd02cdf4de3aca1"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fca48fceee6efe7cfe4de74331f9088930611bea97b866f069373e23cd8503bb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-19357D97211ADEF49ECF-813FFB0E44","REQ-19357D97211ADEF49ECF-6D2BA34116"],"dependency":["TEST-19357D97211ADEF49ECF-988B5DEC8E"],"verification":["TEST-19357D97211ADEF49ECF-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-19357D97211ADEF49ECF-R154-01","test":"TEST-19357D97211ADEF49ECF-R154-01","status":"NotRun"},{"requirement":"REQ-19357D97211ADEF49ECF-R154-02","test":"TEST-19357D97211ADEF49ECF-R154-02","status":"NotRun"},{"requirement":"REQ-19357D97211ADEF49ECF-R193-01","test":"TEST-19357D97211ADEF49ECF-R193-01","status":"NotRun"},{"requirement":"REQ-19357D97211ADEF49ECF-R195-01","test":"TEST-19357D97211ADEF49ECF-R195-01","status":"NotRun"},{"requirement":"REQ-19357D97211ADEF49ECF-R196-01","test":"TEST-19357D97211ADEF49ECF-R196-01","status":"NotRun"},{"requirement":"REQ-19357D97211ADEF49ECF-R196-02","test":"TEST-19357D97211ADEF49ECF-R196-02","status":"NotRun"},{"requirement":"REQ-19357D97211ADEF49ECF-R235-01","test":"TEST-19357D97211ADEF49ECF-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact command and target composition interfaces, actual recovery readiness mapping."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/database.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/database.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved configuration, provider registry and authority evidence → composed ready façade/entry point

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or not ready until recovery qualifies; no business decisions in launcher

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupted readiness never accepts writes early
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Validate mutations against immutable database identity and expected writer incarnation. If the same path is reopened under a new incarnation before dispatch, reject the old request rather than rerouting it.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M26-002](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m26-002).

Report stored format identity from verified open evidence separately from the binary's maximum format. A binary that understands newer formats cannot rewrite old metadata during inspect; unsupported major format refuses normal open without substituting development storage.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**InspectDatabaseOpen(exact target identity, approved inspection profile, expected format set) → read-only summary or explicit incompatibility.** Verify opened identity/format before rendering and release its handle afterward. Supported old format can be inspected with no rewrite; discovering an unsupported critical format must not trigger an automatic upgrade or new data root.

## Paired interface R092 · U02

[Integration rule U02](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u02) · [Counterpart](../../../../crates/samueldb-cli/src/lib.contract.md).

**U02 producer → CLI Library (crates/samueldb-cli/src/lib.rs).** Return inert DatabaseInspection bound to exact target identity, writer incarnation if authorized, and stored format evidence. The inspected locator or display label is not a writable handle. If the root is identified but format is unsupported, report only allowed incompatibility and close inspected resources.

## Implementation acceptance R096-OPS-04

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C04.** Two target directories point to different immutable database identities with equal display names; exact matching read-only inspect returns supported stored format for the approved ID. Swap the opened database after selection: owner evidence mismatch refuses before returning an unrelated summary or writing either directory. The original inspect grant must not open a writer.

## End-to-end schedule R102-O01-2

[Implementation schedule O01](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o01) · [Step 1](../../../../crates/samueldb-cli/src/commands/mod.contract.md#end-to-end-schedule-r102-o01-1) · [Step 3](../../../../crates/samueldb-cli/src/lib.contract.md#end-to-end-schedule-r102-o01-3). Documentary acceptance only; not executed.

**O01 · Inspect exact target.** Given normalized Inspect and authorized target A at incarnation 7, open one checked read-only owner view and return its format/profile evidence. Switch opened target to incarnation 8 after selection in the negative run: disclose no unrelated summary, perform zero writes and dispose the read lease. Display path equality is insufficient.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Database inspection sign-off.** Observe exact opened database identity, format and read-only lease at the lifecycle owner, with requested redacted output scoped independently. Substitute an incarnation with same display path after lookup; assert no unrelated description, zero writer opens and no live inspection handle after failure. A displayed name alone cannot qualify identity.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Use verified existing core DatabaseHandle identity and qualified profile evidence before opening an inspection view; feed only scoped format/readiness facts to CLI output. A file path, display label or prior incarnation is not authority. Incompatible open or missing lifecycle evidence remains a typed refusal; no opportunistic writer, default database, migration or weaker storage profile.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Immutable target or incarnation mismatch at read-only inspect refuses with no unrelated summary and closes acquired inspection view. Unsupported stored format supplies no default new-open or upgrade; repair requires explicitly authorized owner route and compatible profile. A display path retained after refusal cannot bind a writer to a replacement database.

## Master clause reconciliation R118 M26-002

[Pinned master clause M26-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1182-L1182) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m26-002). Reviewed-partial; design only, runtime NotRun.

Display persistent encoding generation separately from logical catalog revision and runtime executable compatibility. Inspect must stay read-only when old bytes remain readable; inability to read unknown critical parts is not permission to recreate a default empty store. Version change requires separately permitted qualified owner migration/rollback path; embedded volatile evidence cannot attest persistent format support.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Database inspect/create/apply modes qualify separately from G1-V core access. Verified exact target/incarnation and read-only controls may permit inspection without qualifying creation, migration or hosted startup. Unverified or unknown format view remains unsupported; do not open/overwrite/default new store merely because a legacy label parses. Requalify the precise owner mode.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Use admitted core handle and config/client inspection evidence under existing CLI edges. No direct storage, recovery or catalog import to bypass read-only open or construct writer identity from path. Missing exact owner/profile view means refuse inspection or show scoped unavailable evidence, never create replacement database or open a weaker store.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Inspection evidence worksheet.** Two inert local fixture databases share display locator text but have distinct incarnation IDs and format evidence. Verify that authorized read-only inspection returns actual matching owner facts; interleave replacement before view acquisition and require refusal/zero wrong-target disclosure. Independently capture owner view/pin and writer-open counters. Keep exact fixture identity and projection evidence, not raw unrelated catalog rows.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-19357D97211ADEF49ECF-813FFB0E44 | 12 | requirement_group |
| REQ-19357D97211ADEF49ECF-6D2BA34116 | 17 | requirement_group |
| TEST-19357D97211ADEF49ECF-A2E94225D0 | 22 | evidence_group |
| TEST-19357D97211ADEF49ECF-8B424E012D | 61 | evidence_group |
| TEST-19357D97211ADEF49ECF-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **InspectDatabaseOpen(exact target identity, approved inspection profile, expected format set) → read-only summary or explicit incompatibility.** Verify opened identity/format before rendering and release its handle afterward. Supported old format can be inspected with no rewrite; discovering an unsupported critical format must not trigger an automatic upgrade or new data root. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities; existing IDs REQ-19357D97211ADEF49ECF-813FFB0E44, REQ-19357D97211ADEF49ECF-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: **Dependency guard:** Use admitted core handle and config/client inspection evidence under existing CLI edges. No direct storage, recovery or catalog import to bypass read-only open or construct writer identity from path. Missing exact owner/profile view means refuse inspection or show scoped unavailable evidence, never create replacement database or open a weaker store.; existing IDs TEST-19357D97211ADEF49ECF-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: **Failure decisions:** Immutable target or incarnation mismatch at read-only inspect refuses with no unrelated summary and closes acquired inspection view. Unsupported stored format supplies no default new-open or upgrade; repair requires explicitly authorized owner route and compatible profile. A display path retained after refusal cannot bind a writer to a replacement database. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: **Inspection evidence worksheet.** Two inert local fixture databases share display locator text but have distinct incarnation IDs and format evidence. Verify that authorized read-only inspection returns actual matching owner facts; interleave replacement before view acquisition and require refusal/zero wrong-target disclosure. Independently capture owner view/pin and writer-open counters. Keep exact fixture identity and projection evidence, not raw unrelated catalog rows.; existing IDs TEST-19357D97211ADEF49ECF-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-19357D97211ADEF49ECF-813FFB0E44, REQ-19357D97211ADEF49ECF-6D2BA34116 and existing verification identifiers TEST-19357D97211ADEF49ECF-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Database command adapter with lifecycle and recovery gate of owning database authority.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-19357D97211ADEF49ECF-R154-01.** MUST refuse operations requiring readiness until owning recovery gate proves the selected target is ready without writing directly behind engine

**TEST-19357D97211ADEF49ECF-R154-01 (NotRun; verifies REQ-19357D97211ADEF49ECF-R154-01).** NotRun: simulate an interrupted recovery with a live process, invoke database write command and assert no owner mutation dispatch

**REQ-19357D97211ADEF49ECF-R154-02.** MUST bind the selected configuration and qualified provider without substituting another target or treating unsupported as operational

**TEST-19357D97211ADEF49ECF-R154-02 (NotRun; verifies REQ-19357D97211ADEF49ECF-R154-02).** NotRun: request database target A with unavailable provider while B is available; assert typed refusal without opening B

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate a target's effective configured profile, composition eligibility and current owner readiness in the database command descriptor. A status-only request may present qualified partial observations without opening a writer; executing an operation refers to the same target's fresh readiness evidence.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [config.contract.md](../../../samueldb-config/src/config.contract.md) · [reload.contract.md](../../../samueldb-config/src/reload.contract.md).

**REQ-19357D97211ADEF49ECF-R193-01.** Readiness failure must not become target selection or implicit launch.

**TEST-19357D97211ADEF49ECF-R193-01 (NotRun; verifies REQ-19357D97211ADEF49ECF-R193-01).** Configured A is eligible but recovery is incomplete; B is Ready. Inspect A reports its state; write to A fails before writer admission; no access to B.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact command and target composition interfaces, actual recovery readiness mapping..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator database, exact ordered mode enum list [Inspect, Open, Create], capability category TargetComposition, executable=false. For successful catalog parse of database describe return that descriptor; no external inputs beyond the already parsed group. Open and Create remain distinct; catalog descriptor neither creates nor opens target. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-19357D97211ADEF49ECF-R195-01.** The database static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-19357D97211ADEF49ECF-R195-01 (NotRun; verifies REQ-19357D97211ADEF49ECF-R195-01).** Fixture database describe returns [Inspect, Open, Create] and TargetComposition; executable=false; database apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/database.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-19357D97211ADEF49ECF-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/database.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-19357D97211ADEF49ECF-R196-01 (NotRun; verifies REQ-19357D97211ADEF49ECF-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/database.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing database group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-19357D97211ADEF49ECF-R196-02.** CLI1 inherited commands/database role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-19357D97211ADEF49ECF-R196-02 (NotRun; verifies REQ-19357D97211ADEF49ECF-R196-02).** CLI1-INHERIT-commands-database: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static database catalogue descriptor

**REQ-19357D97211ADEF49ECF-R235-01.** Only the selected closed database group maps to TargetComposition and exact ordered Inspect/Open/Create mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-19357D97211ADEF49ECF-R235-01 (NotRun; verifies REQ-19357D97211ADEF49ECF-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including database, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
