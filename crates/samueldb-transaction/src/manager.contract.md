---
document_id: "SDB-DOC-BA6A2FB6728DBDA7EE97"
title: "Rust contract: crates/samueldb-transaction/src/manager.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/manager.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/manager.contract.md"
implementation_path: "crates/samueldb-transaction/src/manager.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BA6A2FB6728DBDA7EE97-813FFB0E44","REQ-BA6A2FB6728DBDA7EE97-6D2BA34116","REQ-BA6A2FB6728DBDA7EE97-R150-01","REQ-BA6A2FB6728DBDA7EE97-R150-02","REQ-BA6A2FB6728DBDA7EE97-R156-01","REQ-BA6A2FB6728DBDA7EE97-R156-02","REQ-BA6A2FB6728DBDA7EE97-R157-01","REQ-BA6A2FB6728DBDA7EE97-R159-01","REQ-BA6A2FB6728DBDA7EE97-R160-01","REQ-BA6A2FB6728DBDA7EE97-R161-01","REQ-BA6A2FB6728DBDA7EE97-R163-01","REQ-BA6A2FB6728DBDA7EE97-R167-01","REQ-BA6A2FB6728DBDA7EE97-R170-01","REQ-BA6A2FB6728DBDA7EE97-R194-01","REQ-BA6A2FB6728DBDA7EE97-R224-01"]
test_ids: ["TEST-BA6A2FB6728DBDA7EE97-A2E94225D0","TEST-BA6A2FB6728DBDA7EE97-BA52C79176","TEST-BA6A2FB6728DBDA7EE97-F65CC7DFC2","TEST-BA6A2FB6728DBDA7EE97-R150-01","TEST-BA6A2FB6728DBDA7EE97-R150-02","TEST-BA6A2FB6728DBDA7EE97-R156-01","TEST-BA6A2FB6728DBDA7EE97-R156-02","TEST-BA6A2FB6728DBDA7EE97-R157-01","TEST-BA6A2FB6728DBDA7EE97-R159-01","TEST-BA6A2FB6728DBDA7EE97-R160-01","TEST-BA6A2FB6728DBDA7EE97-R161-01","TEST-BA6A2FB6728DBDA7EE97-R163-01","TEST-BA6A2FB6728DBDA7EE97-R167-01","TEST-BA6A2FB6728DBDA7EE97-R170-01","TEST-BA6A2FB6728DBDA7EE97-R194-01","TEST-BA6A2FB6728DBDA7EE97-R224-01"]
referenced_requirement_ids: ["F04","F05","F11","F13","F67","P099"]
prior_document_sha256: "e1dc9e7319f876f6af81600f8dd6848d3375ef1346c5dc6eeaea63d8f8f01fb6"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5587a4f4363c8e881d726a5a3e47b5ad968fadca87576639b03b01bc49c59099"
paired_requirement_tests: [{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R150-01","test":"TEST-BA6A2FB6728DBDA7EE97-R150-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R150-02","test":"TEST-BA6A2FB6728DBDA7EE97-R150-02","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R156-01","test":"TEST-BA6A2FB6728DBDA7EE97-R156-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R156-02","test":"TEST-BA6A2FB6728DBDA7EE97-R156-02","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R157-01","test":"TEST-BA6A2FB6728DBDA7EE97-R157-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R159-01","test":"TEST-BA6A2FB6728DBDA7EE97-R159-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R160-01","test":"TEST-BA6A2FB6728DBDA7EE97-R160-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R161-01","test":"TEST-BA6A2FB6728DBDA7EE97-R161-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R163-01","test":"TEST-BA6A2FB6728DBDA7EE97-R163-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R167-01","test":"TEST-BA6A2FB6728DBDA7EE97-R167-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R170-01","test":"TEST-BA6A2FB6728DBDA7EE97-R170-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R194-01","test":"TEST-BA6A2FB6728DBDA7EE97-R194-01","status":"NotRun"},{"requirement":"REQ-BA6A2FB6728DBDA7EE97-R224-01","test":"TEST-BA6A2FB6728DBDA7EE97-R224-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
---

# Rust contract: crates/samueldb-transaction/src/manager.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/manager.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md), [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized context and available coordinator grant produce admitted root transaction or refusal.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Track writer fence and assigned positions; close admission while prior durability ambiguous.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
WriterFenced or Unavailable does not create speculative competing authority.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lose barrier proof, then request another writer and verify no second ordering assignment.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C read and write admission (R061)

`BeginRead(&D1cReady, RequestedIsolation, ScopedGrant) → D1cRead`; `BeginWrite(&D1cReady, RequestedIsolation, ScopedGrant) → D1cWrite`. Before reserving transaction state, verify supported exact requested isolation and authorized fixture context. Bind frontier/catalog/policy and pin coherently under one admission boundary. A single exclusive mutable writer lasts until terminal publication, explicit proven abandonment or fencing. Reader cannot upgrade to write; use new admission and fresh cut. Admission while prior persistence is ambiguous refuses, never evicts old authority or borrows previous fence. Requested Serializable is either admitted under the named serialized guarantee or explicitly unsupported; no snapshot downgrade. Fixture termless single-writer scope: racing second writer finds Busy before staging; closing cannot open a second writer while unresolved old I/O can still mutate active root.

## LOCAL-OCC1 private admission and FIFO decision tickets (R062)

Baseline BeginWrite still admits only one writer and returns Busy to a competing caller; no hidden queue. Candidate BeginConcurrentWrite pins coherent base cut and catalog/type/comparator profile under a separately granted unique private writer context. After stage freeze, EnqueueDecision binds original identity/digest, scoped observations and current writer incarnation. First reserve one bounded slot, live journal pin and a conservative complete terminal/publication budget; if any fails return refusal without assigning a ticket. Allocate nonreused monotone sequence per authority incarnation, no wrapping. Head of live sequence only owns immediately following validation; no overtaking a validating/deciding head. Waiting cancellation/expiry detaches that entry and only its resources before seal, with no durable abort implied. A stale wake cannot re-enroll a closed ticket. Fixture A,B,C at capacity 3: D refuses with no ticket, B cancels, A validates/publishes then C validates at updated H.

## Fenced shared-to-exclusive lock conversion (R076)

A root may hold one pending wait with checked nonreused attempt nonce and root incarnation. Queue, grant, timeout or cancel callback must match that current wait and recompute authorization/compatibility under arbitration. A stale callback cannot grant or release a later hold even when resource and transaction IDs match.

## Transaction ownership, identities and staged resource lifetimes (R081)

Bind admission to one root incarnation and an owned resource grant. Interleave admission with close/fence at a defined arbiter boundary: either the root is registered before close and remains tracked until its disposition is known, or it is refused without publication or leaked grants. Closing the root registry prevents new children but does not classify every existing root as aborted.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-001), [M14-017](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-017).

The lifecycle owner accounts for live grants, pinned snapshots, staging and outstanding resolutions under stable transaction identity. Budget expiration first closes new work and requests bounded cleanup; it cannot silently mark a protected in-doubt decision aborted. Test a running snapshot that exceeds new-work policy while outstanding durable handoff remains resolvable.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: admitted scope, requested operation/isolation and owner lifecycle gate. Output: pinned Read, exclusive Write or refusal. Check scope then profile; arbitrate the sole writer and snapshot as one decision. Losing concurrent writer receives Busy without retaining pin, overlay or grant. Release after terminal decision/qualified cleanup, not just when caller starts waiting for commit. Read-only callers never upgrade to writer by first mutating.

## Paired interface R090 · F05

[Integration rule F05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f05) · [Counterpart](../../../crates/samueldb-resource/src/admission.contract.md).

F05 consumer of resource/src/admission: pair authorized reservation with successful arbitration of requested profile/role and exact captured snapshot; without writer lease all untransferred reservations are released and Busy is not a state transition. Explicit LOCAL-OCC1 remains a separate qualification from the one-writer path. Compare reservation balances and creation of writer identities in paired competing schedule.

## Paired interface R093 · R06

[Integration rule R06](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r06) · [Counterpart](../../../crates/samueldb-mvcc/src/snapshot.contract.md).

R06 producer paired with mvcc/src/snapshot: place writer admission/arbitration apart from read-publish capture; for initial G1-V/D1C hold one writer logical lease without holding short publication guard across private work or durable I/O. Fixture writer blocked before storage barrier leaves old reader working on its immutable pin while second writer is Busy or follows named bounded policy.

## Implementation acceptance R094-ROOT-07

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-07. Arrange A with exclusive G1-V write ownership and R with a pinned previous read. While A reaches private-stage wait, issue B BeginWrite and independently scan R. B returns Busy with no staging grant held; R remains eligible at old cut without waiting on a shared writer guard. Abort A before publication and admit a freshly requested B against the coherent current base. Compare exact counts of owner creation, published roots and residual grants.

## End-to-end schedule R099-T03-2

[Implementation schedule T03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t03) · [Step 1](../../../crates/samueldb-resource/src/admission.contract.md#end-to-end-schedule-r099-t03-1) · [Step 3](../../../crates/samueldb-transaction/src/state.contract.md#end-to-end-schedule-r099-t03-3). Documentary acceptance only; not executed.

T03 · Step 2 of 3. First admit writer A and overlapping pinned reader R; attempted writer B while A owns writer lease returns Busy and grants are unwound except A/R legal holdings. A is paused at private staged effect, so R sees the previous coherent root without needing writer release. A's eventual cancellation must close old ownership before fresh B request captures new cut.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Exercise R099-T03's quota-versus-writer case. Bind distinct reservation IDs and writer attempt IDs, pause A before effects and serve pinned reader R. B's Busy must coincide with no second writer ownership and its private reservation returned; exact record of a successful R read is required, not a claim based on no timer timeout.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use current scoped database/lifecycle evidence and a resource admission grant, then arbitrate the native single-writer lease for G1-V. Return a private stage only to its holder; concurrently give eligible readers pinned coherent roots without waiting on the writer's private work. Busy unwinds request-owned grants, and allowance never permits a second writer.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

With valid grant and no current writer, give G1-V exactly one writer stage. If A owns that lease, B returns Busy and only B's private resources unwind; an eligible pinned reader remains legal while A is staged. A late callback for A must not close B once independently admitted. Retry as a fresh current admission only after the contention boundary is gone.

## Master clause reconciliation R118 M14-025

[Pinned master clause M14-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L727-L727) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-025). Reviewed-partial; design only, runtime NotRun.

G1-V allows one writing lease per admitted instance with independently counted reader holds. A second writer with adequate resource grant still receives Busy and relinquishes only its own reservations. Separate optional concurrent-write implementations require their qualified isolation and conflict owner; neither a reader snapshot nor spare capacity implicitly widens G1-V.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V release depends on observed native arbitration of exactly one writing lease with overlapping coherent readers. Budget or a free task slot cannot admit another writer. Busy must unwind only the denied attempt's provisional holds; if it affects the live writer or blocks all old snapshot reads, fix manager before proceeding.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use already approved core lifecycle and resource admission evidence plus the owned local transaction state; use storage-API ports, not a concrete provider. A scheduler or server cannot supply the single-writer lease. Issue that lease only from the real manager after exact scope admission, and deny while retaining unrelated readers when the slot is busy.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-WRITER-HANDOVER: Align two BeginWrite calls behind a test barrier and capture each admission decision plus admission lease ownership. Require one admitted writer and one Busy while it holds the permit; a read still pins a coherent frontier. On refusal or abort confirm subsequent writer admission and baseline permit accounting.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L109: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L85: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R085 | Review section |
| Concurrency | L35: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Scalability | L33: literal candidate | Review context |
| Determinism | L23: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L91: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L35: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L79: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BA6A2FB6728DBDA7EE97-813FFB0E44 | 12 | requirement_group |
| REQ-BA6A2FB6728DBDA7EE97-6D2BA34116 | 17 | requirement_group |
| TEST-BA6A2FB6728DBDA7EE97-A2E94225D0 | 22 | evidence_group |
| TEST-BA6A2FB6728DBDA7EE97-BA52C79176 | 79 | evidence_group |
| TEST-BA6A2FB6728DBDA7EE97-F65CC7DFC2 | 115 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns local transaction admission and writer lease lifecycle; consumes current scoped context, role/profile and resource authorization and returns pinned reader/exclusive writer or refusal. It serializes decisions, not long-lived shared reads.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [commit.contract.md](commit.contract.md) · [durability.contract.md](durability.contract.md) · [state.contract.md](state.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [snapshot.contract.md](../../samueldb-mvcc/src/snapshot.contract.md).

### Normative behaviour and paired verification

**REQ-BA6A2FB6728DBDA7EE97-R150-01.** MUST arbitrate baseline G1-V and D1C exclusive logical writer lease and capture exact coherent snapshot under qualified owner. A losing BeginWrite returns Busy without its provisional pin/overlay/grant; readers continue on current immutable root. No read-to-write upgrade.

**TEST-BA6A2FB6728DBDA7EE97-R150-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R150-01).** Two BeginWrite calls synchronized at admission with separate tentative reservations: exactly one acquires writer lease and one Busy; independently pin read at old frontier while winning writer stages; losing holds return to baseline. Attempt mutation with read handle: reject before creating writer. Close/abort winner and admit next with fresh snapshot.

**REQ-BA6A2FB6728DBDA7EE97-R150-02.** MUST retain writer/decision fence after possible durable terminal or ambiguous barrier, not release on client timeout/close. Resume authorized original resolution and deny incompatible admission until proved outcome and coherent root recovery. G1-V never asks for durable proof; optional OCC uses private leases but one serialized decision lane.

**TEST-BA6A2FB6728DBDA7EE97-R150-02 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R150-02).** D1C terminal attempt returns uncertain barrier: close caller and request new write; remain fenced with no new marker or speculative authority. Resolve original with verified owner decision, materialize complete root or remain fenced; verify lease release only after qualified recovery. Compare old reader pin and current admission independently.

