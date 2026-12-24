---
document_id: "SDB-DOC-42C88C72F748FAF93247"
title: "Rust contract: crates/samueldb-migration/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/lib.contract.md"
implementation_path: "crates/samueldb-migration/src/lib.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-42C88C72F748FAF93247-813FFB0E44","REQ-42C88C72F748FAF93247-6D2BA34116","REQ-42C88C72F748FAF93247-R154-01","REQ-42C88C72F748FAF93247-R154-02","REQ-42C88C72F748FAF93247-R193-01","REQ-42C88C72F748FAF93247-R195-01","REQ-42C88C72F748FAF93247-R196-01","REQ-42C88C72F748FAF93247-R196-02"]
test_ids: ["TEST-42C88C72F748FAF93247-A2E94225D0","TEST-42C88C72F748FAF93247-55116AEEF9","TEST-42C88C72F748FAF93247-66BC268FF8","TEST-42C88C72F748FAF93247-R154-01","TEST-42C88C72F748FAF93247-R154-02","TEST-42C88C72F748FAF93247-R193-01","TEST-42C88C72F748FAF93247-R195-01","TEST-42C88C72F748FAF93247-R196-01","TEST-42C88C72F748FAF93247-R196-02"]
referenced_requirement_ids: ["F27","F58","F61","F64"]
prior_document_sha256: "f08baf32076b2255da1423d88d27176b7dfdcb08c075e1afeaa1d3804ae48cc2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1646acac701b09f77fbda4c37cb59c2eed3e4016674212dbebebe2fde6d71335"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-42C88C72F748FAF93247-813FFB0E44","REQ-42C88C72F748FAF93247-6D2BA34116"],"dependency":["TEST-42C88C72F748FAF93247-66BC268FF8"],"verification":["TEST-42C88C72F748FAF93247-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-42C88C72F748FAF93247-R154-01","test":"TEST-42C88C72F748FAF93247-R154-01","status":"NotRun"},{"requirement":"REQ-42C88C72F748FAF93247-R154-02","test":"TEST-42C88C72F748FAF93247-R154-02","status":"NotRun"},{"requirement":"REQ-42C88C72F748FAF93247-R193-01","test":"TEST-42C88C72F748FAF93247-R193-01","status":"NotRun"},{"requirement":"REQ-42C88C72F748FAF93247-R195-01","test":"TEST-42C88C72F748FAF93247-R195-01","status":"NotRun"},{"requirement":"REQ-42C88C72F748FAF93247-R196-01","test":"TEST-42C88C72F748FAF93247-R196-01","status":"NotRun"},{"requirement":"REQ-42C88C72F748FAF93247-R196-02","test":"TEST-42C88C72F748FAF93247-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure independent movement-plan scope approval pending. Actual AP1 typed import, destination publication, writer fence/reverse operational history held."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/lib.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F27](../../../docs/implementation/features/F27.md), [F58](../../../docs/implementation/features/F58.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for migration; bind declared sibling modules (branch_merge, compatibility, executor, mapping_plan, migration, planner, portable_archive, rollback, validator), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Keep inert review plans and transaction-submitted migration requests distinct. A digest of a preview is not a grant and a successful archive inspection is not schema publication. The façade must deny apply without the current owner evidence even when called in process by a privileged adapter.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

MigrationSurface exposes read-only validation, scoped apply and original-operation resolution as independent entry points. A plan object or its digest cannot call apply without a separately proven grant. Under unsupported profile preview may inspect only where qualified, and apply refuses before writer open. A previous successful inspection does not persist future authority.

## Paired interface R092 · R14

[Integration rule R14](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r14) · [Counterpart](../../../crates/samueldb-ingestion/src/pipeline.contract.md).

R14 consumer of ingestion/src/pipeline: expose plan inspection, apply and resolution as distinct authority operations. Bind private ingest evidence only to exact reviewed plan, target scope and applicable stage generation. Worker returning all currently available rows with missing last member cannot trigger migration activation, and receipt resolution does not re-run pipelines.

## Implementation acceptance R097-ROOT-16

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D16. Authorized preview under source epoch 12 emits inert candidate and sanitized progress. Revoke apply permission before submission while maintaining inspect permission. Preview remains previously observed but owning writer is never opened on denied apply, and original epoch stays 12. A separately authorized prepared apply with unchanged predecessor can later produce one authoritative transition; file-level import success does not itself change routes.

## End-to-end schedule R102-T05-3

