---
document_id: "SDB-DOC-70DF4BF3760DDB58D79D"
title: "Rust contract: crates/samueldb-core/src/lifecycle.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 167
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/lifecycle.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/lifecycle.contract.md"
implementation_path: "crates/samueldb-core/src/lifecycle.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-70DF4BF3760DDB58D79D-813FFB0E44","REQ-70DF4BF3760DDB58D79D-6D2BA34116","REQ-70DF4BF3760DDB58D79D-R149-01","REQ-70DF4BF3760DDB58D79D-R149-02","REQ-70DF4BF3760DDB58D79D-R158-01","REQ-70DF4BF3760DDB58D79D-R161-01","REQ-70DF4BF3760DDB58D79D-R167-01"]
test_ids: ["TEST-70DF4BF3760DDB58D79D-A2E94225D0","TEST-70DF4BF3760DDB58D79D-7D0995E982","TEST-70DF4BF3760DDB58D79D-R149-01","TEST-70DF4BF3760DDB58D79D-R149-02","TEST-70DF4BF3760DDB58D79D-R158-01","TEST-70DF4BF3760DDB58D79D-R161-01","TEST-70DF4BF3760DDB58D79D-R167-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "fead3007b7872dc73ab86873fc357cdccca3a0077153977f66b252c224a72c5d"
source_revision: "Rev145"
coverage_status: "R167 Q0 scoped D4 handoff and adjacent design boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0cdd190e95c00486c10aa9ba888026ea9a48abfce008a4d9a7f8d2bfd8b34845"
paired_requirement_tests: [{"requirement":"REQ-70DF4BF3760DDB58D79D-R149-01","test":"TEST-70DF4BF3760DDB58D79D-R149-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R149-02","test":"TEST-70DF4BF3760DDB58D79D-R149-02","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R158-01","test":"TEST-70DF4BF3760DDB58D79D-R158-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R161-01","test":"TEST-70DF4BF3760DDB58D79D-R161-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R167-01","test":"TEST-70DF4BF3760DDB58D79D-R167-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/lifecycle.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/lifecycle.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Lifecycle event, current state and verified engine outcome yield Ready, Draining, Closed or preserved recovery/unknown status.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Allow admission only in Ready, fence new requests on drain, and keep prior durable or potentially durable decisions available for scoped resolution.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Timeout while draining reports the unresolved operation rather than aborting or reopening it under new authority.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cancel after commit publication and prove closing blocks a new Begin while Resolve still returns the original receipt.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Native engine drain owner (R063)

Core serializes Ready(g)→Draining(g+1) with begin/admission and lists exact scoped live root/worker states. Release guard before any wait, join, provider I/O or callback. Fence new admission immediately; signal descendants to stop at safe points; unresolved transaction decisions resolve only through their own authority. Return DrainPending/RecoveryRequired with bounded safe status at deadline, retaining provider ownership until proven no old I/O can continue. Closed means registered workers joined and ordinary engine leases disposed; repeated close observes same drain. A stale completion can release its own capacity but cannot publish. Fixture paused native worker while Close wins: no new begins; old authorized pinned read has only its qualified existing snapshot, and stalled worker keeps drain pending until actual cessation.

## Scoped database handles and truthful public outcomes (R080)

Close new admission before draining previously admitted owned work; tag the admission generation so a delayed operation cannot start against a reincarnated handle. Return timeout with unresolved work explicitly identified as unresolved where authorized, never report a proved abort from a timeout. Test a transaction that commits before losing the delivery reply while shutdown is draining.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M06-014](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-014), [M57-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-015).

Expose lifecycle states so liveness, recoverable evidence, supported capability and ordinary readiness cannot be conflated. A stale provider on callback after retirement cannot publish Ready; a live process with missing qualified recovery proof remains unavailable for required operations. Keep build and acceptance evidence separately indexed for any future production claim.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: close request for one live incarnation plus arbiter's writer/read pins. Output: admission-closed/draining/closed observation from that same lifecycle. Close the admission gate first, then resolve or fence owned outstanding state according to profile, and invalidate local tokens after admitted drain. Duplicate close must not free a newer generation's grant. Fixture interleaves writer publication with close: old operation is known committed if root already swapped, otherwise pre-publication cleanup; no accepted subsequent BeginWrite under that handle.

## Paired interface R089 · T13

[Integration rule T13](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t13) · [Counterpart](../../../crates/samueldb-composition/src/readiness.contract.md).

T13 producer for samueldb-composition/src/readiness: report authorized root incarnation and effective readiness lifecycle only from current admission after qualified provider evidence. Gate listener start independently. On drain close new admission before final retirement; stale callback can't restate Ready. Fixture lifecycle G drains while new bundle prepared, but old callback does not enable G+1.

## Implementation acceptance R094-ROOT-03

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-03. Use deterministic hooks before root publication and immediately after. Issue Close and let the writer reach the resolved boundary: if close/cancel wins final admissibility check, observe no successor root; if publication won, retain known volatile outcome. On subsequent reopen create new incarnation and reject all prior handles without implied lookup authority. Observe closed admission gate and unchanged resources of an independent instance.

## End-to-end schedule R101-T09-3

[Implementation schedule T09](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t09) · [Step 1](../../../crates/samueldb-sync/src/conflict.contract.md#end-to-end-schedule-r101-t09-1) · [Step 2](../../../crates/samueldb-transaction/src/closed_scope.contract.md#end-to-end-schedule-r101-t09-2). Documentary acceptance only; not executed.

T09 · Step 3 of 3. Begin draining while an authorized original operation still has unresolved outcome. Close new admissions but preserve scoped resolution until decision is proved; a drain timeout reports unresolved without declaring abort. Observe no leaked new admissions, no duplicate effect and no reuse of retired writer authority.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

First-build lifecycle evidence must identify admission-closed, child-drained and final-invalidated checkpoints independently. After closing acquisition, a new reader/writer through old handle refuses; existing authorized children either drain on their original immutable state or terminate through admitted cancellation, without accessing a replacement incarnation. Final invalidation cannot release already-transferred charges twice or mint historical return outcomes.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire request admission to the current lifecycle owner after the exact engine opening proof is accepted. Switch off new admission before asking owners to drain, then close only after qualified disposition or return unresolved status. Keep earlier scoped decisions resolvable through their original authority; timeout never hands a writer or an abort decision back to the caller.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A Ready instance can admit using the current own scope; once Draining begins it cannot admit a replacement writer or return Ready from a delayed callback. If all required owned work closes, final close releases its resources. A timeout with an unresolved decision does not mark abort or drop original outcome protection; resume only scoped resolution or a separately authorized later open.

## Master clause reconciliation R118 M14-017

[Pinned master clause M14-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L715-L715) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-017). Reviewed-partial; design only, runtime NotRun.

At drain start close new ordinary admissions but retain lawful access to original scoped unresolved outcomes. The drain deadline must cap waiting, not change transaction truth: if an effect is still unproved, report unresolved and keep qualified pins/records. Background reaping may close request-owned transient work only; it may not guess abort to make close finish early.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V release requires admission only while Ready and explicit drain/cancellation ownership, using the embedded acceptance schedules. If an old writer callback affects a new owner or timeout reopens admission, keep the target unqualified. Durable outcome lookup with protection remains separately qualified; no volatile drain test passes it.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume admitted engine and effect/outcome observations via the existing core port, not a direct call into WAL, storage implementations or the transaction crate. Core controls opening, draining and availability, not terminal commit truth. A drain timeout with unresolved outcome cannot rewrite the original decision or reopen a writer.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-CLOSE-HANDOVER: Use deterministic barriers around a close request, one existing pin and one new BeginRead attempt. The lifecycle trace must show no new admissions once the close fence is effective; after drain/fencing no old handle or cursor is usable. Reopen independent volatile state and record genesis, not a recovery result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L57: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R112 | Review section |
| Serialization | L75: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R122 | Review section |
| Observability | L65: G1-V first-build evidence R102 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-70DF4BF3760DDB58D79D-813FFB0E44 | 12 | requirement_group |
| REQ-70DF4BF3760DDB58D79D-6D2BA34116 | 17 | requirement_group |
| TEST-70DF4BF3760DDB58D79D-A2E94225D0 | 22 | evidence_group |
| TEST-70DF4BF3760DDB58D79D-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes current lifecycle generation, scoped close/open event and verified owner-issued pin/outcome observations; exposes coherent Ready, Draining, Closed or recovery/unknown states. Owns admission fence and availability, not effect/outcome authority, pin custody or recovery mechanism.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [database.contract.md](database.contract.md) · [context.contract.md](context.contract.md) · [database_lifecycle.contract.md](../../../tests/integration/database_lifecycle.contract.md) · [result.contract.md](../../samueldb-error/src/result.contract.md).

### Normative behaviour and paired verification

**REQ-70DF4BF3760DDB58D79D-R149-01.** MUST close admission before drain and compare generation on every new Begin/cleanup. Existing admitted work may settle/fence per profile, without new admissions or reopening; duplicate close and stale callbacks must not release resources owned by newer incarnation.

**TEST-70DF4BF3760DDB58D79D-R149-01 (NotRun; verifies REQ-70DF4BF3760DDB58D79D-R149-01).** Use barriers around Close and BeginRead/BeginWrite with existing pinned reader. After close fence both new begins refuse; when old reader ends and owned writer settles, drain/fence closes; duplicate old close after fresh instance creation never frees new pins/grants. Record ordered lifecycle and owner counters.

**REQ-70DF4BF3760DDB58D79D-R149-02.** MUST preserve actual authority decision through close/cancel/timeout. In G1-V if final prepublication cancellation wins there is no staged publication; after root switch result known volatile success despite close/cancel, no durable or replayable receipt. Later durable profiles preserve unresolved original operation and scoped Resolve rather than invent abort on drain timeout.

**TEST-70DF4BF3760DDB58D79D-R149-02 (NotRun; verifies REQ-70DF4BF3760DDB58D79D-R149-02).** Run deterministic interleaving: close/cancel just before final publication check leaves old root and discards staging; separate close after successful switch sees new coherent cut and known volatile outcome, never abort. Close times out while admitted later-profile durable operation unresolved: conditional fixture retains original unresolved scope without making a replacement writer; not a G1-V capability.

### Applicability and open decisions

Core lifecycle uses injected observations and owner cleanup, not direct transaction/WAL or storage implementation. No durable retry/resolution/history support in G1-V; process death retires whole incarnation.

**Open before D4:** Actual admission atomicity, drain/fence timeouts, ownership transfer and cancellation scheduling await runtime verification in the selected host/profile.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

G1-V lifecycle fence has separate admission and cleanup checks. New operation admission requires live current generation and permit. Cleanup after a Close/cancel generation change uses the original exact admitted instance/child token and owner-recorded obligation plus matching admitted generation; it may drain prior-generation resources of the same fenced instance but cannot use a foreign, already-consumed or later-generation obligation. Admission-closing never invalidates the authority to dispose already-owned resources. Reserve cleanup bookkeeping with ordinary owner admission before public handles are created. If explicit cleanup or last wrapper Drop cannot prove disposal, retain exact obligation/token and charged owner record in already reserved owner state under the existing adapter/registry obligations (no new allocation, hidden worker, external I/O or revival of Ready). Do not release adopted binding lease until its exact dependent instance has drained. A Drop cannot publicly attest Closed, AbortedVolatile or refund merely because caller reference ended. Explicit authorized owner cleanup may settle the retained same-instance obligation later; unknown/unavailable stays fenced, process death destroys entire volatile scope.

Controlling design references: [database.contract.md](database.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-70DF4BF3760DDB58D79D-R158-01.** Close MUST allow original-owner cleanup after admission generation advances and MUST retain unresolved obligations when wrapper Drop cannot prove disposal.

**TEST-70DF4BF3760DDB58D79D-R158-01 (NotRun; verifies REQ-70DF4BF3760DDB58D79D-R158-01).** NotRun: Begin read and writer under G1, close admission at G2, attempt new begin refused. Drain original children using exact original IDs; stale duplicate child callback releases nothing. Inject cleanup failure at final wrapper Drop; observe original obligation and charge retained, lease not released, no Closed signal, no allocation or external worker. Resolve original owner cleanup successfully, charge and lease release exactly once.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Keep R158 G1-V behavior unchanged. D1C-ID1 admission fence and cleanup obligation are distinct: reserve record capacity and owned grants before handing out child tokens. Close/retire stops fresh admissions and rejects stale write permits; existing admitted child cleanup and provisional owner drain are scoped to the exact old incarnation/obligation. A lost wrapper, caller timeout, close or process loss is not definitive abort, disposition of physical work or proof of writer release. Keep unresolved owner evidence and counted lease until qualified disposal or independent fencing establishes original provider cannot alter root. No background hidden work or public durable receipt from cleanup. Restoration/restart with a fresh runtime incarnation requires owner-verified continuous allocation and terminal history on the same scoped root plus independently current provider proof; historical Resolve is separately authorized. Core owns lifecycle state, not physical fencing or commit.

Controlling design references: [database.contract.md](database.contract.md) · [context.contract.md](context.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-70DF4BF3760DDB58D79D-R161-01.** MUST deny new admission after fence while retaining original durable unresolved cleanup until verified ownership discharge, not treating process loss as volatile disposal.

**TEST-70DF4BF3760DDB58D79D-R161-01 (NotRun; verifies REQ-70DF4BF3760DDB58D79D-R161-01).** Proposed NotRun: synthetic durable reservation accepted, child cancellation and close follow, owner drain observation is missing; retain pending obligation and no Closed/Aborted claim. A later qualified discharge may release exactly once; separately authorized recovery cannot reuse old token.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V Q0 only. No new graph edge, parser/runtime activation, replay, protocol serialization or storage format change. A valid bound adapter is pre-registered under existing authority, not inferred from available behavior.

Controlling design references: [database.contract.md](database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-70DF4BF3760DDB58D79D-R167-01.** A consuming End of the exact public ReadTxn MUST NOT run through a simultaneous shared borrow of that same value. Concurrent owner-driven close/cancellation/local invalidation MUST instead update the existing shared lifecycle gate where final transfer linearizes; a scan or attempt pin retains cleanup custody but never overrides that transition.

**TEST-70DF4BF3760DDB58D79D-R167-01 (NotRun; verifies REQ-70DF4BF3760DDB58D79D-R167-01).** NotRun: Compile a proposed negative borrow fixture attempting to consume ReadTxn while its attempt borrows it; reject. In an independent owner-close simulation, race close with escrow transfer and check only one ordered outcome.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