### Applicability and open decisions

One-writer profiles do not implement LOCAL-OCC1, lock conversion or distributed authority; manager receives resource/MVCC/core evidence without assuming provider ownership.

**Open before D4:** Exact native synchronization, lifecycle generation, lease release and qualified provider proof require implementation and fault testing.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Single-writer gate and lock ordering

Manager receives host-owned instance gate via injected owner port; no independent writer mutex or queue. Before acquiring instance mutex, verify requested isolation=SerializableWrite and capability/scope, obtain checked provisional grant and prepare all required registry/token capacity using resource owner. Under gate revalidate incarnation, Open state, current scope evidence and fresh qualified monotonic deadline sample, verify no current writer, capture current root stamp and counted base pin and install a freshly allocated nonreused WriterId in the same state transition. Losing BeginWrite observes Busy without exposing a pin or consuming the winning writer's credit; unwind only own provisional allocations outside gate. Reader admission shares the gate but does not acquire writer slot. BeginRead cannot upgrade to writer. Close and cancel mark exact owner state under mutex; no hidden waiter queue or generic deadlock machinery in G1-V. Writer stays exclusive through terminal commit/refusal/Abort and until its private mutation authority is detached/fenced. Any outstanding child immutable dependency remains counted separately until drain; no subsequent writer can access prior private state. Detach under gate, dispose outside, then acknowledge grant return. No call from locked gate into external policy/resource, arbitrary clock/provider callbacks, or allocator; only the prequalified bounded local monotonic tick read may execute at final admission; reservation/grow preparation is separate from final admission assignment.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [state.contract.md](state.contract.md) · [commit.contract.md](commit.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-BA6A2FB6728DBDA7EE97-R156-01.** Writer ownership, base-root count and coherent stamp MUST install together under the single instance admission mutex; competing admission MUST not leak a provisional pin or resource charge.