[Implementation schedule T05](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t05) · [Step 1](../../../crates/samueldb-ingestion/src/lib.contract.md#end-to-end-schedule-r102-t05-1) · [Step 2](../../../crates/samueldb-ingestion/src/pipeline.contract.md#end-to-end-schedule-r102-t05-2). Documentary acceptance only; not executed.

T05 · Step 3 of 3. Consume exact completed staged evidence at a pinned comparable cut only for an authorized migration request, not an ingest success status alone. A verified matching control supports cutover consideration after separate fence/reconciliation; negative cannot mutate current target/root, resume under another job, or publish success from a partial evidence set.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

In R102-T05 compare the authoritative target root and issued decisions before and after receiving a stage with missing batch evidence. A successful intake report is not reconciliation proof; require exact comparable cut and separate current authority. Independently verify that no target publication, cutover or success receipt occurs without both kinds of evidence.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require intake's complete private batch evidence and the reconciliation owner's exact comparable cut before offering a target publication candidate. Independently recheck current authority at the target owner before any exposure, cutover or success receipt. Missing batch proof or mismatched cut stops at private stage, even if public intake previously reported success.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: exposed planner and validation results can describe and verify private migration candidate scope but cannot mint destination writer authority or imply installed parity. Absent scope/capability refuses before target mutation; uncertain install remains same owner operation and original proof rather than callable alternate convenience method. Drain known-private scratch only; a fresh plan is legitimate only after exact original disposition and current authorization are established.

## Master clause reconciliation R120 M39-190

[Pinned master clause M39-190](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2707-L2707) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-190). Reviewed-partial; design only, runtime NotRun.

Expose migration-tool planning, validation and scoped execution as separate operations. A preview or checked comparison returns only the corresponding private candidate evidence and cannot mint a destination writer. A missing current grant or unresolved original publication stops a convenience route instead of silently invoking a different install mode or deleting proof.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Migration planning, validation, AP1 candidate intake and cutover have distinct authority gates; first G1-V and later D1C do not imply the latter features. If a preview or positive comparison opens a target writer or reports installed parity, block release. Retain only independently qualified inert routes; requalify the explicit intended mode and target authority before enabling effects.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Expose plan, reconciliation report and staged progress through the permitted ingestion, backup, catalog, security, transaction, core and error seams; qualified AP1 bytes are the explicit archive-format exception. Do not introduce a direct storage/WAL or provider-open fallback. Missing destination admission or unresolved original publication leaves only private/scoped results, without a substitute route that mints writer authority.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Run compare-only against two authorized logical migration scopes with known comparable cuts, then submit a valid-looking stage missing exact target publication authority. Require an inert report in the positive comparison and zero writer opens, root switches or receipts from the rejected effect route. Preserve role-stamped façade outputs, allowlisted mode/factory traces and independent target-owner counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-42C88C72F748FAF93247-813FFB0E44 | 12 | requirement_group |
| REQ-42C88C72F748FAF93247-6D2BA34116 | 17 | requirement_group |
| TEST-42C88C72F748FAF93247-A2E94225D0 | 22 | evidence_group |
| TEST-42C88C72F748FAF93247-55116AEEF9 | 55 | evidence_group |
| TEST-42C88C72F748FAF93247-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: MigrationSurface exposes read-only validation, scoped apply and original-operation resolution as independent entry points. A plan object or its digest cannot call apply without a separately proven grant. Under unsupported profile preview may inspect only where qualified, and apply refuses before writer open. A previous successful inspection does not persist future authority. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for migration; bind declared sibling modules (branch_merge, compatibility, executor, mapping_plan, migration, planner, portable_archive, rollback, validator), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-42C88C72F748FAF93247-813FFB0E44, REQ-42C88C72F748FAF93247-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Expose plan, reconciliation report and staged progress through the permitted ingestion, backup, catalog, security, transaction, core and error seams; qualified AP1 bytes are the explicit archive-format exception. Do not introduce a direct storage/WAL or provider-open fallback. Missing destination admission or unresolved original publication leaves only private/scoped results, without a substitute route that mints writer authority.; existing IDs TEST-42C88C72F748FAF93247-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Failure decision: exposed planner and validation results can describe and verify private migration candidate scope but cannot mint destination writer authority or imply installed parity. Absent scope/capability refuses before target mutation; uncertain install remains same owner operation and original proof rather than callable alternate convenience method. Drain known-private scratch only; a fresh plan is legitimate only after exact original disposition and current authorization are established […] | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Run compare-only against two authorized logical migration scopes with known comparable cuts, then submit a valid-looking stage missing exact target publication authority. Require an inert report in the positive comparison and zero writer opens, root switches or receipts from the rejected effect route. Preserve role-stamped façade outputs, allowlisted mode/factory traces and independent target-owner counters.; existing IDs TEST-42C88C72F748FAF93247-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-42C88C72F748FAF93247-813FFB0E44, REQ-42C88C72F748FAF93247-6D2BA34116 and existing verification identifiers TEST-42C88C72F748FAF93247-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inert migration facade exposes scoped plans, mapping results, staged execution and reconciliation only.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [planner.contract.md](planner.contract.md) · [executor.contract.md](executor.contract.md).

