---
document_id: "SDB-DOC-2A344871E370478616DB"
title: "Rust contract: crates/samueldb-resource/src/reservation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 16
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/reservation.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/reservation.contract.md"
implementation_path: "crates/samueldb-resource/src/reservation.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2A344871E370478616DB-9E73E878F3","REQ-2A344871E370478616DB-53D0C7ED15","REQ-2A344871E370478616DB-R147-01","REQ-2A344871E370478616DB-R147-02","REQ-2A344871E370478616DB-R158-01","REQ-2A344871E370478616DB-R158-02","REQ-2A344871E370478616DB-R160-01","REQ-2A344871E370478616DB-R162-01","REQ-2A344871E370478616DB-R166-01","REQ-2A344871E370478616DB-R167-01","REQ-2A344871E370478616DB-R175-01","REQ-2A344871E370478616DB-R176-01","REQ-2A344871E370478616DB-R182-01","REQ-2A344871E370478616DB-R184-01","REQ-2A344871E370478616DB-R187-01","REQ-2A344871E370478616DB-R189-01","REQ-2A344871E370478616DB-R190-01","REQ-2A344871E370478616DB-R215-01","REQ-2A344871E370478616DB-R223-01","REQ-2A344871E370478616DB-R243-01","REQ-2A344871E370478616DB-R245-01","REQ-2A344871E370478616DB-R246-01"]
test_ids: ["TEST-2A344871E370478616DB-2B1D6194EB","TEST-2A344871E370478616DB-0154D4FC09","TEST-2A344871E370478616DB-R147-01","TEST-2A344871E370478616DB-R147-02","TEST-2A344871E370478616DB-R158-01","TEST-2A344871E370478616DB-R158-02","TEST-2A344871E370478616DB-R160-01","TEST-2A344871E370478616DB-R162-01","TEST-2A344871E370478616DB-R166-01","TEST-2A344871E370478616DB-R167-01","TEST-2A344871E370478616DB-R175-01","TEST-2A344871E370478616DB-R176-01","TEST-2A344871E370478616DB-R182-01","TEST-2A344871E370478616DB-R184-01","TEST-2A344871E370478616DB-R187-01","TEST-2A344871E370478616DB-R189-01","TEST-2A344871E370478616DB-R190-01","TEST-2A344871E370478616DB-R215-01","TEST-2A344871E370478616DB-R223-01","TEST-2A344871E370478616DB-R243-01","TEST-2A344871E370478616DB-R245-01","TEST-2A344871E370478616DB-R246-01"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "24f922ed73202a1249375372a569c591692639fc074c36d564d05be43f258c91"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "49c9275658548bccce2ed6b314c6c6ef5a7e3c57356f8f39dfdced55b2413ed4"
paired_requirement_tests: [{"requirement":"REQ-2A344871E370478616DB-R147-01","test":"TEST-2A344871E370478616DB-R147-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R147-02","test":"TEST-2A344871E370478616DB-R147-02","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R158-01","test":"TEST-2A344871E370478616DB-R158-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R158-02","test":"TEST-2A344871E370478616DB-R158-02","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R160-01","test":"TEST-2A344871E370478616DB-R160-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R162-01","test":"TEST-2A344871E370478616DB-R162-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R166-01","test":"TEST-2A344871E370478616DB-R166-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R167-01","test":"TEST-2A344871E370478616DB-R167-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R175-01","test":"TEST-2A344871E370478616DB-R175-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R176-01","test":"TEST-2A344871E370478616DB-R176-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R182-01","test":"TEST-2A344871E370478616DB-R182-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R184-01","test":"TEST-2A344871E370478616DB-R184-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R187-01","test":"TEST-2A344871E370478616DB-R187-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R189-01","test":"TEST-2A344871E370478616DB-R189-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R190-01","test":"TEST-2A344871E370478616DB-R190-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R215-01","test":"TEST-2A344871E370478616DB-R215-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R223-01","test":"TEST-2A344871E370478616DB-R223-01","status":"NotRun"},{"requirement":"REQ-2A344871E370478616DB-R243-01","test":"TEST-2A344871E370478616DB-R243-01","status":"Pass"},{"requirement":"REQ-2A344871E370478616DB-R245-01","test":"TEST-2A344871E370478616DB-R245-01","status":"Pass"},{"requirement":"REQ-2A344871E370478616DB-R246-01","test":"TEST-2A344871E370478616DB-R246-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-resource/src/reservation.rs

**G1-V seam:** Charge scratch and retained roots separately; transfer retained charges at publication, and release on actual final pin drop, not newest commit. [Profile contract](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/reservation.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized grant scope and per-dimension requested units yield a scoped reservation or no held capacity.

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check every parent and child dimension before committing one all-or-none grant, then release held capacity exactly once on terminal cleanup.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
A failure in the last checked dimension rolls back all earlier tentative holds and returns only its safe class.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Under parent memory 10, concurrent demands 6 and 6 yield at most one 6-unit hold and cancellation cannot refund twice.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V reservation states (R060)

A reservation owns opaque nonreused grant identity, parent/child scope and epoch, checked requested units, current owner and class (scratch/candidate/persistent pin metadata or retained root charge). Admission reserves the parent and child atomically before allocation; reject all if any dimension refuses. Cancellation/expiry releases untransferred amounts once; successful publication transfers retained root charge to a single root owner without double charging, and cleanup refunds scratch only. An immutable root never borrows from transaction scratch. A last-pin callback releases that retained charge once under resource ownership. Consumption statistics such as completed work are not refunded as if they were held memory. Overflows and mismatched releases refuse rather than saturate or decrement another owner.

Fixture parent memory 10, root0 retained 4 with reader; reserve root1 5 plus scratch 1 → fits. After publication and scratch return, used 9; releasing last root0 pin leaves 5. Duplicate pin-close signal leaves 5. Candidate 7 plus scratch 1 while root0 remains 4 refuses without any new recorded bytes.

## Worker cleanup transfers and exactly-once return (R063)

Each admitted worker owns one charge-bearing scoped lease through Created/Running→Completed or CancelPending→CanceledAndReleased. Final transition requires actual buffer cleanup or qualified output transfer, not merely a cancellation message. A detached, stopped-but-not-joined, or unresolved provider task remains tracked with charges until its own qualified cleanup; its old generation is fenced from new publication. Terminal duplicate cleanup is idempotent for that lease. Fixture memory occupied by canceled worker not yet quiesced remains unavailable; delayed exit frees exact units once, never returning another task's charge.

## Charge scratch until measured disposal (R064)

A spill grant owns bounded encrypted framed/alignment estimate, temporary pass overlap, read buffers and cleanup debt as separate accounting classes. On pass seal, transfer artifact ownership without duplicate charge, and release predecessor physical bytes only after qualified disposal evidence. An incomplete staged write still occupies capacity; close, key revocation and apparent filename absence are not refund events. Reconciliation can release or transfer exact scoped lease charges once upon verified provider evidence; expired owner does not create a new grant. Query cancellation stops new admissions, not memory or disk bills for surviving objects.

## JPAR1 exact parallel equijoin (R065)

Separate input custody and pinned-reader work, charged repeated right-page scans and pair comparisons, private per-tile match bits, and retained output order/merge capacity. For overflow reserve simultaneous left page, matching state, right reader and coordinator path before ownership transfer. Check each charge before work; quota and limits cannot discard duplicates. Old ciphertext remains counted until provider-proven cleanup.

## Complete federated observations (R074)

In exact federated observations count repeated physical deliveries separately for ingress/work, but stage one semantic page per original observation ordinal and exact digest. Hold resource claims until actual connector close/drain and buffer ownership release; source failure cannot make returned rows or transport retry free.

## Fenced shared-to-exclusive lock conversion (R076)

Allocate bounded explicit wait-node/edge evidence and callback capacity without counting it as hold release. Only exact canceled wait cleanup or known owner handoff frees its resources; no duplicate stale callback refunds a successor attempt.

## Cache generation and waiter ownership (R078)

Partition cache-fill grants into producer stage, retained entry and per-waiter release capacity. Commit ownership transfer stage→entry at most once after verified publication; peak cost includes old pinned generation plus new bytes. Last waiter cancellation stops unpublished generation but cleanup remains charged.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: known parent grant, operation label and checked quantities. Output: owned reservation with explicit owner and transition. Stage transitions to retained overlay or published root only when authority transfers ownership. Abort refunds scratch and untransferred stage, not a committed root; delayed drop after transfer is a no-op for the previous owner. Verify one-short charge fails atomically across parent and child and test release after the last pin.

## Paired interface R089 · T02

[Integration rule T02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t02) · [Counterpart](../../../crates/samueldb-resource/src/accounting.contract.md).

T02 producer for samueldb-resource/src/accounting: on transfer emit exact old owner, unique transfer identity, new owner, categories and charge, without refunding the transferred amount. An interrupted transfer has one owner until resolved; duplicate event returns same record/ownership. Fixture reserve 4 of 5 and transfer 2: only 1 remains available until actual owner releases. Drop of the obsolete carrying handle must be harmless.

## Paired interface R093 · R04

[Integration rule R04](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r04) · [Counterpart](../../../crates/samueldb-resource/src/lib.contract.md).

R04 owner paired with resource/src/lib: accept only authority-controlled grant, exact allocation category and live ownership, returning a nonduplicable reservation or typed refusal. A previously returned sanitized state or detached metadata cannot activate grants. With 5 available, reserve 4, transfer 2, drop old view and release only actually owned 2 to leave 3; final child release returns the final 2 once.

## Implementation acceptance R094-ROOT-05

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-05. Total admitted capacity 7 units: reserve 6 for A, transfer 2 to scoped B, duplicate the exact transfer and issue stale A close on the old six-unit token. Expect available 1,1,1 for initial/first/duplicate transfer; stale token returns no B units. Close still-owned 4 from current A and verify available 5, then drain B and reach 7. Reject divergent transfer contents under same transition identity while preserving both owners.

## End-to-end schedule R098-T02-1

[Implementation schedule T02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t02) · [Step 2](../../../crates/samueldb-transaction/src/commit.contract.md#end-to-end-schedule-r098-t02-2) · [Step 3](../../../crates/samueldb-mvcc/src/snapshot.contract.md#end-to-end-schedule-r098-t02-3). Documentary acceptance only; not executed.

T02 · Step 1 of 3, reserve under G1-V. With capacity 16, reserve 4 scratch and 6 private successor-root backing while old root already owns 4. Independent usage after reservation is 14 occupied. Prepare distinct reservations for old root, scratch and new owner before switch; a negative grant admitting only 13 total fails without new active root. Snapshot pins are accounted without refunding old root while retained.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Before G1-V final switch require a proved reserved root candidate, publication metadata and any retained reference increments under the exact attempt identity. Test insufficient reservation before entering the publication boundary and assert no root advance or post-publication fallible allocation. Transfer owned committed reservation at authority switch, release abandoned stage on cancellation, and reconcile entire original charge after relevant borrowers drain.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

From a valid parent grant, verify exact ownership and all constrained child dimensions before making any hold visible. Bind the resulting reservation to the caller's actual stage and release only on its qualifying ownership transition. Last-dimension failure must unstage every tentative hold; an invalid parent scope cannot use a fallback default budget.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Check all dimensions and parent/child scope before publishing one reservation. If a late dimension refuses, unwind tentative holds only for that attempt and keep previously issued grants; if cleanup repeats after successful release, it must not refund the successor. A later eligibility change can permit a newly scoped reservation; the original failed call supplies neither capacity nor admission authority.

## Master clause reconciliation R120 M56-010

[Pinned master clause M56-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3116-L3116) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m56-010). Reviewed-partial; design only, runtime NotRun.

Scoped reservations must enforce the configured envelope and represent an observable owner release. Validate all applicable parent and child dimensions before recording the cumulative hold; if the final check fails, release the private provisional holds without disturbing another attempt or increasing a future grant. Open-ended semantic types do not bypass policy.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

The first local build needs separate exact parent/child grant accounting and once-only return of owned held units. A failure in the final dimension must leave no earlier leaking holds, and an old completion callback cannot refund a different attempt. Keep admission closed on unproved scope instead of inferring capacity from an idle process.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use checked local resource state and shared error only to create a scoped all-or-none hold. Do not call platform allocation, transaction state or filesystem capacity directly to infer the authority of a grant. Consumers continue only with actual owned capacity; failed final dimension must unwind provisional holds without refunding another caller.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-RS16: Inject failure after first acquisition of a staged reservation but before handing it to the durable/volatile owner for publication. Compare before/after accounting and confirm the original caller or cleanup path releases its ownership exactly once. Duplicate cleanup is not allowed to free an unrelated reservation of the same size.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-004

**Scratch cancel cleanup.**

- **Input and exact expected result:** Inject cancellation after qualifying scratch reservation while normalizing a wide rational but before emitting the first result. The scratch ownership ledger returns to its pre-operation state; unchanged immutable operands are still reusable in a new qualified request.
- **Scope, failure and reviewer evidence:** Do not alter established transaction-wide cancellation semantics. Capture reservation owner and one release; neither partial quotient nor successful publish escapes the canceled operation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L119: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L95: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L59: Implementation handoff R085 | Review section |
| Concurrency | L43: JPAR1 exact parallel equijoin (R065) | Review section |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/reservation.rs | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L35: Worker cleanup transfers and exactly-once return (R063) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L51: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L89: G1-V first-build evidence R102 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/reservation.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2A344871E370478616DB-9E73E878F3 | 14 | requirement_group |
| REQ-2A344871E370478616DB-53D0C7ED15 | 19 | requirement_group |
| TEST-2A344871E370478616DB-2B1D6194EB | 24 | evidence_group |
| TEST-2A344871E370478616DB-0154D4FC09 | 125 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: authorized current parent/child scope and checked quantity vector. Output: unique owned reservation identity/generation with held capacity or no new hold. States conceptual: Held → Transferred or Released; transferred predecessor cannot refund successor.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [accounting boundary](accounting.contract.md) · [budget boundary](budget.contract.md) · [admission boundary](admission.contract.md) · [usage boundary](usage.contract.md).

### Normative behaviour and paired acceptance

**REQ-2A344871E370478616DB-R147-01.** MUST check every supported dimension and ancestor/child capacity before a single atomic grant publication. Serialize only the accounting decision, never await external I/O while owning the accounting synchronization. On late refusal leave all previous held units unchanged.

**TEST-2A344871E370478616DB-R147-01 (NotRun; verifies REQ-2A344871E370478616DB-R147-01).** Parent cap memory 10/work cap 20; two concurrent children request memory 6/work 3 each, at most one succeeds. With available memory 6/work 2 and request 6/3, no partial memory hold and unchanged preexisting counters.

**REQ-2A344871E370478616DB-R147-02.** MUST transfer held ownership atomically to retained stage/root with generation-bound handle and release exactly once. Cancellation releases only current owned scratch/stage, not transferred root or another equal-sized grant. Drop/cleanup after transfer has no successor refund; old pinned root retained until last pin.

**TEST-2A344871E370478616DB-R147-02 (NotRun; verifies REQ-2A344871E370478616DB-R147-02).** Parent cap 5, hold 4, transfer 2 to child B (pool 1), cancel A (pool 3), stale A close (pool 3), release B (pool 5). Compare ledger identities/amounts and no hidden overbooking. LV7 old root stays charged until last reader is released.

### Applicability, inherited policy and residual decisions

No persisted ledger, transaction decision, physical allocator or worker scheduling inside reservation. Actual root/snapshot lifecycle supplied by owners.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Concrete synchronization and failure injection mechanism require Safe Rust and G1-V implementation review; no semantic limits on child count.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 158 — G1-V semantic reconciliation

### Prequalified root ticket ownership

Reserve/prepare complete candidate reservation ticket and required ownership metadata before publication. The provider root switch adopts that exact already-qualified ticket with its prechecked identity; it must not call a fallible resource reservation, reallocate, release/reacquire quota, wait on another lock or invoke accounting callback inside the publication boundary. Existing synchronized resource accounting establishes the charge before that boundary. The private candidate retains the ticket if switch refuses and can release only after actual abandoned backing drains. On installed root the ticket stays with its current/root/child dependencies until owner-proved final release; old ticket holders and repeated close cannot refund it. Ledger observation may confirm owner change separately, but is not a second capacity charge or a commit witness.

### Shared resource-owner custody vocabulary

The resource owner defines the exact original native RequestGrant, RetainedTicket and ChargedBuffer<T> types for first-profile callers. RequestGrant is an admitted, scoped, checked owner grant; RetainedTicket is the single counted owned reservation identity moved to retained backing; ChargedBuffer<T> is a generic custody envelope holding owner-supplied backing T and the exact matching ticket, not a second allocator, storage owner or new grant. Construct and transfer only through checked resource-owned admission/custody operations after observed capacity and the backing identity agree with the reservation. Do not mint them from copied descriptors, expose unchecked constructors or offer infallible clone of a charge-bearing identity. Borrowing never duplicates backing or quota; a distinct independently charged copy needs fresh admitted capacity. Refused privately allocated excess must be disposed by its owning backing provider before returning the original held ticket, as already specified. Core may narrowly re-export/pass through these same resource-owned types and identities; existing model/schema/catalog dependency paths consume them without making their own grant or budget. No extra internal dependency or new authority is introduced. The generic envelope does not allocate T, decide physical ownership, or execute provider callbacks under the ledger or publication lock.

Controlling design references: [admission.contract.md](admission.contract.md) · [accounting.contract.md](accounting.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [retention.contract.md](../../samueldb-mvcc/src/retention.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [lib.contract.md](lib.contract.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md).

**REQ-2A344871E370478616DB-R158-01.** MUST preserve prequalified reservation identity across one root switch without any release/reacquire or fallible second accounting action during publication.

**TEST-2A344871E370478616DB-R158-01 (NotRun; verifies REQ-2A344871E370478616DB-R158-01).** NotRun: prepare ticket T=6 units, inject successful root switch with no allocation/callback hooks permitted; assert one root takes T, available capacity unchanged, stale candidate close cannot refund T, final root/borrow drain returns precisely 6 once. Separately refuse switch and verify candidate ticket settles only after backing disposal.

**REQ-2A344871E370478616DB-R158-02.** MUST preserve the same resource-owner RequestGrant, RetainedTicket and ChargedBuffer<T> identity through Core re-export and owner custody transfer, without unchecked construction or infallible charge clone.

**TEST-2A344871E370478616DB-R158-02 (NotRun; verifies REQ-2A344871E370478616DB-R158-02).** NotRun: admit grant G and ticket T, wrap qualified owner backing B in ChargedBuffer<T>, pass it through Core-facing model/schema path and transfer to a retained root; verify original ticket identity unchanged and one charge. Attempt copied-descriptor construction and a charge-bearing clone through public façade; require refusal or unavailable API. Dispose separately rejected excess backing before original ticket refund.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### ID1 allocation evidence and prospective checkpoint capacity
Before possible standalone reservation submission, the transaction owner requests checked work/byte capacity for exact record, frozen descriptor/request and eventual retained allocation entry plus checkpoint representation bounds. Resource owns only capacity/ticket decisions, not catalog high-water or physical extent generation. Check requested and actual observed capacity with existing same-owner custody; if complete retained obligations cannot be admitted, refuse prior to reservation without burn. After submission with uncertain proof retain required owner charge/fence; after proven reservation, ID burn remains permanent even when transient backing or staging safely drains. Allocation ledger retention is a storage obligation kept through verified checkpoint and lifetime of the candidate store; no quota refund solely because a create aborted or raw ID became invisible. No automatic prune, spill or fallback; refuse new effects when actual capacity insufficient. SHA-256 checked input representation remains independently bounded.

Controlling design references: [accounting.contract.md](accounting.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md) · [metadata.contract.md](../../samueldb-checkpoint/src/metadata.contract.md).

**REQ-2A344871E370478616DB-R160-01.** ID1 admission MUST prove prospective retained capacity before standalone reservation and preserve all required evidence after failed create, without converting memory cleanup into ID reuse.

**TEST-2A344871E370478616DB-R160-01 (NotRun; verifies REQ-2A344871E370478616DB-R160-01).** NotRun: deny eventual allocation-entry capacity with H=1; no append/issue. In second case qualify reservation ID2, then fail create and drain private candidate; H2 and allocation entry remain protected; a subsequent undergrant refuses rather than pruning entry.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-2A344871E370478616DB-R162-01.** On archive staging, reservation custody MUST transfer exact held member tickets to the verified consumer or retain original ownership until confirmed disposal; the lifetime of an archive temporary never changes source allocation burn.

**TEST-2A344871E370478616DB-R162-01 (NotRun; verifies REQ-2A344871E370478616DB-R162-01).** NotRun: Cancel after handing one ticket to the reader; hold persists until the last exact borrower drains, then releases once, while original burned ObjectID remains unchanged.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 166 — Architecture and owner boundary reconciliation

Use one `ChargedBuffer<StagedReadResult>` for the completed Q0 result, with the original RetainedTicket linked to attempt, measured backing including projected metadata, and reserved owner transition. Resource supplies exact custody and ownership transition, not output authority/comparison. Before entering the finish gate, prepare any fallible allocation/accounting transition resources, and keep data private. At the owner gate move the whole already checked envelope once if and only if attempt/parent/auth/lifecycle checks succeed. No allocation, app code or destructor with effects executes inside the gate; on denial detach the unpublished owner-local state and drop/settle outside the synchronization boundary. On success the recipient holds the original charge until release, and a later cancel/close cannot reclaim it from the recipient. No public unchecked constructor, ticket clone, alternate byte proof or new serialization.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md) · [admission.contract.md](admission.contract.md).

**REQ-2A344871E370478616DB-R166-01.** Reservation MUST pair the final buffer with its original attempt-bound retained ticket and preserve one owner on success or restore the same private custody on pre-transfer refusal.

**TEST-2A344871E370478616DB-R166-01 (NotRun; verifies REQ-2A344871E370478616DB-R166-01).** NotRun: after complete scan, race a local scope fence with finalize. On fence-first result bytes never leave attempt, clean once; on transfer-first the delivered result retains its charge despite later fence and only recipient drop refunds it.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 synthetic local typed reference read only. Transaction owns finish settlement through the same Core lifecycle guard as public close and revocation; Security determines grant sufficiency; Resource owns accounting and ticket custody. Existing cells, formats, graph, and policy engines remain unchanged.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md) · [accounting.contract.md](accounting.contract.md).

**REQ-2A344871E370478616DB-R167-01.** MUST prepare every fallible increment, validation, and capacity/transition reservation outside the Core lifecycle guard invoked by Transaction. Under the guard perform only the prevalidated nonfallible move of existing private buffer plus original ticket, with no callbacks, deleter, allocation, reentrant owner call or new lock needed. On refusal detach cleanup for the original owner outside the guard; there is never an uncharged or doubly-owned intermediate.

**TEST-2A344871E370478616DB-R167-01 (NotRun; verifies REQ-2A344871E370478616DB-R167-01).** NotRun: Use an instrumented ticket with an effectful destructor and an exhausted transition reserve. Preflight failure keeps original private custody; gate instrumentation observes zero calls, allocations or drops. In success path recipient receives same ticket and later closes it once outside the guard.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 175 — Immutable source admission for U1-F

U1-F initially takes one source-local custody chain for captured bytes, name backing and complete inventory. Same retained tickets follow moves, not serialized identity labels. Scope or resource refusal leaves source custody with current owner until all internal views are drained and exact backing released; never hand source tickets to the redacted sink. Binding policy determines eligibility; reservations grant no read authority on their own.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](budget.contract.md) · [admission.contract.md](admission.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md).

**REQ-2A344871E370478616DB-R175-01.** Exactly one owner of each U1-F retained source ticket MUST survive admission, transfer or refusal until its original backing has no observers.

**TEST-2A344871E370478616DB-R175-01 (NotRun; verifies REQ-2A344871E370478616DB-R175-01).** Instrument F-FENCE: after cancellation check original source charge is not released while the last private view remains; drop view then backing and observe one refund, no report-held source charge.


## Revision 176 — Real-source qualification boundary for U1-H

Separate archive source lease release from deallocation of verifier-private buffers. Do not settle host handle custody merely because the reader stops awaiting it, closes a local wrapper, or finishes digest comparison. Retain original obligation under current owner until supported confirmation; release exact charged backing where actually disposed. Redacted report retains no source handle, ticket or release authority. No automatic cleanup through a replacement snapshot or a write-back.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](budget.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2A344871E370478616DB-R176-01.** Source reservation custody MUST remain identifiable until the original host drain and release are confirmed; ambiguous release MUST NOT release the whole charge early.

**TEST-2A344871E370478616DB-R176-01 (NotRun; verifies REQ-2A344871E370478616DB-R176-01).** H5: resolve all member bytes but withhold archive-level source drain acknowledgment. Archive success is withheld; original reservation remains tracked without re-open.


## Revision 182 — U1-F exact per-file implementation handoff

Sealed owned source inventory, names and payload move with original retained tickets exactly once. Private borrowing does not duplicate a ticket; candidate report or separate owned buffer needs separate admitted identity. Drain borrows/backing before settling/refunding. Ambiguous drain retains cleanup ownership and forbids terminal success while retaining original evidence.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](budget.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2A344871E370478616DB-R182-01.** Reservation MUST bind settlement to original owner/backing/attempt, release exactly once only when backing is drained, and avoid allocator, caller callbacks or effectful destructor under the terminal guard.

**TEST-2A344871E370478616DB-R182-01 (NotRun; verifies REQ-2A344871E370478616DB-R182-01).** cancel after first digest chunk while member borrow still live. No release until drain; inject ambiguous drain and observe no successful verdict or second refund. After verified drain original ticket returns exactly once.


## Revision 184 — U1-F terminal arbitration and cleanup evidence

Track source backing, charged verification scratch, and admitted result capacity separately. Accepting cancellation or preparing a candidate does not release live backing. Match every release to its original owner and actual custody; unconfirmed source cleanup cannot be paid by releasing result capacity. No release request, allocation or fallible transition inside terminal arbitration.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](budget.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2A344871E370478616DB-R184-01.** Resource MUST keep unresolved source and scratch obligations separate from result capacity and never refund a source based solely on terminal or delivery status.

**TEST-2A344871E370478616DB-R184-01 (NotRun; verifies REQ-2A344871E370478616DB-R184-01).** T-04: last view gone but disposal confirmation incomplete; original charge held and no published result.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

Track staging, key, permutation, scratch and prepared output obligations by their actual allocation owner, not by row labels. Index rotation may change read/write role without changing custody. Drop unused backing outside publication gate. If a prepared output is retained across cleanup, move only its original eligible charge to receiver; failure or cancellation cannot release unconfirmed scratch/source. Duplicate cleanup must identify same obligation.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [accounting.contract.md](accounting.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [cancellation.contract.md](../../samueldb-query/src/cancellation.contract.md).

**REQ-2A344871E370478616DB-R187-01.** Reservation MUST prevent double refund or untracked backing during buffer swaps and result transfer.

**TEST-2A344871E370478616DB-R187-01 (NotRun; verifies REQ-2A344871E370478616DB-R187-01).** O-17: rotate two index buffers on odd merge passes and deny final output admission; each private obligation disposed once under original owner, no transfer charge.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

First ordered reference cell fixes privately admitted capacities per attempt, with actual qualified volatile backing measured and held; it does not use unqualified allocator growth. The next accepted row beyond the stage capacity refuses before storing the occurrence, even though its actual input read may already be observed and charged. Exact owned value backing and output coexist independently. Do not release stage reservation merely because accepted count is smaller; release only actual disposed capacity under prior custody. This narrows Rev188 general ordered growth example for this cell.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md) · [accounting.contract.md](accounting.contract.md) · [estimate.contract.md](estimate.contract.md).

**REQ-2A344871E370478616DB-R189-01.** Reservation MUST enforce fixed-per-attempt admitted stage capacity and exact retained value backing, not a global semantic ceiling.

**TEST-2A344871E370478616DB-R189-01 (NotRun; verifies REQ-2A344871E370478616DB-R189-01).** O-27: compare capacities two and three against same three accepted occurrences; two refuses without partial result, three can proceed if all other grants and final gates pass.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

Use existing charged owned envelope and scoped child tickets for exact ordered Query output; no minting duplicate resource authority. Hold entitlement while its subtickets/backings are outstanding, and transfer the complete output only when all constituent ownership is prepared. Disposing a stage key or index must never release a child charge retained by result. Refusal keeps unconfirmed backing fenced; unused unassigned entitlement can settle only under the original accounting owner after proving relevant obligations ended.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [admission.contract.md](admission.contract.md) · [accounting.contract.md](accounting.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md).

**REQ-2A344871E370478616DB-R190-01.** Reservation MUST distinguish exact child custody from aggregate entitlement and settle it without double refund.

**TEST-2A344871E370478616DB-R190-01 (NotRun; verifies REQ-2A344871E370478616DB-R190-01).** O-44: stage disposed before result gate; release only stage custody, keep result children held; success moves output exact original charge, recipient drops once.


## Revision 215 — Exact attempt lineage and destination custody

**REQ-2A344871E370478616DB-R215-01.** A dedicated split_attempt MUST transfer existing charge to a fresh owner-issued lineage, retain that lineage across ordinary descendant splits, and reject re-rooting an already attempt-bound grant. The opaque marker compares the existing ledger identity and attempt-root id. BufferCustody MUST separately compare the exact designated retained ticket id and ledger; sibling buffers of the same lineage cannot substitute. Both comparison values are non-authorizing and nonallocating, cannot mint, cancel or transfer charge, and do not prove scan/authentication or actual release.

**TEST-2A344871E370478616DB-R215-01 (NotRun for full acceptance; scoped evidence below).** Local reservation::attempt_tests::unique_attempt_lineage_survives_descendants_but_not_siblings passed; independently admitted and foreign same-numbered grants refuse, descendant matches, same-attempt sibling matches lineage but not exact custody, and charge returns to zero. Existing Resource and actual G1-V host tests passed with updated layout. Real Q0 owner binding and acceptance NotRun.

This candidate retains all previous contract text and leaves broader maturity, runtime and provider approval unchanged. No public Q0 path, format, durable profile, dependency or remote change is asserted.


## Revision 223 — Scoped D1C-ID1 foundation candidate

**REQ-2A344871E370478616DB-R223-01.** Prepared durable reservation holds both exact already admitted child tickets and may cancel only prior to provider submission. begin_submission consumes the preparation and transfers original transient grant plus separately owned retained evidence hold. Post-possible-submission unresolved evidence hold Drop fences and retains charge; it never auto-refunds on decode/create failure. Only owner-confirmed store retirement/drain permits exact retained hold settlement. Resource never decides ID burn, provider submission or retirement truth, and held evidence is prospective quota not verified allocation record.

**TEST-2A344871E370478616DB-R223-01 (verifies REQ-2A344871E370478616DB-R223-01).** Synthetic committed-or-uncertain provider path: transient release leaves independent retained hold, another undergrant refuses, qualified lifetime retirement releases exact retained charge, unknown retirement fences and cannot mint fresh grant. Runtime/host qualification and actual durable transaction acceptance remain NotRun.

## Rev243 linked diagnostic gate
**REQ-2A344871E370478616DB-R243-01.** AttemptLineage::matches_root_grant compares exact private original root reservation ordinal and ledger in addition to existing matches_grant lineage. Descendant grant matches lineage but never exact root. This is read-only, no Resource lock or new authority. Exact root identity does not attest separate descendants drained, settlement, release, source pin, authentication or authorization. Preserve all existing grant/BufferCustody behavior.
**TEST-2A344871E370478616DB-R243-01 (Pass, local Resource).** original_attempt_root_is_not_a_descendant rejects zero-bound descendant and parent, matches exact root, all known charges settle. Existing descendant behavior preserved; ordinary Resource G1-V and D1C tests and strict Clippy.

## Rev245 independently enrolled provider diagnostic accounting
**REQ-2A344871E370478616DB-R245-01.** Selected diagnostic_drain_charge reserves actual retained ownership size using original attempt grant lineage, no arbitrary semantic cap. Private ledger pointer + non-reused reservation identity captured in expectation. Charge matches_attempt checks exact same original ledger+attempt root, not just copied metadata. Consuming finish_local checks ledger availability and performs actual Resource settlement before emitting move-only same-reservation marker; lost original charge or failed availability retains unresolved debt. Matching is exact private ledger/id, not siblings or prior settlement. Marker explicitly cannot attest FD closure, actual provider release, semantic pin or authorization. Concrete selected Native-owner method performs actual checked handle/fence drain before consuming charge and independently returns its own proof; host checks that proof separately. Direct Resource use cannot mint physical authority or release data.
**TEST-2A344871E370478616DB-R245-01 (Pass, local Resource fixture).** exact_charge_settlement_is_not_sibling_or_prior_marker rejects unrooted claim, prior, sibling, foreign marker and foreign grant, known accounting zero. lost_diagnostic_charge_fences_without_settlement tests actual unresolved fence, no subsequent charge or marker. Compile-negative raw constructor. Actual Native owner proof independently tested.

## Rev246 original retained-source diagnostic obligation
**REQ-2A344871E370478616DB-R246-01.** Existing diagnostic Resource expectation matches_charge compares private exact ledger+reservation identity of still-owned underlying grant without locking, allocation or mutation. Independent same-attempt sibling or prior/foreign charge is not interchangeable. Match proves actual exact accounting object still owned by borrowed charge; neither descriptor closure, physical retention, rights, production pin nor source semantics. Core requires exact borrow through diagnostic final gate and presents one terminal permit to actual Native owner before checked concrete release.
**TEST-2A344871E370478616DB-R246-01 (Pass, local Resource fixture).** Existing exact_charge_settlement_is_not_sibling_or_prior_marker additionally checks correct live retained charge, foreign and same-lineage sibling refusal; prior marker, ordinary Resource behavior preserved, known charge zero. Strict selected/ordinary checks.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-2A344871E370478616DB-R257-SETTLE-01.** Doc79 SETTLE-04 exact disposal protocol design only: precharge independent successor grant, Core/Registry bookkeeping capacity, complete retained evidence and original child/old lease disposal escrow. The exact original child and old lease grants move once to their proper selected owner escrow; owner callbacks/disposal outside Core/Registry gate, retain accounting identity and pending marker until positive checked exact original settlement. Unknown/failed grant disposition, dropped escrow or possible effect cannot refund, recreate, split or relabel an original obligation. Original once-only accounting result must be independently resolvable by exact original identity before any selected transfer; do not retry consuming release or infer original settlement from later totals. New successor grant remains separate and precharged, no original grant transfer by token copy. Known unrelated diagnostic backing disposed by its actual owner; unresolved backing remains held. Capacity host-policy/fallible checked arithmetic, no arbitrary semantic data cap. Existing Resource runtime does not yet supply a durable settlement authority; production restart remains held.
**TEST-2A344871E370478616DB-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Rev258 — Selected exact original disposal escrow

The default-off private-disposal-fixture selector implements the Resource part of approved Doc79 S2/S3 only. Read the exact original reservation identity/held amounts without locking; independently precharge the measured inline marker and eventual receipt from a distinct same-ledger grant before the owner gate transition. The prepared escrow expectation ties the original reservation to its unique independently reserved marker ID. Bind only the exact moved original with unchanged identity/lineage/held amounts, once, outside the owner gate; wrong input returns its actual original untouched grant to its owner, which MUST retain/fence it if unresolved. No identity relabel or grant minting. Known pre-selection cancellation releases the still-unbound marker only; after bind cancellation refuses and unresolved Drop retains actual charges and fences. Positive settle is owner-called only after independently confirmed complete dependent disposal; original and unique marker are settled together via one checked Resource accounting transition. The noncopyable receipt can match exact original and original escrow expectation; no public constructor. Failed accounting never returns a receipt or retries Drop settlement. No physical/provider or Core/Registry authority is inferred; owner must positively reconcile exact observation before S4 and never reactivate old writer. Production durable recovery remains held.

The selected escrow expectation also compares its full original reservation identity before owner gate selection (same exact Resource ledger pointer, nonreused reservation ID, attempt lineage and held quantities). This lock-free compare does not settle, disclose underlying reservation identity, or authorize transition. A separately same-ledger sibling or foreign-ledger expectation refuses before selection.