**TEST-BA6A2FB6728DBDA7EE97-R156-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R156-01).** NotRun — Two writers request at one barrier with separate reserved ledger entries; one WriterId wins, other Busy and returns own reservation after cleanup. Reader acquired during winner staging sees old root.

**REQ-BA6A2FB6728DBDA7EE97-R156-02.** A stale cancellation or cleanup MUST not mutate a successor writer, and private write authority MUST be detached before release of the slot.

**TEST-BA6A2FB6728DBDA7EE97-R156-02 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R156-02).** NotRun — Abort W8, admit W9 after detachment, deliver delayed W8 cleanup; verify W9 still owns its own lease and overlay, old immutable child counts only drain separately.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

Before modifying any manager-gate admission field, compute/check prospective next private WriterId/PinId, dependency increments, all native index conversions and reserved registry capacity, current exact root stamp, live gate scope, cancellation/deadline and grant ownership. Commit the writer slot and one counted current base pin together with checked resulting state; if any prerequisite fails there is no installed writer, no exposed base token, no dependency debit against unrelated owner and no half-advanced admission state. Monotone identity counters reserved for a failed candidate may be retired (never reused) but cannot become a live admission. The writer token contains its exact counted base pin; any read copy or scan on writer uses only that pin plus its owner-composed private overlay, not fresh independent PinCurrent selection. Release that base edge once on terminal detach/drain; outstanding child dependencies remain registered until drain. Grant cleanup separate outside mutex; losing Busy attempt returns only its own provisional allocations.