### Normative behaviour and paired acceptance

**REQ-42C88C72F748FAF93247-R154-01.** Public facade MUST separate dry-run planning from any effect-capable operation.

**TEST-42C88C72F748FAF93247-R154-01 (NotRun; verifies REQ-42C88C72F748FAF93247-R154-01).** NotRun: Invoke plan inspection with no execution grant; assert no namespace stage or writer movement.

**REQ-42C88C72F748FAF93247-R154-02.** Public facade MUST refuse unsupported format or unqualified migration feature rather than bypass through storage-native.

**TEST-42C88C72F748FAF93247-R154-02 (NotRun; verifies REQ-42C88C72F748FAF93247-R154-02).** NotRun: Request unavailable physical conversion; no direct native writer handle or fallback migration.

### Applicability and remaining decisions

Migration facade is independent from storage and auth authorities.

**Open before D4:** Rust export and qualified profile checks remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Facade separates preview, validation, execution and rollback request families. A role permitted to enumerate formats or map a preview cannot construct executable migration authority. The facade must not open native/provider roots on enumeration, and unsupported format selection is an explicit non-admission rather than implicit “best effort” conversion.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [compatibility.contract.md](compatibility.contract.md).

**REQ-42C88C72F748FAF93247-R193-01.** Migration facade MUST NOT convert preview or read-only archive capability into a write or rollback permission.

**TEST-42C88C72F748FAF93247-R193-01 (NotRun; verifies REQ-42C88C72F748FAF93247-R193-01).** Obtain a qualified preview token and try to call Apply or Rollback using only that token; no target writer acquisition or stage mutation. Enumerate supported profiles and assert no provider open performed.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Default-off eight selected roles and Error direct normal edge only; expose verified private plan/transform/validate and separate three-way merge decision. No unverified constructor, actual archive import/restore, writer, rollback, durable job or branch publisher. Computational limits are caller-supplied preheld buffer cardinality and finite checked work, no duplicate global Resource authority. Positive exact synthetic mapped fixture and branch proposal, no public serialization or data-model type claim. All actual graph/build/runtime NotRun.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [migration.contract.md](migration.contract.md) · [branch_merge.contract.md](branch_merge.contract.md).

**REQ-42C88C72F748FAF93247-R195-01.** Facade MUST expose complete positive scoped private mapping and merge proposals while preserving actual effect authority outside cell.

**TEST-42C88C72F748FAF93247-R195-01 (NotRun; verifies REQ-42C88C72F748FAF93247-R195-01).** MP-09: selected fixture gives MP-05/08, no API turning Verified into writable target or branch root; default namespace no provider. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-42C88C72F748FAF93247-R196-01.** Preserve exact approved role crates/samueldb-migration/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-42C88C72F748FAF93247-R196-01 (NotRun; verifies REQ-42C88C72F748FAF93247-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/lib.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Separate proposed mig-moveplan-v1 selects lib/portable_archive/rollback only and Error, independent of approved mig-plan-v1. Positive pure exact inventory movement proposal and reversible synthetic post-cut row plan, no actual target mutation, writer, AP1 codec or provider; caller owns original measured inputs and moved preheld output buffers, finite work. No actual operational authorization, public combined feature activation or actual rollback. Exact narrow candidate does not weaken previously approved mapping/merge.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md).

**REQ-42C88C72F748FAF93247-R196-02.** MIG-MOVEPLAN facade MUST keep complete private proposals distinct from real migration and prior isolated mig-plan-v1.

**TEST-42C88C72F748FAF93247-R196-02 (NotRun; verifies REQ-42C88C72F748FAF93247-R196-02).** MM-01: exact selected movement/reverse fixture positive private report; no writer, default inactive and no combined previous graph activation. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure independent movement-plan scope approval pending. Actual AP1 typed import, destination publication, writer fence/reverse operational history held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-42C88C72F748FAF93247-R234-FIXTURE-01.** Separate default-off mig-plan-v1 and mig-moveplan-v1, reject feature union; single Error-only normal edge, exact local source graph, only inert fixture proposals. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-42C88C72F748FAF93247-R234-FIXTURE-01 (NotRun in design; verifies REQ-42C88C72F748FAF93247-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
