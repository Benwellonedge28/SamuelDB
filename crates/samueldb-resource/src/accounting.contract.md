---
document_id: "SDB-DOC-3545FEC3951FB5BF3060"
title: "Rust contract: crates/samueldb-resource/src/accounting.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 190
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/accounting.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/accounting.contract.md"
implementation_path: "crates/samueldb-resource/src/accounting.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3545FEC3951FB5BF3060-813FFB0E44","REQ-3545FEC3951FB5BF3060-6D2BA34116","REQ-3545FEC3951FB5BF3060-R147-01","REQ-3545FEC3951FB5BF3060-R147-02","REQ-3545FEC3951FB5BF3060-R158-01","REQ-3545FEC3951FB5BF3060-R161-01","REQ-3545FEC3951FB5BF3060-R162-01","REQ-3545FEC3951FB5BF3060-R167-01","REQ-3545FEC3951FB5BF3060-R172-01","REQ-3545FEC3951FB5BF3060-R182-01","REQ-3545FEC3951FB5BF3060-R187-01","REQ-3545FEC3951FB5BF3060-R188-01","REQ-3545FEC3951FB5BF3060-R190-01","REQ-3545FEC3951FB5BF3060-R244-01"]
test_ids: ["TEST-3545FEC3951FB5BF3060-A2E94225D0","TEST-3545FEC3951FB5BF3060-988B5DEC8E","TEST-3545FEC3951FB5BF3060-R147-01","TEST-3545FEC3951FB5BF3060-R147-02","TEST-3545FEC3951FB5BF3060-R158-01","TEST-3545FEC3951FB5BF3060-R161-01","TEST-3545FEC3951FB5BF3060-R162-01","TEST-3545FEC3951FB5BF3060-R167-01","TEST-3545FEC3951FB5BF3060-R172-01","TEST-3545FEC3951FB5BF3060-R182-01","TEST-3545FEC3951FB5BF3060-R187-01","TEST-3545FEC3951FB5BF3060-R188-01","TEST-3545FEC3951FB5BF3060-R190-01","TEST-3545FEC3951FB5BF3060-R244-01"]
referenced_requirement_ids: ["F02","P099"]
prior_document_sha256: "c26b0e0722e1af7992e9ec17d4bbf2e7ee3306c34dd9e347d7e2420a0f748191"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dd478b365dbb2486b88603479586b31dcf516b28f213f819cbc6b5f3268c014f"
paired_requirement_tests: [{"requirement":"REQ-3545FEC3951FB5BF3060-R147-01","test":"TEST-3545FEC3951FB5BF3060-R147-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R147-02","test":"TEST-3545FEC3951FB5BF3060-R147-02","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R158-01","test":"TEST-3545FEC3951FB5BF3060-R158-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R161-01","test":"TEST-3545FEC3951FB5BF3060-R161-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R162-01","test":"TEST-3545FEC3951FB5BF3060-R162-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R167-01","test":"TEST-3545FEC3951FB5BF3060-R167-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R172-01","test":"TEST-3545FEC3951FB5BF3060-R172-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R182-01","test":"TEST-3545FEC3951FB5BF3060-R182-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R187-01","test":"TEST-3545FEC3951FB5BF3060-R187-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R188-01","test":"TEST-3545FEC3951FB5BF3060-R188-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R190-01","test":"TEST-3545FEC3951FB5BF3060-R190-01","status":"NotRun"},{"requirement":"REQ-3545FEC3951FB5BF3060-R244-01","test":"TEST-3545FEC3951FB5BF3060-R244-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-resource/src/accounting.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/accounting.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A live reservation and measured usage delta yield bounded consumed counters and remaining allowances.

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use checked arithmetic, distinguish consumed work from held capacity, and preserve consumption evidence when capacity is released.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Stale identity, overflow or a charge exceeding the grant refuses the update rather than produce an undercharged success.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Hold 8 units, charge 5, then release; held capacity returns without erasing the 5 measured units.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Cache generation and waiter ownership (R078)

Charge each produced byte once to exact tenant entry/stage; charge waiters for real pin/response ownership separately. Record transfer under nonreused generation. A waiter or handle close cannot reduce stage debt, and cache bypass cannot import refunds from a failed generation.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-049](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-049), [M05-052](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-052), [M56-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-010).

Charge engine-owned resource identity at allocation, ownership transfer and final completed release, including derived-provider work. Observer metrics do not themselves open capacity. A backing page shared by two authorized result handles is held until both release under the declared scope and single-ownership accounting; transfer failure cannot grant or refund a second reservation.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: current owner tokens and typed charges separated for scratch, staged retention, root retention and output. Output: coordinated scoped charge changes or refusal. Apply additions/transfers/refunds under one accounting decision; if a provider refuses reserve, don't advance any category counter. Fixture root swap simultaneously retains a pinned predecessor and new root without rounding or negative counters, then release each on its actual lifetime.

## Paired interface R089 · T02

[Integration rule T02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t02) · [Counterpart](../../../crates/samueldb-resource/src/reservation.contract.md).

T02 consumer of samueldb-resource/src/reservation: apply verified transfer and close to exact reservation generation under one ledger transition. Reject late transfer from previous owner; never apply refund from both owner and observer. Confirm the fixture availability sequence 1 before transfer, 1 after transfer, 3 after original-owner cleanup, 5 after receiver drain. If completion ambiguous, report owned/fenced, not available.

## Implementation acceptance R096-ROOT-08

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C08. With grant 12 allocate or reserve 8 as scratch; transfer 5 to independently retained root during valid publication. Available remains 4 at transfer, then goes to 7 after remaining scratch 3 releases. Release root ownership with an active eligible pin and remain at 7; release final dependent pin and reach 12 exactly once. Late duplicate capability shutdown cannot refund shared backing again.

## End-to-end schedule R100-T01-3

[Implementation schedule T01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t01) · [Step 1](../../../crates/samueldb-resource/src/budget.contract.md#end-to-end-schedule-r100-t01-1) · [Step 2](../../../crates/samueldb-resource/src/backpressure.contract.md#end-to-end-schedule-r100-t01-2). Documentary acceptance only; not executed.

T01 · Step 3 of 3. Release the 8 held units from the cancelled scan while retaining the four measured work units; if the producer reached a separately charged stage, include its measured work rather than refund history. For the fixture stop before that stage. Repeat the old cleanup after another scan acquires a grant; its held capacity and counters remain unchanged.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

For old-root retention, hold parent and two child borrowers under one named charged object generation, close parent and finish only one child. Emit initial reserve, live borrow count, ownership transfer if any and terminal refund: no last-release credit until final eligible child closes and no second refund on repeated close. Compare scoped conservation independently against allocator metrics; transient prepare allocations and retained-root charge must be recognizable separately.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume measured deltas from the work owner with a live reservation and checked dimensions. Apply cumulative consumption before the next chargeable continuation, keep held capacity distinct, and give the admission owner only legitimate released holds. Refuse stale or uncovered usage rather than recording successful output with missing charges.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A live exact grant and representable in-envelope delta record measured consumption independently of held capacity. Missing owner, overflow, stale generation or excess delta cannot emit a successful charged outcome or saturate counters; halt the affected continuation. Close owned holds without erasing legitimate usage. A newly granted attempt cannot silently make the old over-cap result billable or complete.

## Master clause reconciliation R119 M38-007

[Pinned master clause M38-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2444-L2444) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m38-007). Reviewed-partial; design only, runtime NotRun.

Record measured exact deltas and held resource capacity separately under the one scoped accounting owner. Helpers may report usage, not reconstruct grants or erase consumption when returning held capacity. A late callback for a retired attempt may release only its still-owned reservation, never refund successor capacity or ignore checked overflow.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

The first volatile target must prove distinct checked consumed-work and held-capacity ledgers at release, including a recorded charge followed by a legitimate refund of space only. If a stale owner callback can alter a different attempt or erase real consumption, freeze G1-V acceptance at that seam and retain evidence, not an inferred aggregate pass.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use scoped reservation/delta data and shared typed error only. Query, storage and transaction authorities supply measured facts through their existing calls; the accounting module may not directly inspect physical buffers to reconstruct ownership or choose an execution plan. Metrics and refund are separate: refuse an unverified owner/amount rather than altering another caller's true balances.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-RS14: Charge one child operation against an admitted parent, fail before publication, and close the child twice through deterministic cleanup. Compare charge and final release to an external ledger: exactly one release and parent/sibling balances intact. Account for publicly authorized limits separately from any test-only introspection.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-005

**Isolated tenant accounting.**

- **Input and exact expected result:** Two synthetic tenants each admit the same 1001-digit input under independent grants; exercise a failed scratch allocation of tenant A. Independently compute the baseline debit and release for both. B's retained value and grant do not change because A fails.
- **Scope, failure and reviewer evidence:** Record scoped reservation IDs and before/after counters without revealing operands or the other tenant to callers. A byte-equal value does not merge accounting authorities.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L101: literal candidate | Review context |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/accounting.rs | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: G1-V first-build evidence R102 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/accounting.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3545FEC3951FB5BF3060-813FFB0E44 | 12 | requirement_group |
| REQ-3545FEC3951FB5BF3060-6D2BA34116 | 17 | requirement_group |
| TEST-3545FEC3951FB5BF3060-A2E94225D0 | 22 | evidence_group |
| TEST-3545FEC3951FB5BF3060-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: live reservation identity/generation, checked actual measured deltas and ownership transition signal. Output: coherent held, retained and consumed counters. Releasable capacity and irrevocably measured work are separate dimensions.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [reservation boundary](reservation.contract.md) · [usage boundary](usage.contract.md) · [budget boundary](budget.contract.md).

### Normative behaviour and paired acceptance

**REQ-3545FEC3951FB5BF3060-R147-01.** MUST charge each actual event at most once against its live scope and dimension using checked add/sub. Before expensive work, validate sufficient reservation or atomically extend it; rejected/overflowing delta cannot wrap, saturate to success or disappear as zero. Measured consumption is not held capacity.

**TEST-3545FEC3951FB5BF3060-R147-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R147-01).** Hold 8, charge 5, release: held becomes 0 while consumed stays 5. Send stale duplicate measured event or identity-mismatched release: totals unchanged. With remaining charge 3, attempt delta 4; no successful accounting update.