Controlling design references: [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [commit.contract.md](commit.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-BA6A2FB6728DBDA7EE97-R157-01.** Writer admission MUST install writer plus counted exact base as one checked state transition and MUST NOT acquire a new base root during write read/scan.

**TEST-BA6A2FB6728DBDA7EE97-R157-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R157-01).** NotRun: inject pin counter exhaustion after candidate WriterId precheck; no installed writer or pin. Admit new W with exact root R; subsequent write reads through its base pin and overlay, instrument zero independent root selections, and verify one base release after terminal drain.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Slot lifecycle during uncertain barrier.

Controlling design references: [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-BA6A2FB6728DBDA7EE97-R159-01.** Manager MUST keep one D1C logical writer and unresolved decision fence across deadline, Close and handoff until owner recovery establishes outcome and coherent root; losing admission MUST leave no pin or second charge.

**TEST-BA6A2FB6728DBDA7EE97-R159-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R159-01).** NotRun: At P03 trigger Close and BeginWrite concurrently; exact evidence retained and no losing pin, writer or append; new admission only after verified recovery.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Reservation authority and admission recheck before effects. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-BA6A2FB6728DBDA7EE97-R160-01.** Under mode3, Transaction manager MUST establish single current logical writer and exact admitted d1c.create original scope under qualified provider before allocation. Preflight frozen descriptor, counters and capacity for existing eventual retained evidence before any reservation submission; keep fence after uncertain progress; no optional multiwriter lane.

**TEST-BA6A2FB6728DBDA7EE97-R160-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R160-01).** NotRun: Race two scopes contending for candidate ID2; one gets established writer, loser no reserve. Force eventual metadata-capacity failure before possible reserve; no burn or issued ID. Lose reserve callback and deny fresh writer pending recovery.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. Manager MUST refuse before any possible append if required allocation ledger resources cannot be reserved; after possible submission, resource pressure cannot establish non-admission or justify pruning. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-BA6A2FB6728DBDA7EE97-R161-01.** Manager MUST refuse before any possible append if required allocation ledger resources cannot be reserved; after possible submission, resource pressure cannot establish non-admission or justify pruning.

