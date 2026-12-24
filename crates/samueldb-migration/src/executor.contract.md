---
document_id: "SDB-DOC-9F05BF42405E08651FEF"
title: "Rust contract: crates/samueldb-migration/src/executor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/executor.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/executor.contract.md"
implementation_path: "crates/samueldb-migration/src/executor.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9F05BF42405E08651FEF-813FFB0E44","REQ-9F05BF42405E08651FEF-6D2BA34116","REQ-9F05BF42405E08651FEF-R154-01","REQ-9F05BF42405E08651FEF-R154-02","REQ-9F05BF42405E08651FEF-R165-01","REQ-9F05BF42405E08651FEF-R193-01","REQ-9F05BF42405E08651FEF-R195-01","REQ-9F05BF42405E08651FEF-R196-01"]
test_ids: ["TEST-9F05BF42405E08651FEF-A2E94225D0","TEST-9F05BF42405E08651FEF-1559B87472","TEST-9F05BF42405E08651FEF-A565AFE1CA","TEST-9F05BF42405E08651FEF-R154-01","TEST-9F05BF42405E08651FEF-R154-02","TEST-9F05BF42405E08651FEF-R165-01","TEST-9F05BF42405E08651FEF-R193-01","TEST-9F05BF42405E08651FEF-R195-01","TEST-9F05BF42405E08651FEF-R196-01"]
referenced_requirement_ids: ["F15","F27","F58","F61","F64"]
prior_document_sha256: "c54be4ecbab666d79de328768ae948a99a4c2052aa6a0e99d60262f88e543243"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fd7e1b091326bf079017657a2e6a98b8ccb2a1a82c1b76e55ae07e474f9e6d65"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9F05BF42405E08651FEF-813FFB0E44","REQ-9F05BF42405E08651FEF-6D2BA34116"],"dependency":["TEST-9F05BF42405E08651FEF-A565AFE1CA"],"verification":["TEST-9F05BF42405E08651FEF-A565AFE1CA"]}}
paired_requirement_tests: [{"requirement":"REQ-9F05BF42405E08651FEF-R154-01","test":"TEST-9F05BF42405E08651FEF-R154-01","status":"NotRun"},{"requirement":"REQ-9F05BF42405E08651FEF-R154-02","test":"TEST-9F05BF42405E08651FEF-R154-02","status":"NotRun"},{"requirement":"REQ-9F05BF42405E08651FEF-R165-01","test":"TEST-9F05BF42405E08651FEF-R165-01","status":"NotRun"},{"requirement":"REQ-9F05BF42405E08651FEF-R193-01","test":"TEST-9F05BF42405E08651FEF-R193-01","status":"NotRun"},{"requirement":"REQ-9F05BF42405E08651FEF-R195-01","test":"TEST-9F05BF42405E08651FEF-R195-01","status":"NotRun"},{"requirement":"REQ-9F05BF42405E08651FEF-R196-01","test":"TEST-9F05BF42405E08651FEF-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/executor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/executor.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F27](../../../docs/implementation/features/F27.md), [F58](../../../docs/implementation/features/F58.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved migration plan, authorized stage namespace and current cutover evidence → resumable staged state then one fenced publication result.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Capture watermark, stage verified batches, replay ordered changes to cut, validate exact parity, fence old writer and publish only under verified authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CutoverUnverified or OutcomeUnknown cannot reactivate old writer or manufacture a second successful target publication.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash after fencing or after durable publish but before response; reopen and resolve one known authoritative writer without replaying accepted postings.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Keep typed imported artifacts unexposed until digest, descriptor, scope and atomic publication checks pass. Crash/cancel before seal leaves prior target intact; resume only against original admitted attempt.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ApplyApprovedPlan accepts original scoped apply identity, reviewed candidate digest and expected predecessor/target state. Revalidate scope, epochs and dependencies before touching public routes, stage privately, then publish one exact transition through owner. If notification lost after decision, recover original current authorized receipt rather than dispatching again. Stale predecessor leaves already-live successor untouched.

## Paired interface R090 · F15

[Integration rule F15](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f15) · [Counterpart](../../../crates/samueldb-migration/src/planner.contract.md).

F15 consumer of migration/src/planner: confirm exact approved digest, current policy, source predecessor and stable target identities before any cutover. Resolve a lost response by original scoped apply identity rather than replanning. Fixture first approved plan publishes generation 8; applying a second stale plan bound to 7 refuses unchanged, with no flipped routes or stale terminal result.

## Paired interface R093 · R05

[Integration rule R05](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r05) · [Counterpart](../../../crates/samueldb-migration/src/migration.contract.md).

R05 apply owner paired with migration/src/migration: receive the exact reviewed immutable candidate with current permissions and staged coverage; validate predecessor again before final owner-authorized transition. After possible dispatch, resolve original authority evidence before admitting another attempt. A copy job succeeding at 100% has no successful cutover receipt until explicitly proven; stale plan leaves later generation untouched.

## Implementation acceptance R095-ROOT-25

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-25. Stage one approved rename-only plan and verify exact digest and expected generation 14. Parallel authorized transition wins to 15 immediately before final compare. Stale plan refuses, does not rebase to 15 and spends no new apply effect. Separate lost-confirmation run resolves original committed digest/receipt without running plan twice.

## End-to-end schedule R099-T07-2

[Implementation schedule T07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t07) · [Step 1](../../../crates/samueldb-migration/src/branch_merge.contract.md#end-to-end-schedule-r099-t07-1) · [Step 3](../../../crates/samueldb-migration/src/rollback.contract.md#end-to-end-schedule-r099-t07-3). Documentary acceptance only; not executed.

T07 · Step 2 of 3. Recheck current policy, source lineage and parent epoch before authorized apply. Intervene with parent epoch advance before compare: stale plan refuses/keeps active parent. Positive unchanged parent and eligible plan publishes one scoped transition, reply lost afterward retains original scoped receipt. Copy/stage success alone cannot trigger second apply or writer promotion.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

At R099-T07 pause an approved plan before the final scope check and intervene with a competing parent update. Before and after movement record actual parent root, merged effect count and separately owned stage. The stale executor must refuse without losing the competing update or claiming partial merge; stable control gets at most one authorized transition.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Acquire an approved scoped plan and independently pinned live parent/source lineage, then stage privately and run comparison validation before rechecking current generation and authorization at publication. Hand success only from the authoritative effect gate and do not erase competing parent updates. A stale plan releases private staging or preserves unresolved evidence without publishing a new live map.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

With exact approved plan, comparable lineage and current fence, the executor may submit one private staged move to the decision owner. If a competing parent wins first, reject the stale plan with no target publish and clean only its private stage. If original publication is unresolved, preserve original scope and evidence for lookup; do not auto-replay a different branch or undo the current winner.

## Master clause reconciliation R120 M26-012

[Pinned master clause M26-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1193-L1193) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m26-012). Reviewed-partial; design only, runtime NotRun.

A format-changing migration may move a private stage only after an exact approved plan, comparable lineage, and current target fence are verified. The format recovery path must retain evidence needed to resolve uncertain adoption under the original identity. A newly winning parent or invalid fence stops publication; clean only proved unadopted private resources.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Persistent-format migration is a later gated mode; require approved exact plan and lineage, current writer fence and target-owner evidence of original adoption/recovery. Publishing from a stale plan or retrying uncertain cutover under a replacement identity blocks release. Keep cutover disabled, preserve the original disposition proof, and qualify the exact current plan/target fence before any fresh transfer.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use approved ingestion, backup, catalog, security, transaction and core interfaces for candidate authority and effect delivery. Do not direct-import concrete recovery or archive implementations to install a store from readable bytes. If cutover evidence is incomplete, keep the candidate isolated and preserve current owner; rollback remains a separately authorized motion.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Prepare an approved fenced migration against target parent c4, then introduce a competing committed c5 immediately before proposed publication. Expect c5 to remain authoritative and the losing stage to stay private until safe cleanup. Independently drop the response after possible successful adoption and require retention of original operation identity for decision lookup. Retain target root histories, fence witnesses, private hold ledger and authoritative disposition.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L83: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9F05BF42405E08651FEF-813FFB0E44 | 12 | requirement_group |
| REQ-9F05BF42405E08651FEF-6D2BA34116 | 17 | requirement_group |
| TEST-9F05BF42405E08651FEF-A2E94225D0 | 22 | evidence_group |
| TEST-9F05BF42405E08651FEF-1559B87472 | 61 | evidence_group |
| TEST-9F05BF42405E08651FEF-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: ApplyApprovedPlan accepts original scoped apply identity, reviewed candidate digest and expected predecessor/target state. Revalidate scope, epochs and dependencies before touching public routes, stage privately, then publish one exact transition through owner. If notification lost after decision, recover original current authorized receipt rather than dispatching again. Stale predecessor leaves already-live successor untouched. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Capture watermark, stage verified batches, replay ordered changes to cut, validate exact parity, fence old writer and publish only under verified authority.; existing IDs REQ-9F05BF42405E08651FEF-813FFB0E44, REQ-9F05BF42405E08651FEF-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: Use approved ingestion, backup, catalog, security, transaction and core interfaces for candidate authority and effect delivery. Do not direct-import concrete recovery or archive implementations to install a store from readable bytes. If cutover evidence is incomplete, keep the candidate isolated and preserve current owner; rollback remains a separately authorized motion.; existing IDs TEST-9F05BF42405E08651FEF-A565AFE1CA | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: With exact approved plan, comparable lineage and current fence, the executor may submit one private staged move to the decision owner. If a competing parent wins first, reject the stale plan with no target publish and clean only its private stage. If original publication is unresolved, preserve original scope and evidence for lookup; do not auto-replay a different branch or undo the current winner. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R135; L102: Prepare an approved fenced migration against target parent c4, then introduce a competing committed c5 immediately before proposed publication. Expect c5 to remain authoritative and the losing stage to stay private until safe cleanup. Independently drop the response after possible successful adoption and require retention of original operation identity for decision lookup. Retain target root histories, fence witnesses, private hold ledger and authoritative disposition.; existing IDs TEST-9F05BF42405E08651FEF-A565AFE1CA | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9F05BF42405E08651FEF-813FFB0E44, REQ-9F05BF42405E08651FEF-6D2BA34116 and existing verification identifiers TEST-9F05BF42405E08651FEF-A565AFE1CA are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved versioned plan and scoped stage, exact watermark/replay and fence evidence -> one fenced publication disposition.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [validator.contract.md](validator.contract.md) · [rollback.contract.md](rollback.contract.md).

### Normative behaviour and paired acceptance

**REQ-9F05BF42405E08651FEF-R154-01.** Executor MUST validate target parity and complete replay cut evidence before excluding old writer.

**TEST-9F05BF42405E08651FEF-R154-01 (NotRun; verifies REQ-9F05BF42405E08651FEF-R154-01).** NotRun: Stage matching snapshot with missing change interval; no fence or publication occurs.

**REQ-9F05BF42405E08651FEF-R154-02.** Executor MUST preserve original operation and resolve uncertain publication before any writer reactivation or new publish.

**TEST-9F05BF42405E08651FEF-R154-02 (NotRun; verifies REQ-9F05BF42405E08651FEF-R154-02).** NotRun: Lose reply after target writer publication; resolve original effect ID, never restore old writer concurrently.

### Applicability and remaining decisions

Executor orchestrates cutover using transaction/security owners; no independently minted fence.

**Open before D4:** Runtime crash/fence/recovery evidence remains NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Migration executor MUST refuse to source writable state directly from a qualified read-only B1-ID1 or H1-ID1 inspection handle; qualification grants neither activation nor implicit fresh-store import. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-9F05BF42405E08651FEF-R165-01.** Migration executor MUST refuse to source writable state directly from a qualified read-only B1-ID1 or H1-ID1 inspection handle; qualification grants neither activation nor implicit fresh-store import.

**TEST-9F05BF42405E08651FEF-R165-01 (NotRun; verifies REQ-9F05BF42405E08651FEF-R165-01).** Pass an exact same-StoreID H1-ID1 view and an ordinary execution request. Reject at input without initializing a writer, preserving source bytes and the read-only view.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Separate staged chunk receipts, validated plan/cut identity and one owner-authorized target publication attempt. While a predecessor publication is uncertain, query its original operation; a successor job cannot infer noncommit from the lack of a success log. Read-only archive handles and previews remain inert; target staging and writer rights must arise from the independently admitted migration mode.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [migration.contract.md](migration.contract.md) · [validator.contract.md](validator.contract.md) · [job_receipts.contract.md](../../samueldb-transaction/src/job_receipts.contract.md).

**REQ-9F05BF42405E08651FEF-R193-01.** Executor MUST NOT submit a replacement target publication when the original owner decision or stage/cut identity is unresolved.

**TEST-9F05BF42405E08651FEF-R193-01 (NotRun; verifies REQ-9F05BF42405E08651FEF-R193-01).** Stage S with approved target T at fence F, lose response at publish. Restart worker with same stage then change target fence to F2. Resolve original F attempt; no second publication or unconditional cleanup. A read-only B1/H1 input handle never grants target write.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Accept opaque complete plan, same original fixture context and privately moved preheld fixed output row-ID/value buffers. For i from0 below N copy row ID; for j from0 below F copy exact Option<i128> from checked source linear index i*F+map[j] to checked target i*F+j. Debit finite work prior each bounded copy. Complete N rows/F fields, independently validate exact staged output before handing caller its owned complete fixture. No partial exposure, input mutation, transaction effect, persistent cursor or writer. Denial stops and disposes private candidate only under existing caller custody, no allocation. Time O(NF), fixed scratch.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [planner.contract.md](planner.contract.md) · [validator.contract.md](validator.contract.md).

**REQ-9F05BF42405E08651FEF-R195-01.** Executor MUST perform complete exact pure field-order transform with no partial output or target effect.

**TEST-9F05BF42405E08651FEF-R195-01 (NotRun; verifies REQ-9F05BF42405E08651FEF-R195-01).** MP-05: S=[7,3], T=[8,9], map[1,0]; rows [9007199254740993,None] and [0,-1] become [None,9007199254740993] and [-1,0]. Deny mid-fill no returned completed fixture, source unchanged. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/executor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-9F05BF42405E08651FEF-R196-01.** Preserve exact approved role crates/samueldb-migration/src/executor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-9F05BF42405E08651FEF-R196-01 (NotRun; verifies REQ-9F05BF42405E08651FEF-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/executor.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-9F05BF42405E08651FEF-R234-FIXTURE-01.** Check original fixture and context, capacity before row-major exact copy, meter every operation, no mutation outside private preheld output. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-9F05BF42405E08651FEF-R234-FIXTURE-01 (NotRun in design; verifies REQ-9F05BF42405E08651FEF-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