**REQ-3545FEC3951FB5BF3060-R147-02.** MUST publish parent/child accounting transitions coherently. Transfer retained bytes without returning capacity to pool; release after proven owner close, not liveness guess. Failed operation preserves prior spent work and cleans only unpublished owned capacity.

**TEST-3545FEC3951FB5BF3060-R147-02 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R147-02).** With parent cap 10, scratch 3 + retained 4 and another child 2, transfer retained 4 to a new root: available remains 1. Cancel scratch only: available 4; release root only after last pin: available 8. Independent sum matches each transition.

### Applicability, inherited policy and residual decisions

No persistent financial ledger, no policy approval or storage commit evidence; operating in-memory accounting is a resource fact, not durability.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Actual event identity scheme and count representation must meet checked bounds and deterministic driver evidence on selected host.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 158 — G1-V semantic reconciliation

### Private excess versus admitted capacity

For the resource ledger, admitted held/retained counters remain exactly in their qualified ticket quantities. A measured private allocator excess is an exceptional custody observation for that allocation identity, not an increment to authorized capacity or reusable budget. Record measured actual and admitted quantities separately using checked arithmetic; if observation cannot be represented or ownership is uncertain, fence the allocation and retain its ticket rather than erase the observation or assume zero. A refused over-capacity allocation cannot publish, transfer into a root or return quota before owner-proved disposal. When disposal is known, settle only the original ticket once while retaining consumed-work evidence. The accounting snapshot never creates capacity from excess or a new policy dimension.