**TEST-BA6A2FB6728DBDA7EE97-R161-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R161-01).** Inject same budget refusal before submission and after possible append; first yields no new burn with positive no-submission proof, second remains unknown and fenced.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

For proposed protected strong-ID admission, pin authenticated expected authority root, exact writer fence, key epoch, policy scope, original operation and allocation H; reserve resources for append, root CAS and retained ledger before any possible submission. Allocation-only CAS success is required before issue; stale root or uncertain effect fences admission even if F/E is unchanged. No second writer nor retry from mere local bytes.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-BA6A2FB6728DBDA7EE97-R163-01.** Protected create manager MUST admit candidate ID issuance only after exact allocation-only authority decision is independently resolved current and durable; prior root or local frame proof alone cannot authorize it.

**TEST-BA6A2FB6728DBDA7EE97-R163-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R163-01).** NotRun: two entrants observe H=2,F=0 under G7; first stages and publishes H3/G8; second retains stale G7 with same F and must refuse before issuance.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [state.contract.md](state.contract.md) · [transaction.contract.md](transaction.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md).

**REQ-BA6A2FB6728DBDA7EE97-R167-01.** Transaction manager MUST register the exact attempt and checked local hold/slot IDs through the Core-owned public lifecycle fence with capacity prepared outside it; physical borrow registry serves only backing and drain. Local End/Close/invalidating grant takes effect first at the Core gate, then provider cleanup/notification occurs outside it. Adopt no independent governor, nested lock, adapter callback, allocator, owner-refund call or arbitrary destructor in final gate. Detach residual tickets under gate and reconcile exactly once via original Resource owner after unlock.

