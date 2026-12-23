---
document_id: "SDB-DOC-D2B574B8A0CB694A8B39"
title: "Rust contract: crates/samueldb-migration/src/migration.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/migration.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/migration.contract.md"
implementation_path: "crates/samueldb-migration/src/migration.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D2B574B8A0CB694A8B39-813FFB0E44","REQ-D2B574B8A0CB694A8B39-6D2BA34116","REQ-D2B574B8A0CB694A8B39-R154-01","REQ-D2B574B8A0CB694A8B39-R154-02","REQ-D2B574B8A0CB694A8B39-R193-01","REQ-D2B574B8A0CB694A8B39-R195-01","REQ-D2B574B8A0CB694A8B39-R196-01"]
test_ids: ["TEST-D2B574B8A0CB694A8B39-A2E94225D0","TEST-D2B574B8A0CB694A8B39-FEAEA5B23F","TEST-D2B574B8A0CB694A8B39-66BC268FF8","TEST-D2B574B8A0CB694A8B39-R154-01","TEST-D2B574B8A0CB694A8B39-R154-02","TEST-D2B574B8A0CB694A8B39-R193-01","TEST-D2B574B8A0CB694A8B39-R195-01","TEST-D2B574B8A0CB694A8B39-R196-01"]
referenced_requirement_ids: ["F27","F58","F61","F64"]
prior_document_sha256: "77a7f12a979084e0d7dbeed42085b28620ff31a49bd16516b579f91d364bd4cf"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "314ed1d9581306936fed3fe53945c1e63c070a8774c5eb21f0a5233325e04f63"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D2B574B8A0CB694A8B39-813FFB0E44","REQ-D2B574B8A0CB694A8B39-6D2BA34116"],"dependency":["TEST-D2B574B8A0CB694A8B39-66BC268FF8"],"verification":["TEST-D2B574B8A0CB694A8B39-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-D2B574B8A0CB694A8B39-R154-01","test":"TEST-D2B574B8A0CB694A8B39-R154-01","status":"NotRun"},{"requirement":"REQ-D2B574B8A0CB694A8B39-R154-02","test":"TEST-D2B574B8A0CB694A8B39-R154-02","status":"NotRun"},{"requirement":"REQ-D2B574B8A0CB694A8B39-R193-01","test":"TEST-D2B574B8A0CB694A8B39-R193-01","status":"NotRun"},{"requirement":"REQ-D2B574B8A0CB694A8B39-R195-01","test":"TEST-D2B574B8A0CB694A8B39-R195-01","status":"NotRun"},{"requirement":"REQ-D2B574B8A0CB694A8B39-R196-01","test":"TEST-D2B574B8A0CB694A8B39-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/migration.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/migration.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F27](../../../docs/implementation/features/F27.md), [F58](../../../docs/implementation/features/F58.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified source/target versions and exact mappings → staged migration job plus manifest

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pin source, dry-run constraints and evidence, publish under scoped validated frontier/fence

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StalePlan or Corrupt; preserve original on failure

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Kill cutover before and after fence, no simultaneous writer or duplicate operation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Bind proposal digest, source cut and intended target. After crash between authoritative cutover and local acknowledgment, resolve the original scoped apply identity rather than dispatching a second cutover from stale staging.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResumeMigration accepts original intent plus durable transition evidence and separately named target; isolate unfinished private stages. Resolve authority disposition first; if unresolved, no second cutover. If known pending and resumable, resume only proved ordered stage boundaries under current grant. Fixture same key with changed proposal digest refuses before publication despite equal destination display name.

## Paired interface R093 · R05

[Integration rule R05](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r05) · [Counterpart](../../../crates/samueldb-migration/src/executor.contract.md).

R05 workflow paired with migration/src/executor: issue frozen, approved bounded intention plus original canonical scope/digest and precise predecessor. A plan job ID gates progress display only. Before invoking effect, resolve any previous possible dispatch through owner using original identity, then bind exact remaining private steps. Late reply from earlier job attempt cannot move this candidate's progress or rebase expected predecessor.

## Implementation acceptance R094-ROOT-22

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-22. Use one mutable target label mapped to exact authorized immutable identity A at proposal, then replace display alias mapping with B before apply. Require stale mismatch or refusal to rebind: zero B writes; original plan is valid only under its own frozen approved target proof. Lost reply after accepted A cutover resolves against original intent; verify effect count one and exact committed successor.

## End-to-end schedule R101-T04-3

[Implementation schedule T04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t04) · [Step 1](../../../crates/samueldb-migration/src/portable_archive.contract.md#end-to-end-schedule-r101-t04-1) · [Step 2](../../../crates/samueldb-migration/src/planner.contract.md#end-to-end-schedule-r101-t04-2). Documentary acceptance only; not executed.

T04 · Step 3 of 3. Stage under separately approved target authority; advance the target schema to 6 before the commit gate in negative control. Close only private staging and retain original source and evidence; no new target data or receipt is published. Stable-generation positive may publish only after its independently verified fence and reconciliation.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T04 pause with private staging owned and let the target roll to generation 6. Save old and new target ownership and publication count independently of the staged job's report. The stale negative has no new target data or live receipt and no leaked private stage, while the source and unrelated target holdings remain. An empty error payload alone cannot pass.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Only build execution after verified source/target contracts and an approved mapping plan exist. Pin source lineage and current destination identity, prepare private staged manifest, and let the owner revalidate the exact comparable frontier and scope before adopting. A stale or incompatible plan leaves the original intact and must not quietly rebind to a new schema or copy.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: successful dry run and verified private job can proceed to fenced cutover attempt, not complete transfer. Known refusal before owner publication leaves current target and source unchanged; an uncertain handoff preserves exact operation, target manifest/fence and both needed pin sets. Resolve through the target owner before another write or cutover, and clean only proved unadopted stages without resetting original receipt history.

## Master clause reconciliation R120 M13-007

[Pinned master clause M13-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L680-L680) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m13-007). Reviewed-partial; design only, runtime NotRun.

For migration of a persistent storage representation, stage the approved target privately and verify authoritative comparison evidence before requesting fenced cutover. Preserve original operation identity, source and target lineage and protection for both required histories if handoff is uncertain. A dry run or valid manifest alone does not authorize opening the new writer.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

A persistent-format migration requires compatible exact cuts, qualified target stage and independently witnessed fenced cutover with preserved original operation identity. Dry-run success or readable target bytes cannot certify the writer switch; uncertain adoption without provenance blocks release. Leave cutover disabled, protect both needed histories and reconcile original owner evidence before requalifying the changed profile.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use allowed backup and catalog/core evidence for comparable source and target cuts, ingestion for typed private staging and transaction/security for the fenced publish and original disposition. Do not import raw WAL, storage or replication to reconstruct a target decision. If exact cut, fence or owner result is absent, retain required histories and stop new cutover work.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Begin with a verified source cut and a private target candidate. At a hooked cutover pause, inspect that source still serves and target has no writer. Drop the response after authority may adopt the target: retain operation identity and both needed histories until the owning fence and receipt prove disposition. Review independent route/writer history, held pins and original terminal lookup rather than intake status.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L83: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D2B574B8A0CB694A8B39-813FFB0E44 | 12 | requirement_group |
| REQ-D2B574B8A0CB694A8B39-6D2BA34116 | 17 | requirement_group |
| TEST-D2B574B8A0CB694A8B39-A2E94225D0 | 22 | evidence_group |
| TEST-D2B574B8A0CB694A8B39-FEAEA5B23F | 55 | evidence_group |
| TEST-D2B574B8A0CB694A8B39-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: ResumeMigration accepts original intent plus durable transition evidence and separately named target; isolate unfinished private stages. Resolve authority disposition first; if unresolved, no second cutover. If known pending and resumable, resume only proved ordered stage boundaries under current grant. Fixture same key with changed proposal digest refuses before publication despite equal destination display name. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Pin source, dry-run constraints and evidence, publish under scoped validated frontier/fence; existing IDs REQ-D2B574B8A0CB694A8B39-813FFB0E44, REQ-D2B574B8A0CB694A8B39-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Use allowed backup and catalog/core evidence for comparable source and target cuts, ingestion for typed private staging and transaction/security for the fenced publish and original disposition. Do not import raw WAL, storage or replication to reconstruct a target decision. If exact cut, fence or owner result is absent, retain required histories and stop new cutover work.; existing IDs TEST-D2B574B8A0CB694A8B39-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Failure decision: successful dry run and verified private job can proceed to fenced cutover attempt, not complete transfer. Known refusal before owner publication leaves current target and source unchanged; an uncertain handoff preserves exact operation, target manifest/fence and both needed pin sets. Resolve through the target owner before another write or cutover, and clean only proved unadopted stages without resetting original receipt history. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Begin with a verified source cut and a private target candidate. At a hooked cutover pause, inspect that source still serves and target has no writer. Drop the response after authority may adopt the target: retain operation identity and both needed histories until the owning fence and receipt prove disposition. Review independent route/writer history, held pins and original terminal lookup rather than intake status.; existing IDs TEST-D2B574B8A0CB694A8B39-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D2B574B8A0CB694A8B39-813FFB0E44, REQ-D2B574B8A0CB694A8B39-6D2BA34116 and existing verification identifiers TEST-D2B574B8A0CB694A8B39-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified source/target versions, mapping and scope -> staged migration lifecycle/job and one owner-published manifest.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [planner.contract.md](planner.contract.md) · [executor.contract.md](executor.contract.md).

### Normative behaviour and paired acceptance

**REQ-D2B574B8A0CB694A8B39-R154-01.** Migration job MUST preserve immutable source identity across dry run and execution, refusing changed source frontier without qualified replay evidence.

**TEST-D2B574B8A0CB694A8B39-R154-01 (NotRun; verifies REQ-D2B574B8A0CB694A8B39-R154-01).** NotRun: Advance source beyond pinned plan without covered replay; no cutover authorization.

**REQ-D2B574B8A0CB694A8B39-R154-02.** Migration job MUST distinguish stage completion from fenced published target.

**TEST-D2B574B8A0CB694A8B39-R154-02 (NotRun; verifies REQ-D2B574B8A0CB694A8B39-R154-02).** NotRun: Finish target copy then crash before owner publication; job remains staged/recoverable, old authorized writer not assumed replaced.

### Applicability and remaining decisions

Lifecycle orchestration does not redefine transaction, storage, fence or schema authority.

**Open before D4:** Actual state persistence and cutover receipt evidence remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Immutable job binding includes source identity and exact frontier, target identity, mode, mapping and approval generation. Job records may report prepared, applied or unknown independently of worker delivery; only qualified terminal receipt advances completed phase. A worker replacement takes a fresh lease over original job identity, not a copied label. Rebinding source requires explicit new plan and authority.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [planner.contract.md](planner.contract.md) · [executor.contract.md](executor.contract.md) · [job_receipts.contract.md](../../samueldb-transaction/src/job_receipts.contract.md).

**REQ-D2B574B8A0CB694A8B39-R193-01.** Migration job MUST preserve the original plan/source/target tuple across recovery and must not declare success from worker completion alone.

**TEST-D2B574B8A0CB694A8B39-R193-01 (NotRun; verifies REQ-D2B574B8A0CB694A8B39-R193-01).** Lose worker response while target publication is pending. Replace worker at a fresh lease; original tuple is retained. Try changed source frontier with same job label: refusal. Confirm original receipt exactly once and no duplicate publication.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compose private Prepared exact immutable plan → Staging moved output under same original owner → Verified only after exact transform and independent validation, or Refused/Incomplete. New context rejects old plan; no partial output, implicit retry or source mutation. Terminal private move returns complete verified fixture not real target, receipt, committed job or persistent cursor; cleanup outside gate, original owner retains charge until disposed. Caller supplied preheld buffer/finite work only. Actual persistence, cutover and authorization held.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [executor.contract.md](executor.contract.md) · [validator.contract.md](validator.contract.md).

**REQ-D2B574B8A0CB694A8B39-R195-01.** Private migration composition MUST reach positive Verified only after complete original transform and independent equivalence.

**TEST-D2B574B8A0CB694A8B39-R195-01 (NotRun; verifies REQ-D2B574B8A0CB694A8B39-R195-01).** MP-07: complete MP-05 with validator pass gives verified private fixture; changed mapping before staging, or validator mismatch last row, no completion or target mutation. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/migration.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D2B574B8A0CB694A8B39-R196-01.** Preserve exact approved role crates/samueldb-migration/src/migration.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D2B574B8A0CB694A8B39-R196-01 (NotRun; verifies REQ-D2B574B8A0CB694A8B39-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/migration.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-D2B574B8A0CB694A8B39-R234-FIXTURE-01.** Consume original prepared plan; verified fixture only after exact transform and independent equality, scrub failed staging; no target publication or writer. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-D2B574B8A0CB694A8B39-R234-FIXTURE-01 (NotRun in design; verifies REQ-D2B574B8A0CB694A8B39-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