Controlling design references: [admission.contract.md](admission.contract.md) · [reservation.contract.md](reservation.contract.md) · [usage.contract.md](usage.contract.md) · [memory.contract.md](../../samueldb-platform/src/memory.contract.md).

**REQ-3545FEC3951FB5BF3060-R158-01.** MUST preserve authorized held amount separately from measured private excess, and release original held amount only after proven backing disposal.

**TEST-3545FEC3951FB5BF3060-R158-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R158-01).** NotRun: ticket 10 with measured private allocation capacity 13 and consumed work 2; observe authorized held 10, excess 3, no publication, then after disposal held 0 and consumed 2, reject duplicate disposal report without changing totals.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-3545FEC3951FB5BF3060-R161-01.** Resource accounting MUST release only the exact drained transient hold; keep retained evidence reserved under its own owner ticket, and MUST NOT interpret accounting release as revoking a verified burn.

**TEST-3545FEC3951FB5BF3060-R161-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R161-01).** NotRun: After confirmed reserve-only registration, release a cancelled decode buffer. Its charge drops once; retained evidence remains held and ID is never credited as reusable.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-3545FEC3951FB5BF3060-R162-01.** Accounting MUST release drained transient buffers independently from retained staging and source evidence; lost publication status keeps the exact unresolved custody charged, without new grant or destructive cleanup.