**TEST-BA6A2FB6728DBDA7EE97-R167-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R167-01).** NotRun: Synchronize final transfer, local End and delayed physical cleanup notification. End first blocks transfer but permits exact cleanup; transfer first preserves value+ticket custody while later cleanup releases residual only. Delayed duplicate cleanup for A cannot refund B or the retained result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate candidate for the restricted local volatile two-role join on an already admitted G1-V Read. No modification to existing single-source Q0 semantics, broader SQL-J1 LIMIT/ORDER BY/D1C alternatives, physical providers, layouts, graph or build/runtime selection. One Core final release authority, no public cursor.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](transaction.contract.md) · [state.contract.md](state.contract.md).

**REQ-BA6A2FB6728DBDA7EE97-R170-01.** Manager MUST prepare the one attempt registration and all current child/escrow admission capacity outside Core fence; resource costs are charged to existing owner for actual left rows, repeated right inventory/copies, comparisons and retained output. Right scan drain releases only that owned child, never live left child, attempt reservation or transferred result. On denial detach exact cleanup obligations and settle outside the gate once, excluding borrowed caller Read.

**TEST-BA6A2FB6728DBDA7EE97-R170-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R170-01).** NotRun: After accepted first outer replay, exhaust grant during second while some earlier matches buffered: no partial output; right and left child tickets drain once, parked output is disposed once, and parent remains active unless independently fenced.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Reserve one point attempt registry entry and one output escrow right before dispatch from the exact existing parent. IDs use the existing checked instance-local allocation discipline, no new persistent identifier. Store attempt kind and original child identity, immutable cut and parent lease with a single bound terminal state transition. A PointResolved token and Drained from different parent, child, cut or incarnation never satisfy closure; equal raw names, ordinal or bytes do not substitute for live owner identity. The registry prevents repeated open and preserves obligations when parent is ending. It cannot publish user data or infer authority from a proof; Core owns the final release. After transfer or failed cleanup, retire only owned registry resources when appropriate, outside the final gate. Existing commit, native read and joined/scan attempt registries remain independent.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [transaction.contract.md](transaction.contract.md) · [state.contract.md](state.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-BA6A2FB6728DBDA7EE97-R194-01.** The manager MUST isolate point attempt identity and charge custody and refuse mixed witnesses even when fixture values or raw ordinal agree.

**TEST-BA6A2FB6728DBDA7EE97-R194-01 (NotRun; verifies REQ-BA6A2FB6728DBDA7EE97-R194-01).** K1-M1: prepare two point attempts with same display key and ordinal in distinct instances; combine A result with B drain, or use B permit for A. Refuse both; neither original child or output slot is consumed on mismatched transfer. Dispose each legitimate obligation once.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-BA6A2FB6728DBDA7EE97-R224-01.** Inert H+1 allocation candidate uses existing catalog owner checked big-endian nonzero identity planning; no issuance or actual admission, no implicit capacity enlargement. Candidate retry preflights retained original identity and scope fence before generating next distinct ID bytes.

**TEST-BA6A2FB6728DBDA7EE97-R224-01 (verifies REQ-BA6A2FB6728DBDA7EE97-R224-01).** Exact WAL reserve increments candidate H only; reserve-only duplicate plan refuses, new original proposes next inert bytes; checked arithmetic/catalog owner fixture covers exhaustion. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.
