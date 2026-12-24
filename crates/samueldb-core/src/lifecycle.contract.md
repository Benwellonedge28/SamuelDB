---
document_id: "SDB-DOC-70DF4BF3760DDB58D79D"
title: "Rust contract: crates/samueldb-core/src/lifecycle.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 224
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
requirement_ids: ["REQ-70DF4BF3760DDB58D79D-813FFB0E44","REQ-70DF4BF3760DDB58D79D-6D2BA34116","REQ-70DF4BF3760DDB58D79D-R149-01","REQ-70DF4BF3760DDB58D79D-R149-02","REQ-70DF4BF3760DDB58D79D-R158-01","REQ-70DF4BF3760DDB58D79D-R161-01","REQ-70DF4BF3760DDB58D79D-R167-01","REQ-70DF4BF3760DDB58D79D-R214-01","REQ-70DF4BF3760DDB58D79D-R215-01","REQ-70DF4BF3760DDB58D79D-R216-01","REQ-70DF4BF3760DDB58D79D-R217-01","REQ-70DF4BF3760DDB58D79D-R217-02","REQ-70DF4BF3760DDB58D79D-R221-JOIN-01","REQ-70DF4BF3760DDB58D79D-R221-K1-01","REQ-70DF4BF3760DDB58D79D-R223-01","REQ-70DF4BF3760DDB58D79D-R224-01","REQ-70DF4BF3760DDB58D79D-R241-01","REQ-70DF4BF3760DDB58D79D-R242-01","REQ-70DF4BF3760DDB58D79D-R242-02","REQ-70DF4BF3760DDB58D79D-R243-01","REQ-70DF4BF3760DDB58D79D-R244-01","REQ-70DF4BF3760DDB58D79D-R245-01","REQ-70DF4BF3760DDB58D79D-R246-01","REQ-70DF4BF3760DDB58D79D-R247-01","REQ-70DF4BF3760DDB58D79D-R248-01"]
test_ids: ["TEST-70DF4BF3760DDB58D79D-A2E94225D0","TEST-70DF4BF3760DDB58D79D-7D0995E982","TEST-70DF4BF3760DDB58D79D-R149-01","TEST-70DF4BF3760DDB58D79D-R149-02","TEST-70DF4BF3760DDB58D79D-R158-01","TEST-70DF4BF3760DDB58D79D-R161-01","TEST-70DF4BF3760DDB58D79D-R167-01","TEST-70DF4BF3760DDB58D79D-R214-01","TEST-70DF4BF3760DDB58D79D-R215-01","TEST-70DF4BF3760DDB58D79D-R216-01","TEST-70DF4BF3760DDB58D79D-R217-01","TEST-70DF4BF3760DDB58D79D-R217-02","TEST-70DF4BF3760DDB58D79D-R221-JOIN-01","TEST-70DF4BF3760DDB58D79D-R221-K1-01","TEST-70DF4BF3760DDB58D79D-R223-01","TEST-70DF4BF3760DDB58D79D-R224-01","TEST-70DF4BF3760DDB58D79D-R241-01","TEST-70DF4BF3760DDB58D79D-R242-01","TEST-70DF4BF3760DDB58D79D-R242-02","TEST-70DF4BF3760DDB58D79D-R243-01","TEST-70DF4BF3760DDB58D79D-R244-01","TEST-70DF4BF3760DDB58D79D-R245-01","TEST-70DF4BF3760DDB58D79D-R246-01","TEST-70DF4BF3760DDB58D79D-R247-01","TEST-70DF4BF3760DDB58D79D-R248-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "c7814a79f6306b65f68a0f6ecbd6533a6c2ace302a2940053634514df43d85f7"
source_revision: "Rev145"
coverage_status: "R167 Q0 scoped D4 handoff and adjacent design boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0cdd190e95c00486c10aa9ba888026ea9a48abfce008a4d9a7f8d2bfd8b34845"
paired_requirement_tests: [{"requirement":"REQ-70DF4BF3760DDB58D79D-R149-01","test":"TEST-70DF4BF3760DDB58D79D-R149-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R149-02","test":"TEST-70DF4BF3760DDB58D79D-R149-02","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R158-01","test":"TEST-70DF4BF3760DDB58D79D-R158-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R161-01","test":"TEST-70DF4BF3760DDB58D79D-R161-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R167-01","test":"TEST-70DF4BF3760DDB58D79D-R167-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R214-01","test":"TEST-70DF4BF3760DDB58D79D-R214-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R215-01","test":"TEST-70DF4BF3760DDB58D79D-R215-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R216-01","test":"TEST-70DF4BF3760DDB58D79D-R216-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R217-01","test":"TEST-70DF4BF3760DDB58D79D-R217-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R217-02","test":"TEST-70DF4BF3760DDB58D79D-R217-02","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R221-JOIN-01","test":"TEST-70DF4BF3760DDB58D79D-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R221-K1-01","test":"TEST-70DF4BF3760DDB58D79D-R221-K1-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R223-01","test":"TEST-70DF4BF3760DDB58D79D-R223-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R224-01","test":"TEST-70DF4BF3760DDB58D79D-R224-01","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R241-01","test":"TEST-70DF4BF3760DDB58D79D-R241-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R242-01","test":"TEST-70DF4BF3760DDB58D79D-R242-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R242-02","test":"TEST-70DF4BF3760DDB58D79D-R242-02","status":"NotRun"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R243-01","test":"TEST-70DF4BF3760DDB58D79D-R243-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R244-01","test":"TEST-70DF4BF3760DDB58D79D-R244-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R245-01","test":"TEST-70DF4BF3760DDB58D79D-R245-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R246-01","test":"TEST-70DF4BF3760DDB58D79D-R246-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R247-01","test":"TEST-70DF4BF3760DDB58D79D-R247-01","status":"Pass"},{"requirement":"REQ-70DF4BF3760DDB58D79D-R248-01","test":"TEST-70DF4BF3760DDB58D79D-R248-01","status":"Pass"}]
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

## Revision 214 — Original child eligibility for writer cancellation

**REQ-70DF4BF3760DDB58D79D-R214-01.** The original child gate MUST check the exact recorded Active ChildId before current Ready generation; stale slot or non-active child refuses, and closed/fenced admission refuses. An accepted commit does not itself remove the counted Active child; a previously issued cancellation ticket may observe the actual provider state until that child drains. This check does not mark cancellation/applied or release any hold. Provider cancellation vs publication is linearized at its original provider gate, not a second Core publication authority.

**TEST-70DF4BF3760DDB58D79D-R214-01.** With actual volatile writer, prove stale retained cancel right after exact drain cannot reach a replacement, and pre-issued post-publication right preserves known success. Close winning the Core gate forbids new admission; no cancellation may revive Ready. Refer to the matching verified-file register for actual executed subsets; broader production and durable claims remain NotRun.


## Revision 215 — Private Q0 final gate candidate

**REQ-70DF4BF3760DDB58D79D-R215-01.** The private final gate primitive MUST compare the original gate pointer and child/attempt identity, active current generation, recorded snapshot/scope, exact Resource lineage and exact designated buffer ticket (not another sibling), and bound deadlines. One atomic read of the bound Resource synthetic cell is passed to ClockState under the same mutex as cancellation/close/transfer; clock failure fences, deadline or cancellation refuses. Move the sole staged value exactly once under that mutex; no dynamic callback, allocation, unrelated mutex, or payload destructor. Residual settlement occurs outside the gate and cannot recall a transferred value. The proof constructor exists only in tests; no production bridge can claim drain from raw metadata.

**TEST-70DF4BF3760DDB58D79D-R215-01 (NotRun for full acceptance; scoped evidence below).** Local lifecycle::q0_gate_tests::synthetic_exact_cut_clock_cancel_close_and_single_escrow_move passed six deterministic schedules: predeadline success and later close/cancel, exact deadline, cancellation, close, unavailable, regression; sibling and repeat refused; original held charge restored after disposal. The candidate fixture explicitly simulates already-drained source proof, not an actual Transaction proof or independent concurrent close/barrier exercise. Live Q0 gate admission, genuine bound owner clock qualification and actual source/field proof NotRun.

This candidate retains all previous contract text and leaves broader maturity, runtime and provider approval unchanged. No public Q0 path, format, durable profile, dependency or remote change is asserted.


## Revision 216 — Actual Q0 final gate, clock and observer

**REQ-70DF4BF3760DDB58D79D-R216-01.** The actual registered owner MUST preserve the one attempt until exact final completion or known disposal. The live gate orders exact ready generation, original active child, source stamp, scope, exact lineage and selected retained ticket, clock/lifetime/deadline and transfer. The same provider clock supplies the authenticated last observation floor and a fresh nonallocating current load under the real gate; a shared Core actual-observation floor prevents cross-attempt regressions. Move the exact private escrow once under the gate, no callback, allocation, arbitrary destructor or other mutex. Explicit nested disposal and registration settlement are outside gate; no public result before known settlement. The optional host-bound synthetic observer is claimed once, uses bounded one-shot latches before transfer and after known settlement outside gate, exposes only inert original attempt metadata; pretimeout refuses, posttimeout cannot recall known result. No caller-selected observer or evaluator at execution. Independent live cancellation remains a separate checked issuance decision; only private ordering is presently fixture-tested.

**TEST-70DF4BF3760DDB58D79D-R216-01 (NotRun for full acceptance; scoped executed evidence below).** Core actual_gate_clock_floor_cannot_regress_across_attempts and synthetic_exact_cut_clock_cancel_close_and_single_escrow_move passed; actual host live_authorization observer tests confirm close-first, clock-unavailable-first and transfer-first result retention before return/after End. The fixture cancellation state is not a public live cancellation API. Real platform clock and production qualification NotRun.

The selected local candidate is default-off; prior G1-V and all existing contract text remain intact. No durable, parser, network, production clock or hosted CI acceptance is asserted.


## Revision 217 — One owner gate, exact cancellation and bounded terminal observation

**REQ-70DF4BF3760DDB58D79D-R217-01.** Core MUST issue the original cancellation-only right once from its pre-registered charged attempt. Compare exact parent slot/sequence/generation and non-reused attempt serial under the same gate as release. Registered or Prepared may mark cancellation before transfer; transfer winner is immutable and cancellation after it returns TransferAlreadyWon as ordering evidence only, not public result or settlement proof. After known settlement retain only the original last transfer key inline in that charged child (no unbounded tombstones or separate heap record); next actual successful attempt registration clears it, original End removes it. Stale/replacement/foreign handles refuse without touching other attempts. Cancellation cannot revive closed admission, dispose original read or reclaim an already-moved result. No provider/Resource settlement calls, arbitrary destructor, evaluator or callback execute under the gate. The claimed host-only synthetic scan latch uses bounded one-shot wait outside Core/provider gates after actual private page custody has been settled with original source borrow counted; it exposes only inert witness and orders a subsequent current checkpoint. Timeout refuses before result, not arbitrary mid-copy preemption.

**TEST-70DF4BF3760DDB58D79D-R217-01 (NotRun for full acceptance; scoped executed evidence below).** Core six fixture schedules now use actual cancellation-handle issuance, duplicate issuance refusal and after-settled-transfer observation; Core selected unit suite passed. Actual host cancel-before-transfer, transfer-before-late-cancel, stale and abandonment controls passed. Actual host actual_q0_cancel_during_native_member_scan_drains_and_preserves_parent and actual_q0_cancel_and_unavailable_clock_preserve_clock_precedence passed; cancellation at counted source between pages returns Cancelled with exact cleanup, while original unavailable clock at the final gate returns Unavailable before cancellation. Production clock, durability and external runtime acceptance remain NotRun.

This amendment changes only the approved native local candidate. No public durable receipt, source format, production qualification, dependency or remote operation is introduced.


### Synthetic observer timeout cannot override current authority

**REQ-70DF4BF3760DDB58D79D-R217-02.** An already-refused actual attempt MUST NOT reach a synthetic scan or pre-transfer latch. Before and after the scan latch and before a transfer latch, test exact live current authority. If a latch refuses or times out, recheck actual original clock, cancellation, current generation and deadline; the real owner refusal takes precedence over synthetic latch failure. The check-only transfer path cannot move candidate or mark transfer-won. The successful transfer still rechecks atomically with the move. All checked disposal remains outside the owner gate.

**TEST-70DF4BF3760DDB58D79D-R217-02 (NotRun for full acceptance; scoped executed evidence).** Core synthetic_latches_cannot_mask_actual_gate_refusals passed four schedules: prior-cancel scan never reaches Armed latch, cancel during bounded scan latch timeout returns Cancelled, cancel during bounded pre-transfer timeout returns Cancelled, cancel plus unavailable original clock during pre-transfer timeout returns Unavailable. Both refusal paths restore exact held baseline and never release a candidate. The synthetic unit fixture is not a real provider scan, distinct from actual host mid-scan and final release tests.


## Revision 221 — One counted original join class and ordinary complete scan transfer

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-70DF4BF3760DDB58D79D-R221-JOIN-01.** The single existing owner record, attempt identity, staged candidate and private prepared gate witness MUST all retain exact checked original class with the original key, cut, scope and custody; different class cannot release it. The join-specific owner attests complete actual logical left exhaustion, each required right pass and positive checked drain before ordinary scan seal. Core does not infer role completion from source count or grant. Existing same gate closes/cancels and atomically moves at most one exact prepared candidate, no new locks/gates or destructive resource operation under gate.

**TEST-70DF4BF3760DDB58D79D-R221-JOIN-01 (Pass for named local owner controls only; verifies REQ-70DF4BF3760DDB58D79D-R221-JOIN-01).** Actual expanded concrete binding class refusal/matching tests and existing same-gate/cancel/closure/clock/custody tests pass under q0-read-extension and k1-read-extension. Actual join pass semantics are separately measured by host/Transaction.


## Revision 221 — Separate point-resolution and point-child-drained witnesses within original gate

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-70DF4BF3760DDB58D79D-R221-K1-01.** Point registration MUST choose the PointStarted drive state once; scan start/progress/drain/seal cannot authorize point completion, point witness methods cannot authorize any scan class. After actual independently typed Found/authorized NotFound (not failure/unknown), attest_point_resolved binds exact original attempt+class and candidate custody/lineage to one move-only private PointResolved. Only actual positive point-child drain yields separate same-attempt PointChildDrained with provider-observed floor. seal_point consumes both witnesses, matches original operation/class/branch/custody/lineage and seals one private Point completion. Missing, stale, mismatched or another same-lineage candidate refuses. mark_point_failed_drained is positive cleanup only, never seal/NotFound; outstanding/unresolved cleanup remains counted and fences on registration loss. The same original prepared witness record stores class/completion, old clock/deadline/cancel/custody logic and sole exact transfer gate; no public point payload or second gate/owner read.

**TEST-70DF4BF3760DDB58D79D-R221-K1-01 (Pass for named local owner controls only; verifies REQ-70DF4BF3760DDB58D79D-R221-K1-01).** Actual point_witnesses_are_disjoint_and_original_gate_orders_transfer tests separate Found/NotFound gated completion, impossible scan seal, duplicate start/resolve/drain refusal, same-lineage sibling custody refusal, cancelled or unavailable actual clock before release refusing output, success transfer survives later cancel, explicit failed cleanup settles without result. Actual point_witnesses_cannot_rebind_to_successor_attempt_in_same_parent rejects old resolution/drain proof against successor same parent and refuses point start from scan. Actual unresolved_point_child_remains_counted_and_fences_parent proves outstanding child registration loss remains counted/unavailable on parent End. Both point witness compile-fail Clone cases pass. These are native synthetic Core authority/gate tests, not provider or query semantics.

Prior document SHA-256 before this amendment: `d1386a6686b0f67aaa8259e4b7442c0541084b59459271d74bebfbb1af4747f2`.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-70DF4BF3760DDB58D79D-R223-01.** Mode3 uses existing charged child book and admission fence only through new durable open/run/close seam. Unresolved durable child remains counted across close or wrapper loss; complete retirement attestation required to discharge original child and lease, no durable commit/abort implied. Volatile-only tests retain separate selection.

**TEST-70DF4BF3760DDB58D79D-R223-01 (verifies REQ-70DF4BF3760DDB58D79D-R223-01).** Unresolved reserve and unavailable refusal retain debt; incomplete close retains adopted count, exact later drain discharges once and repeated close inert. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.


## Revision 224 — Scoped D1C consuming session owner candidate

**REQ-70DF4BF3760DDB58D79D-R224-01.** The D1C-only final durable consuming completion linearizes on the existing admission mutex: exact original Active child, ready generation and same gate, move out original held reservation then settle outside lock. If close/fence wins first refuse final release and retain original unresolved obligation. No provider I/O, callback, semantic durability observation or accounting settlement under the gate. Existing generic cleanup and G1V gates unchanged.

**TEST-70DF4BF3760DDB58D79D-R224-01 (verifies REQ-70DF4BF3760DDB58D79D-R224-01).** Actual native synthetic owner close while read/write child active; preserve exact counted obligation and reject public operation, drain only by exact original owner. Known decided-unpublished terminal does not become a success receipt; close waits independently qualified retirement. Actual provider/host and wider D1C integrated qualification remain NotRun.

## Rev241 private historical-point release fixture
**REQ-70DF4BF3760DDB58D79D-R241-01.** Implements only the local serialized custody portion of Temporal R240-04 under `cfg(all(test, feature="d1c-historical-release-fixture"))`. One stack-owned fixture gate with charged original ledger anchor, checked monotonically generated attempt, original borrowed PolicySlot and SourceSlot generations, exact synthetic scope/descriptor/cut/request descriptor, split attempt lineage, charged source pin and unique buffer custody. Preparation uses a trusted private synthetic eight-byte payload (not a database row, semantic proof or authorization). The preallocated candidate Option moves under the single gate on Prepared → Transferred; revoke, cancel, source invalidation and close operations take the same lock and refuse pending transfer. No Resource lock, allocation, destructor or callbacks under gate. Known disposal and source pin settlement occur outside lock. Original ledger availability checked before final gate and after physical custody move, before disposition. Poison, unavailable ledger or uncertain drain retain charged original pin/grant/candidate as unresolved, fence and return no result. Owner policy/source slots are terminal upon revoke/invalidation; result-first successful disposition retains its result. The private fixed fixture probe is not a semantic product limit, public capability or cross-crate authority installation. Independently concurrent Resource-fence serialization, typed real Security/source admission, true original point/drain witness, registered count management in actual host and production historical result remain held by R240-04 host-interface review. Existing Q0 and DurablePolicy unaffected.
**TEST-70DF4BF3760DDB58D79D-R241-01 (Pass, local fixture only).** Five named tests exercise real threaded revoke/cancel/source/close first, transfer-first across thread barrier, same-label foreign gate/ledger/custody and old attempt, repeated generation denial, actual mutex poison, actual already fenced Resource ledger and explicit unresolved drainage. Known cleanup at zero original ledger charge; fenced Resource refuses snapshot/admission rather than exposing an invented numeric debt. Real linked historical source proof/authentication, actual accounting-underflow injection and production release remain NotRun.

## Rev242 original host identity and release installation

**REQ-70DF4BF3760DDB58D79D-R242-01.** Unit-test-only internal host_bound_probe accepts exact original/current DurableIdentity and actual original RegistryView from Core database's private lease test. Require same original root/instance/store/provider/generation, matching Registry generation and projection onto original host root. The Rev241 gate remains a private synthetic custody protocol; no authorization/witness crosses a crate boundary. Probe produces only checked local cleanup, not a row, proof, receipt or ordinary success. Exact known original resource release outside gate.
**TEST-70DF4BF3760DDB58D79D-R242-01 (Pass, local fixture only).** The actual Core/Registry host test calls the existing gate; original and successor receive their own diagnostic attempts, while foreign root/ledger, closed and stale views/identity refuse; all original charges settled for known cleanup. Even selected normal library rejects import of host_bound_probe (E0432).

**REQ-70DF4BF3760DDB58D79D-R242-02 (proposed, owner review required).** Future static install binds independently reviewed Security owner and immutable retained-source owner to exact original Core gate and active Registry lease, with distinct move-only host-install record and typed original epoch/revocation and pin/invalidation operations. Core alone mints counted attempt; authorization and source verification happen outside gate using original exact application identity, scope, canonical key/projection, selected semantic cut, original charge lineage and independent original source completion/drain. Static owner checks supply positive proof only through an independently reviewed original adapter path, never a caller bool or arbitrary synthetic witness. Core prepares opaque single-use ticket tracking original gate/lease/attempt, policy and source generations, precise descriptor and candidate buffer custody. Shared Core gate moves preallocated candidate only on exact still-current state; each typed owner operation serializes on the same gate. A source cannot independently alter its generation or erase the original source pin without the gate protocol; Security revocation must not first mutate an unrelated AtomicBool and then asynchronously notify. No callback, allocator, IO, Resource or Registry lock, destructor or fallible semantic work under final lock. Original pin and lease held until checked original completion and drain; poison/unavailable or uncertain accounting returns no ordinary output and preserves unresolved custody. The current independent Resource owner-fence operation is not serialized with this historical prototype; its integration must either share a reviewed gate-safe precommitted Resource custody protocol or hold the entire result. True cross-owner sealed host installation is unresolved: no present Core→Security/StorageAPI proof-type dependency and Registry generic D1C review is not evidence. Existing test-private modules cannot be promoted by changing visibility and accepting arbitrary callback implementations. See database contract R242-02 for proposed authority boundaries and explicit required review.
**TEST-70DF4BF3760DDB58D79D-R242-02 (NotRun).** Static real adapter and actual proof producer qualification, cross-owner stale/sibling/foreign/denied/retired and exact drain, owner revoke/invalidate race-before-release, result-first, Resource fence between checks, no public capability constructor, and known/unresolved custody verification with original source pin and counted lease.

## Rev243 linked diagnostic gate
**REQ-70DF4BF3760DDB58D79D-R243-01.** Selected linked diagnostic registration, exact child sequence/generation in existing Core gate. One-shot non-Clone policy/source slots borrow exact original registration; one-shot attempt authenticates original Resource lineage, immutable request and original DB identity/scope. Source and policy owner wrappers can consume slots and validate original attempt/currentness, but slot itself conveys no checked source or rights. Revocation, source invalidation, cancellation and ordinary lifecycle close serialize under original gate lock. Preparation accepts owned diagnostic bytes only from original lineage, captures exact BufferCustody and transitions once; final gate moves pre-existing candidate Option and records terminal disposition, no calls/allocations/destruction under lock. Outside lock checks original availability before and after transfer, disposes bytes with explicit accounting, returns only TransferredDiagnostic or Refused, never data. Separate Resource fence during an unobserved interval, actual Security entitlement, typed retained source/pin proof and ordinary historical result remain unqualified. Fixture pin is actual original charge, not physical storage pin. Explicit registration settlement requires the original root grant, not a descendant; it only attests this fixture's own diagnostic obligations and cannot attest independently retained owner's descendants/drain. Pin/grant settlement outside gate, original child stays counted through known accounting; unresolved or lost prepared custody fences, preserves original obligations, refuses ordinary provider retirement as evidence. No new semantic caps.
**TEST-70DF4BF3760DDB58D79D-R243-01 (Pass, selected diagnostic only).** Actual existing Core host/lease extended test and linked_fixture_unknown_and_wrong_root_preserve_original_gate_debt verify same gate races with actual original close, one-shot scopes, same-label foreign original registration, distinct root-grant cleanup refusal and dropped prepared debt retained under actual Resource fence. Low-level unknown fixture uses private synthetic inert original identity; real adopted lease path covered by independent database test. Rev242 real linked owner installation and production release proof remains NotRun.

## Rev244 original local source-work debt and settlement
**REQ-70DF4BF3760DDB58D79D-R244-01.** HistoryFixtureSourceWork is one move-only local diagnostic work obligation borrowing exact original counted registration; begin_local_work requires current exact source slot, attempt and Resource lineage, Attempted phase, and never previously started. State NotStarted→Pending→LocallyDrained only by consuming original token after trusted owner known local cleanup or exact original completion. No arbitrary bool or raw label constructor; nevertheless this owner-local fixture call does NOT attest physical source pin or provider drain, checked rights, durable source semantics or actual historical release. Pending refuses candidate preparation/final transfer and registration settlement; lost/forgotten work cannot be inferred drained from other gate events. Unavailable/foreign grant completion or token Drop marks original gate unknown, preserves counted child. Exact moved root grant explicitly retain_unresolved on pending, unknown, lock failure or impossible pin loss/failed pin accounting, rather than auto-refunding it. Same-lineage wrong descendant is retained, unrelated foreign grant is not poisoned. Known pin/grant accounting stays outside gate; source token completion uses exact lineage/availability check outside gate and fixed state transition under gate. No allocator, callback, destructor or Resource lock under gate. No-source synthetic probe remains diagnostic only and cannot generate production proof. Independent concurrent Resource fence serialization and real historical source authority remain held.
**TEST-70DF4BF3760DDB58D79D-R244-01 (Pass, selected fixture only).** linked_local_source_pending_and_lost_work_preserve_gate_debt checks leaked pending token after revoke, dropped token, exact wrong foreign grant refusal, protected original counted child/retirement; actual Core host test expands duplicate/foreign start, pending preparation refusal, known local cleanup and completion before ordinary shared gate races. Two compile-fail controls on token clone/fabrication. Prior actual Core/Resource gate regression retained. Real owner source physical drain and linked ordinary historical release remain NotRun.

## Rev245 independently enrolled provider diagnostic accounting
**REQ-70DF4BF3760DDB58D79D-R245-01.** One-shot independently enrolled HistoryFixtureProviderWork under existing selected original source slot, exact original counted registration and attempt lineage, before provider lookup/drain. Split actual charged Resource obligation outside gate; exact commit of Pending under gate. Prepared candidate can coexist with pending provider work while source/Policy owner postprepare checks run; exact original slot/grant/charged-buffer custody revalidate without producing authority. Final transfer/registration settlement refuse pending even if owner-local source work is LocallyDrained, and unresolved/lost/foreign settlement retains original child and root custody. Only exact move-issued Resource marker (private ledger and reservation identity) can settle local provider accounting after matching source token; same-lineage sibling/prior marker, independently released foreign root and unknown fail closed. Concrete selected Native fixture consumes charge only after independently checked original handles/member charges/fence release and host compares actual Native identity proof; Core cannot infer FD/provider closure from this marker or from provider claim. A directly called Resource release is diagnostic accounting only, never physical proof. No allocation, external call, Resource lock, destructor or callback under Core gate. No-source synthetic diagnostic lane remains available and returns only diagnostic enum, not data. Production retention validity while unlock occurs before transfer, actual independently authenticated source/rights, real semantic point and ordinary historical pin/receipt remain unqualified; actual full owner ABI requires separate review.
**TEST-70DF4BF3760DDB58D79D-R245-01 (Pass, local fixture).** Actual Core host staged and foreign rechecks plus linked_provider_pending_and_unmatched_marker_preserve_original_debt: local marker completed but pending provider charge refuses final; earlier same-attempt marker cannot clear exact current obligation; settled actual charge plus lost token still refuses registration settlement. Gate original unresolved debt retained and ordinary retirement refuses. Actual concrete Native drain tested separately; production historical authority NotRun.

## Rev246 original retained-source diagnostic obligation
**REQ-70DF4BF3760DDB58D79D-R246-01.** Separately counted original retention diagnostic state NotStarted→Held→ReleaseAuthorized→ReleaseDispatched→ResourceSettled; one move-only original retention token and distinct exact charged accounting obligation under original counted Core gate. Enroll after provider diagnostic work begins and before prepare; no trusted host duplicate, copied labels, caller boolean or source-local marker can establish retention. Final finish_retained requires same original registration, exact still-owned original charge borrowed through final gate (Resource private reservation identity plus lineage), completed provider accounting, source-local work not pending, exact candidate custody and current original gate. Shared policy revoke/source invalidation/cancel/close first refuses; terminal still retains original retention obligation for known independent cleanup, never infer source-owner drain. Legacy finish cannot bypass enrolled retention. One consuming postterminal_release token only after exact original terminal; caller must present exact still-held retention charge for one dispatch under original terminal gate. Concrete Native owner independently rechecks and consumes actual original retained exclusive fence before returning exact Resource marker; host separately validates Native proof. Release token finish_local consumes exact Resource marker and original lineage, clears only diagnostic accounting; never a physical or semantic production proof. Premature, duplicate, foreign, lost token/charge or wrong marker fences original and retains exact root/debt; ordinary provider close/retirement insufficient. Resource/IO/allocator/destructor outside gate. Existing no-retention local diagnostic fixture remains separate, never production. Production retained-version authority and static authenticated host installation, actual semantic retention pin and ordinary historical result still held; local physical fence and Resource token cannot alone establish them.
**TEST-70DF4BF3760DDB58D79D-R246-01 (Pass, local selected fixture).** linked_retention_early_foreign_or_lost_retirement_preserves_debt verifies early permit, legacy bypass, wrong terminal charge, duplicate dispatch, lost terminal token despite exact marker, early Resource-settled charge and same-lineage sibling substitute before final gate. Expanded actual Core host shared race/close and terminal accounting. Raw terminal permit construction compile-fails. Physical fence verification tested independently by actual Native/Platform composed owner; ordinary historical retention NotRun.

## Rev247 exact paired diagnostic comparison gate
**REQ-70DF4BF3760DDB58D79D-R247-01.** Pair binding under same original Core gate uses two distinct non-reusable exact child identities and original live instance/scope. Both child records atomically tagged before slots issued; original pair token move-only. Each role exclusively owns its own current policy/source slots, original grant lineage, prepared candidate custody, completed local-source and provider diagnostic accounting, exact still-owned retention charge and independently held retention obligation. Comparison finish verifies exact left/right order, token, candidate and charge custody without accepting substitute sibling, another gate or copied labels. Under one original gate lock check both exact records, borrow both distinct history records before mutation, then mark both terminal and move both candidate Options together only if both current. Either winning revoke/invalidation/cancel/close refuses entire diagnostic comparison, no first role transferred independently. No allocation, external callback, Resource lock, IO or destruction under gate; outside gate actual independently owned diagnostic candidate buffers settle with fail-closed unresolved accounting. Lost/early/swapped pair, missing readiness or attempts to use legacy single-role finish fence debt; original paired incomplete roles cannot settle by dropping token. Both exact retention terminal permits are separately consumed and original grants separately accounted after comparison terminal. Existing single point remains separate. Core does not compute equality or release comparison value; Query owns typed exact comparison. Actual production static dual-source proof owner, semantic retention while source version remains valid, and ordinary data release remain NotRun.
**TEST-70DF4BF3760DDB58D79D-R247-01 (Pass, selected local fixture).** linked_comparison_bypass_swapped_or_lost_pair_preserves_both_obligations checks lost token, attempted single-role release, swapped roles and partially staged pair unknown, both original debts remain counted and provider retirement cannot infer release. Actual adopted host test exercises paired transfer/refusal race and both terminal permit settlements. Raw pair constructor compile-fail; concrete independent Native physical source proofs and production historical comparison NotRun.

## Rev248 exact known paired diagnostic refusal
**REQ-70DF4BF3760DDB58D79D-R248-01.** Explicitly selected pair.refuse_known consumes original pair and two original ordered role wrappers. A prepared wrapper consumes exact original prepared candidate/lineage/custody and exact retained charge; unprepared wrapper cannot assert away a Prepared phase. Match exact original registration, counted pair, gate, role identity, grant lineage and availability. Under single gate require both children Active (not Unresolved); each local/provider diagnostic obligation independently NotStarted or LocallyDrained/ResourceSettled, no pending, each retention either NotStarted with no retention token/charge or Held with exact still-owned charge and provider ResourceSettled. No current admission needed for known cleanup after revoke, invalidate, cancellation or close; those events are not proof of cleanup. Both exact history records borrowed before terminalizing; move both optional existing private buffers only, no allocation/destruction/Resource lock/callback under gate. Dispose known private candidates outside lock with exact accounting; mismatch, pending, unknown, omitted owed prepared custody, lost token, accounting failure or poison fences original pair, retains counted original debt, no first-role success. Known refusal returns Refused only, never TransferredDiagnostic or data; original owner must independently perform any enrolled retained physical release via exact postterminal permit and original charge/marker before child settlement. Pair positive and legacy single-point paths remain unchanged; no physical drain/ordinary production historical claim.
**TEST-70DF4BF3760DDB58D79D-R248-01 (Pass, selected local fixture).** Actual adopted host partial preprepare revoke refusal and prestart refusal, plus linked_comparison_bypass_swapped_or_lost_pair_preserves_both_obligations extended with pending local source token and omitted privately owned prepared candidate negative controls. Both original debts fenced for unknown; known original charges zero. Genuine dual physical retained source host/Query proof separately tested by owners; production authorization NotRun.

## Rev249 selected comparison entitlement gate provenance
The selected default-off comparison fixture can enroll exactly one original derived-disclosure slot before either paired attempt. The slot binds the exact original gate and ordered distinct child identities; neither the slot nor its terminal marker is a Security entitlement, physical pin proof, ordinary result, or authorization to release arbitrary data. Security separately owns independent explicit comparison disclosure rights and original owner rechecks. Query owns privately charged typed comparison custody and must use the exact Security-owned slot and original static selected host, never substitute an ordinary diagnostic disposition. Both current original source roles and separately enrolled slot revocation compete under one original Core mutex. A legacy pair finish cannot bypass enrolled slot; revoked source/slot, cancellation or close first refuses the known pair, disposes candidate accounting outside the gate, and preserves both original retention work obligations until checked terminal release. Foreign/missing/premature/unknown custody remains fail-closed. The marker is move-only, private construction, references the exact slot; it contains no comparison bit or bytes. No Core→Security dependency, public historical result API or production authority added. Production static owner registration and independent semantic source retention remain NotRun.
**REQ-70DF4BF3760DDB58D79D-R249-01.** Exact paired derived slot enrollment and revocation, terminal marker exact original slot identity, no ordinary output or data authority.
**TEST-70DF4BF3760DDB58D79D-R249-01 (Pass, selected local fixture).** Actual adopted original host verifies duplicate/late enrollment, ordered attempt identity, foreign grants, derived revoke/source invalidation/cancel before terminal, transfer-first, close-before terminal and both original terminal charge settlements. Existing low-level linked comparison debt test adds legacy bypass with enrolled slot; private slot/terminal construction compile-fails. Concrete Security/Query typed result composition is a separately tested owner-linked fixture, not claimed here.

## Rev250 selected single retained point provenance
Selected original prepared point can consume exact original policy slot, original grant and still-owned retention charge in the existing terminal gate. Require independently completed local source work and provider diagnostic accounting, original current policy/source/cancel/close state and exact candidate custody. Core returns only move-only exact slot-borrowed terminal provenance after existing checked candidate disposal, never typed data or a Security entitlement. Known refusal yields no marker and retains separate postterminal retention work for known independent checked release. Actual Security and Query private selected host must independently prove rights, typed result custody, original concrete Native identity/retention and dispose each original accounting obligation. No public ordinary historical reads, source semantic pin, restore promotion or writer authority qualified; external/static production integration NotRun.
**REQ-70DF4BF3760DDB58D79D-R250-01.** Exact original selected retained point terminal, nonforgeable scoped slot identity and no ordinary output.
**TEST-70DF4BF3760DDB58D79D-R250-01 (Pass, local selected fixture).** Actual adopted original host current slot, revoke/cancel/source invalidate before terminal, transfer-first then revoke, independent postterminal retention settlement; raw marker construction compile-fail.

## Rev252 explicit checkpoint-only B1 fixture admission
**REQ-70DF4BF3760DDB58D79D-R252-01.** Detached checkpoint-only B1 has separately typed entry and original immutable point kind (B1 vs H1) stored on counted registration; raw H1 entry MUST reject zero extent or base>=commit, and H1 paired comparison requires both original H1 kinds. Explicit B1 input carries nonzero original source digest, selected commit>0 and exact object/key/projection/epoch; normalized common diagnostic coordinates expose zero extent/base==commit only after typed B1 admission, never a public conversion from sentinel. Security/source owner MUST validate actual original kind and independent source proof, no ordinary historical/restore rights, no paired B1 range or physical provider proof. All existing original grant, source, terminal gate, retention and cleanup semantics remain.
**TEST-70DF4BF3760DDB58D79D-R252-01 (Pass, selected Core owner fixture).** Actual adopted original host rejects raw H1 sentinel and zero B1 commit, distinct explicit typed B1 and H1 original children, wrong paired kind refusal, exact immutable kind on original slots/attempt, known original grants settle. Actual detached provider/Security composition separately verified by owners; production NotRun.

## Rev253 selected local original-source retirement
**REQ-70DF4BF3760DDB58D79D-R253-01.** A selected old-source relocation close uses the existing Core close ownership and admission fence, then checks any remaining precharged child slot, not only actively running children. Unknown original outcomes, provisional results and active children block selected retirement regardless of provider cleanup result. No synthetic resolution is introduced; ordinary unmarked close retains original rules. This is a local Core gate predicate, not source physical proof or a durable authority record.
**TEST-70DF4BF3760DDB58D79D-R253-01 (Pass, local selected fixture).** selected_old_source_retirement_keeps_counted_local_exclusion: wrong StoreID refuses without closing; actual adopted original lease fences live effects; unequal operation refuses after selection; incomplete provider retirement prevents close; known owner drain permits close but duplicate ordinary open refuses before initialization; unknown original reservation remains counted and ordinary close cannot bypass it. Existing unmarked close and same-root reopening regressions pass. External rollback-resistant authority, physical recapture and target assignment remain NotRun.

## Rev254 selected private staging owner retirement
**REQ-70DF4BF3760DDB58D79D-R254-01.** Private staging quarantine is a selected distinct local lifecycle marker, None→Armed(exact sole active child)→Decided(exact original owner DecidedUnpublished, child Unresolved, fence)→ProviderDrained(exact previous child, original positive checked owner drain). Admission to another child and ordinary close refuse any armed marker. Marker installation compares actual sole counted child under original Core gate; work for slot scan is checked before dispatch. Selected cleanup serializes under original closing flag, requires exact unresolved child and absence of unrelated children, and leaves LifecycleState::Unavailable, original retained child and Registry claim unchanged. Unknown and unmatched owner dispositions do not acquire a selected witness. Known provider cleanup is not operation resolution; no production authority or new writer release.
**TEST-70DF4BF3760DDB58D79D-R254-01 (Pass, local selected fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: wrong original store leaves Ready; exact actual owner DecidedUnpublished can retain original operation witness; incomplete retire refuses; exact owner drain confirms local provider retirement while original claim/debt remain; ordinary close/readmission/new dispatch refuse before owner initialization, dropped witness retains custody. Unknown, stale owner dispatch and unexpected Completed return no selected witness. Private witness construction compile-negative. Physical Native inspection, independent held-target replay, next writer admission, external authority and production qualification are separately owned; no production qualification asserted.

## Rev255 exact selected private staging owner consume/drain bridge
**REQ-70DF4BF3760DDB58D79D-R255-01.** The selected private cleanup predicate requires LifecycleState::Unavailable, exact original sole Unresolved child and exact Decided selected marker under current exclusive cleanup ownership. End cleanup distinguishes known pre-effect incomplete (retain exact Decided marker), checked owner physical drain (ProviderDrained), and uncertain callback/marker/accounting (RetirementUnresolved; further selected cleanup cannot begin). No callback, result construction, Resource grant disposal or external authority under Core gate. All original unresolved accounting and Registry lease remain counted. Ordinary close/operations refuse, no outcome resolution or writer promotion.
**TEST-70DF4BF3760DDB58D79D-R255-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: complete original operation and selected current cleanup permit, fresh exact cleanup grant lineage, foreign ledger nonmutation, exact pre-effect incomplete→positive, prior observation without callback replay, uncertain selected callback blocks all retries even after apparent owner repair; caller cannot construct permit or substitute ordinary trait, original unresolved child and adopted Registry claim never settle. Actual Native checked physical drain and independent physical reopen are separately linked owner evidence; no production authority/ordinary writer.

## Rev256 exact selected one-use post-drain diagnostic continuation review
**REQ-70DF4BF3760DDB58D79D-R256-01.** Existing selected original provider-drained private staging marker permits exactly one ReviewActive transition under original gate with exact sole Unresolved child and exclusive review ownership while LifecycleState::Unavailable. ReviewActive allows only exact original review validation. Matched checked owner observation and independent Resource settlement lead to Reviewed; any failure leads to ReviewUnresolved. Both states refuse further review/retirement and every ordinary child admission and close. No original child settlement, Registry claim release, generation change, receipt or writer activation. Callbacks and resource settlement remain outside gate, scan work is checked beforehand.
**TEST-70DF4BF3760DDB58D79D-R256-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: review before actual provider drain and after uncertain retirement refuse without owner callback; independent foreign ledger refuses; exact original selected positive review at most once, failed review permanently held without callback replay; original unresolved child and adopted Registry claim remain held on all paths, no ordinary close/reopen/row dispatch. Private permit construction compile-negative. Actual retained shared physical target/typed replay integration separately recorded; external writer/production qualification NotRun.

## Rev257 exact original private-stage terminal observation
**REQ-70DF4BF3760DDB58D79D-R257-01.** Exactly one selected diagnostic original-stage resolution may enter from Reviewed with LifecycleState::Unavailable, exact original sole Unresolved child and exclusive resolution ownership. ResolutionActive admits only exact original selected permit validation. A matching positive independently checked typed private terminal and successfully settled fresh cleanup grant leads to PrivateCommitObserved; any negative, uncertain or failed observation leads to ResolutionUnresolved. Both are local diagnostic terminal markers and never modify the original unresolved child, Registry lease, operation permission, ordinary lifecycle or receipts. Callback and grant settlement remain outside the gate. No repeat resolution, retirement, review, ordinary operation or close; no implicit cancellation/abort or known durable outcome inferred from absence.
**TEST-70DF4BF3760DDB58D79D-R257-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: positive actual selected owner diagnostic exact original physical coordinates; explicit absent/incomplete/conflicting/unknown retain unresolved; wrong independently observed original key and zero commit position or terminal ordinal refuse; pre-review and after uncertain review/retirement refuse without callback, foreign ledger nonmutation; every selected observation at most once; original child/claim held, ordinary writer/close/reopen denied; opaque result and permit construction compile-negative. Actual Native/Transaction linked current original terminal verification separately recorded. Production settlement/transfer not qualified.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-70DF4BF3760DDB58D79D-R257-SETTLE-01.** Doc79 SETTLE-03 selected original Core lifecycle design only: PrivateCommitObserved → PrivateSettlementReserved(exact original settlement ID, sole unresolved child) → PrivateChildDisposalPending → PrivateChildSettled only after independent exact original private terminal/known provider drain/authorization and checked actual child grant disposal. Precharge the exact disposal escrow/marker before lock; move original grant once out of the gate, no callback or destructor under locks, retain counted obligation until positively checked Resource owner observation. If accounting unknown or effect unresolved, mark sticky exact original settlement debt; never clear, retry release, permit ordinary close/open or return Ready. No cross-lock nesting with Registry. Old gate permanently non-serving; exact private outcome/disposal marker remains available for one matching Registry claim handoff, not a public receipt. Core private settlement does not itself admit a successor or settle Registry lease. Original ordinary unresolved gate remains unchanged outside future explicitly qualified selected mode.
**TEST-70DF4BF3760DDB58D79D-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Revision 258 — selected private settlement

S1 retains original exact terminal coordinates, complete charged private settlement record and exact child escrow expectation under original fenced gate. S2 removes sole original unresolved child only after actual checked owner disposal, and moves child outside gate for once-only Resource escrow. Exact retained receipt match is mandatory before private settled marker; no ordinary Completed, receipt or gate reopening.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.