**TEST-3545FEC3951FB5BF3060-R162-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R162-01).** NotRun: Simulate lost directory receipt, close the last transient buffer, and verify stage/cut grants remain accounted until matching owner reconciliation. No double refund.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 synthetic local typed reference read only. Transaction owns finish settlement through the same Core lifecycle guard as public close and revocation; Security determines grant sufficiency; Resource owns accounting and ticket custody. Existing cells, formats, graph, and policy engines remain unchanged.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [reservation.contract.md](reservation.contract.md) · [budget.contract.md](budget.contract.md).

**REQ-3545FEC3951FB5BF3060-R167-01.** MUST settle consumed read work separately from live backing and keep exact retained ticket charged during detached cleanup or recipient ownership; refund once only when corresponding backing drains, not when a close/revocation event arrives. Do not launch refund callback under the Core lifecycle guard invoked by Transaction.

**TEST-3545FEC3951FB5BF3060-R167-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R167-01).** NotRun: Race Finish then Revoke: recipient-held result stays charged and only recipient disposal refunds it, not scope revocation. Reverse ordering: unpublished backing refunds once after detach/drain, while performed comparisons remain consumed.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed agg0-grouped/GROUP0 only: one admitted local typed nullable Integer grouping field; CountRows, CountField and SumInteger semantics belong to Query. Full exact ascending Integer groups then typed Null, one original scoped Q0 result only. No WHERE, spill, parallelism, SQL text, AUTH1/provider activation, index, formats or source changes.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [admission.contract.md](admission.contract.md) · [budget.contract.md](budget.contract.md) · [reservation.contract.md](reservation.contract.md).

**REQ-3545FEC3951FB5BF3060-R172-01.** GROUP0 accounting MUST record measured retained backing for group state, growth replacement overlap, final result and excess refused capacity separately from consumed work. Transfer only the exact admitted result ticket at Finish; on refusal reconcile each actually disposed private backing once, never refund outstanding batch or already moved envelope.

**TEST-3545FEC3951FB5BF3060-R172-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R172-01).** NotRun: Charge old table, staged enlarged table and one final result envelope; revoke before Finish and delay disposal of enlarged table. Old-table refund alone is allowed when disposed, enlarged and output backing remain until exact disposal; duplicate cleanup cannot refund twice.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 182 — U1-F exact per-file implementation handoff

Meter actual work at the independent parser and digest feed boundaries before inspection. One borrowed byte span may be consumed by both phases without duplicate retained allocation, while each actually performed work unit remains chargeable under its approved dimension; malformed-length observation and uninspected over-budget bytes are different events. No successful digest or parse is implied by charging.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](budget.contract.md) · [reservation.contract.md](reservation.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-3545FEC3951FB5BF3060-R182-01.** Accounting MUST account before each bounded input inspection or digest update, preserve actual eligible work already spent, and never use matching address/data to globally skip required work charges.

**TEST-3545FEC3951FB5BF3060-R182-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R182-01).** a 5-byte object is framed and hashed from the same borrow. Track one retained backing charge and the separate parse/hash work spent; deny the final hash work unit, observe no final update, digest or positive verification.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

For Q0-ORDER1 account logical admitted work and retained backing separately: source storage belongs to original provider; owned staging includes exact key limbs and projected cells; sorting owns permutation input/scratch indices; output owns separate projection backing unless a verified custody transfer reuses an allocation. Checked growth charges new capacity including overlapping old capacity until release, not just final lengths. Meter each reached merge write and required exact key comparison under existing dimensions before performing it; no refund of completed work on refusal.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [budget.contract.md](budget.contract.md) · [reservation.contract.md](reservation.contract.md) · [comparison.contract.md](../../samueldb-numeric/src/comparison.contract.md).

**REQ-3545FEC3951FB5BF3060-R187-01.** Resource accounting MUST track each live allocation and reached comparison separately, counting overlapping capacity until actual release.

**TEST-3545FEC3951FB5BF3060-R187-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R187-01).** O-16: allow initial stage and deny its capacity growth while old storage retained; no uncharged expansion or false refund; eventual confirmed disposal of old stage exactly once.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

Index i appears in one input and one scratch allocation during a pass, but both actual capacities are resident. Count each backing once by custody regardless of which role reads it; role rotation is not release. Identity initialization, each output of a merge interval and materializing each projected occurrence are reached work events. Fund arithmetic, comparison and actual value inspection under existing dimensions without conflating count with bytes or ranking proof. Interrupted phase retains spent work and owned memory until disposal.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [estimate.contract.md](estimate.contract.md) · [reservation.contract.md](reservation.contract.md).

**REQ-3545FEC3951FB5BF3060-R188-01.** Accounting MUST preserve two live index capacities and every reached work charge until actual respective disposal.

**TEST-3545FEC3951FB5BF3060-R188-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R188-01).** O-22: interrupt before the final write of a pass; earlier paid work remains consumed, scratch incomplete and all held storage released only when disposed.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

Count outer slot inline size and dynamic owned child backing separately, including actual capacity even if only an initialized prefix is used. No shallow element multiplication alone proves limb/text backing fit. Pool entitlement and assigned subtickets describe the same held obligation at different levels; total held must count it once. During final output copy, source staging and new child/output allocations coexist and are both retained until independently released. Record private excess separately; no refund from unqualified excess.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [bigint.contract.md](../../samueldb-numeric/src/bigint.contract.md) · [reservation.contract.md](reservation.contract.md) · [usage.contract.md](usage.contract.md).

**REQ-3545FEC3951FB5BF3060-R190-01.** Accounting MUST distinguish pooled entitlement, child custody, actual measured retention and excess; neither shallow size nor final logical length substitutes full live backing.

**TEST-3545FEC3951FB5BF3060-R190-01 (NotRun; verifies REQ-3545FEC3951FB5BF3060-R190-01).** O-43: two owned same-valued wide Integer copies coexist in stage and result; count both actual limb capacities and both outer backings, no alias deduction.

## Rev244 original local source-work debt and settlement
**REQ-3545FEC3951FB5BF3060-R244-01.** Existing Resource retain_unresolved on exact original attempt-root grant and retained pin preserves actual privately accounted remaining quantities when the moved grants drop. Ledger rejects ordinary usage snapshots/admission after fence; neither public numeric debt nor source authority is inferred. Known independent parent settlement remains checked. No Resource production API/behavior changed.
**TEST-3545FEC3951FB5BF3060-R244-01 (Pass, local Resource owner-private counter test).** original_attempt_uncertain_root_and_pin_do_not_refund_on_drop verifies exact actual retained root and pin quantities and consumed work via owner-private ledger state after fence, not inferred snapshot. D1C and G1-V regression and strict Clippy.

## Rev258 — Atomic checked pair disposal

Selected private disposal combines the exact distinct original and precharged marker reservations in a single existing Resource mutex transition. Checked addition/subtraction MUST succeed before any held amount changes; failed accounting fences and leaves original accounting unchanged, no partial refund or new receipt. No allocation, external callback, cross-owner lock or separately duplicated ledger. A known independent cleanup may still settle via inherited explicit release. The owner Escrow marks both original and marker as no automatic Drop release before submitting the atomic accounting transition, so unknown/error cannot retry. This local in-memory accounting has no process-restart durable settlement authority.
