---
document_id: "SDB-DOC-A1171CE64480A5763EFE"
title: "Rust contract: crates/samueldb-storage-memory/src/store.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 214
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-memory/src/store.rs"
contract_level: 4
design_path: "crates/samueldb-storage-memory/src/store.contract.md"
implementation_path: "crates/samueldb-storage-memory/src/store.rs"
parent_contract: "docs/implementation/crates/storage-memory.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A1171CE64480A5763EFE-813FFB0E44","REQ-A1171CE64480A5763EFE-597B06EE15","REQ-A1171CE64480A5763EFE-R150-01","REQ-A1171CE64480A5763EFE-R150-02","REQ-A1171CE64480A5763EFE-R155-01","REQ-A1171CE64480A5763EFE-R156-01","REQ-A1171CE64480A5763EFE-R156-02","REQ-A1171CE64480A5763EFE-R157-01","REQ-A1171CE64480A5763EFE-R214-01"]
test_ids: ["TEST-A1171CE64480A5763EFE-77582D9E24","TEST-A1171CE64480A5763EFE-E40261D091","TEST-A1171CE64480A5763EFE-R150-01","TEST-A1171CE64480A5763EFE-R150-02","TEST-A1171CE64480A5763EFE-R155-01","TEST-A1171CE64480A5763EFE-R156-01","TEST-A1171CE64480A5763EFE-R156-02","TEST-A1171CE64480A5763EFE-R157-01","TEST-A1171CE64480A5763EFE-R214-01"]
referenced_requirement_ids: ["F03"]
prior_document_sha256: "2ed3164151fc6e8d982acf1b348a55d65d098a59e9e815599e1f4f9f054e9bc4"
source_revision: "Rev145"
coverage_status: "R157 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "85e6bdc469e55bd848d186fe900b0212b6b842d7898224c7bf921add99c66b79"
paired_requirement_tests: [{"requirement":"REQ-A1171CE64480A5763EFE-R150-01","test":"TEST-A1171CE64480A5763EFE-R150-01","status":"NotRun"},{"requirement":"REQ-A1171CE64480A5763EFE-R150-02","test":"TEST-A1171CE64480A5763EFE-R150-02","status":"NotRun"},{"requirement":"REQ-A1171CE64480A5763EFE-R155-01","test":"TEST-A1171CE64480A5763EFE-R155-01","status":"NotRun"},{"requirement":"REQ-A1171CE64480A5763EFE-R156-01","test":"TEST-A1171CE64480A5763EFE-R156-01","status":"NotRun"},{"requirement":"REQ-A1171CE64480A5763EFE-R156-02","test":"TEST-A1171CE64480A5763EFE-R156-02","status":"NotRun"},{"requirement":"REQ-A1171CE64480A5763EFE-R157-01","test":"TEST-A1171CE64480A5763EFE-R157-01","status":"NotRun"},{"requirement":"REQ-A1171CE64480A5763EFE-R214-01","test":"TEST-A1171CE64480A5763EFE-R214-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-memory/src/store.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-memory/src/store.rs` · **Owner:** [storage-memory authority](../../../docs/implementation/crates/storage-memory.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Immutable generation and staged ordered key/value edits produce a new visible volatile generation.

This file operates inside the storage-memory boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Swap root only through authorized publish and retain immutable snapshots by handle.

## Failure and safety
UnsupportedCapability rejects durable ACK and BudgetExceeded preserves prior root.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Pin generation 3, publish 4, and show unchanged reads at 3 with no durable receipt.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V root ownership and closure (R060)

The first memory provider uses independent full immutable roots with allocation charged per root, not cross-root dedup or alias-based charge discounts. Store holds a reference to current root, each live snapshot holds one independent reference with separately reserved pin metadata. Dropping the current pointer does not release older referenced roots. Track actual final object reclamation under root owner before refunding retained charge. BeginRead reserves pin and captures one exact root/cut/catalog tuple within admission/publication agreement; either failure leaves no lease or charge. Open is a new empty in-process instance; no persistent state, recovery, prior identifiers or historical receipt authority.

## Memory backing lease and physical identity (R078)

A new volatile store incarnation owns fresh root and memory scope; address reuse cannot imply identity or adopt old buffers. Replace root only as one verified coherent publication; keep counted old root bytes for readers until last child release.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Volatile store candidate receives bounded staged edits against one observed root. Validate all effect inputs, build private immutable replacement and transfer once to the qualified owner for its existing publication step. Reject stale expected root without merging on raw pointer equality or retaining unowned scratch. Failed allocation after editing two records exposes neither a partial new root nor a durable outcome.

## Paired interface R090 · B08

[Integration rule B08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b08) · [Counterpart](../../../crates/samueldb-storage-memory/src/snapshot.contract.md).

B08 producer to storage-memory/src/snapshot: publish a G1-V replacement root only through existing volatile transaction authority, providing accounted current immutable root ownership. Do not transfer writable buffers or durability evidence to snapshot consumers. Rejected staging retires only private allocations once drained. Fixture a failed budgeted publish leaves old root identity and previously counted readers unchanged.

## Implementation acceptance R096-STORAGE-23

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate VOLATILE-ALL-OR-NONE: mutate two keys with bounded private staged generation; exhaust budget on second allocation after first edit is constructed. Root remains unchanged and no partial volatile completion, while successful retry under separately permitted exact admission installs complete generation once. Cancellation racing owner transfer is not permission to revert another observed root. Drain known-private staging and retain current reader ownership intact.

## End-to-end schedule R099-S03-2

[Implementation schedule S03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s03) · [Step 1](../../../crates/samueldb-storage-memory/src/engine.contract.md#end-to-end-schedule-r099-s03-1) · [Step 3](../../../crates/samueldb-storage-memory/src/snapshot.contract.md#end-to-end-schedule-r099-s03-3). Documentary acceptance only; not executed.

S03 volatile candidate, phase 2: under instance A, use prior immutable root R and stage deterministic edits k1/k2. Exhaust grant after constructing k1 and before complete replacement; no candidate root publication and original R unchanged. Control enough resources and matching expected R permits qualified volatile swap. If handoff outcome is unclear, preserve original op evidence while owned borrowers drain, but do not claim crash-durable recovery for G1-V.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

During prepare freeze source root identity and catalog/frontier pair, stage the entire successor under checked grants, then publish prepared coherent evidence at exact writer/current-root fence. A stale nonce, exhausted counter before wrap or injected successor build failure keeps old authority unchanged and never degrades to a partial write. Compare old/current borrowed views and effect count independently of exact content copied; volatile root proof cannot authorize re-open after process loss.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: require the engine's admitted volatile instance and resource grant before constructing immutable candidate generations; transfer privately staged state through existing storage port rather than depending on transaction implementation. A committed volatile root reference is consumed by the counted snapshot owner. Missing exact stage/fence proof blocks swap instead of merging into a later generation; root swap supplies no durable receipt.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete private replacement with scoped volatile authorization may transfer to current root owner; allocation/stale compare failure leaves prior root intact, while unknown handoff needs original scope resolution before a new attempt. Release only conclusively private drained work, preserve old reader pins and no persistence claim. Cancellation after owner swap is not rollback or certainty that vanished values never appeared.

## Master clause reconciliation R119 M13-002

[Pinned master clause M13-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L675-L675) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m13-002). Reviewed-partial; design only, runtime NotRun.

For explicit volatile creation, distinguish allocation of private store state from named instance registration and authority over publication. A candidate created but losing its startup comparison must release only its new leases, not reset an existing same-name instance. Only registered exact incarnation may publish its fresh empty root under the named volatile contract; restart/creation cannot revive previously abandoned operation identities or imply durable recovery.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: explicit G1-V volatile root swap requires qualified current instance and complete accounted private edits, followed by existing volatile owner publication. Allocation failure or stale expected root leaves previous committed volatile view unchanged; an uncertain owner handoff requires original resolution, not abort-by-timeout. Requalify exact volatile attempt without opening persistence or converting root swap to durable ACK.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: this G1-V implementation depends only on approved StoragePort, core, resource and error contracts for immutable volatile state. Direct WAL, platform filesystem or transaction internals would bypass explicit composition and remain forbidden. Callers own logical commit; absent volatile scope, root fence or memory grant stops the operation rather than inventing a durable barrier from root swap or persistent fallback.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet VOLATILE-CANDIDATE-BUDGET-FAULT, NotRun: two edits under explicit G1-V and initial exact root; force budget exhaustion after constructing first private edit while control can complete. Independent row oracle expects unchanged root in failure and complete final replacement in control. Reviewer sees no partial exposure, bounded cleanup accounting and no logical conversion to durable receipt; uncertainty belongs original owner if swap may have occurred.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-014

**Volatile exact pair.**

- **Input and exact expected result:** Explicit G1-V typed workload stores adjacent large integers 2^128 and 2^128+1 in two keys under qualified volatile budget. Independent snapshot oracle expects both values to remain distinct; failed second staging admission cannot publish prefix of atomic candidate. Positive volatile publish cannot yield durable receipt.
- **Scope, failure and reviewer evidence:** Capture paired root scope across failure/control, accounting and no persistent work. Reopen after volatile restart cannot prove earlier receipt or persistence; incompatible durable request refuses instead of running memory fallback.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L37: literal candidate | Review context |
| Determinism | L55: literal candidate | Review context |
| Resource safety | L15: Failure and safety | Review section |
| Security | L15: Failure and safety | Review section |
| Errors | L15: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: G1-V first-build evidence R102 | Review section |
| Testing | L20: Observable acceptance | Review section |
| Acceptance criteria | L20: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A1171CE64480A5763EFE-813FFB0E44 | 12 | requirement_group |
| REQ-A1171CE64480A5763EFE-597B06EE15 | 15 | requirement_group |
| TEST-A1171CE64480A5763EFE-77582D9E24 | 20 | evidence_group |
| TEST-A1171CE64480A5763EFE-E40261D091 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Immutable exact root stamp (incarnation, root identity, frontier, catalog epoch and typed descriptor/row map), admitted writer-scoped staged ordered edits and checked reservations → private full replacement ready for existing volatile owner switch. Store owns current-root reference and root allocation leases. It consumes already qualified exact comparator/shape inputs via approved port, not direct Numeric, Types or transaction imports.

Controlling and related design paths: [storage-memory.md](../../../docs/implementation/crates/storage-memory.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [engine.contract.md](engine.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

### Normative behaviour and paired verification

**REQ-A1171CE64480A5763EFE-R150-01.** MUST validate scope/base-root/writer context before building the replacement; treat complete G1-V root as independent fully charged immutable allocation, not implicit cross-root alias/dedup. Preserve canonical typed key order and exact values through edits; overflow or short grant at any private allocation must free only unpublished work, leave prior valid stages consistent with caller-owned operation scope, and never expose a partially built successor or advance root/frontier/catalog epoch.

**TEST-A1171CE64480A5763EFE-R150-01 (NotRun; verifies REQ-A1171CE64480A5763EFE-R150-01).** Use prior root with keys -1,2,256 and exact typed comparator; stage replacement for -1 and 256 with distinct wide integers 2^128,2^128+1. Force resource exhaustion at second private value allocation after first succeeds. Existing read verifies unchanged original typed values/order and root stamp; no prefix visible. Fresh qualified complete candidate installs both values at once, preserving numeric distinction and ascending typed order; verify no byte-order shortcut or durable receipt. Count private scratch/stage cleanup independently.

**REQ-A1171CE64480A5763EFE-R150-02.** MUST keep store current-root ownership, immutable old-root leases and metadata pins separately accounted. Before handoff, reserve complete independent root and one checked successor stamp as required by owner; compare current root identity under final fence, reject stale or exhausted counters before any pointer/authority change; do not retry/merge a stale candidate into a successor. Transfer candidate allocation to installed owner only on observed switch; unavailable handoff outcome cannot refund a possibly live root or infer definitive abort.

**TEST-A1171CE64480A5763EFE-R150-02 (NotRun; verifies REQ-A1171CE64480A5763EFE-R150-02).** Current R charged 6 in pool 10, old reader holds R independently. Proposed independent successor needs 6: reject before switch; R charge still 6 and reader unchanged. With separately approved 12-unit capacity plus required pin metadata, full successor R2 charged 6 transfers once while original remains charged 6. Drop current reference to old R only: still 12 backing units. After last old borrower drains, exactly 6 units released; duplicate stale cleanup no effect on R2. Try candidate using stale expected R and boundary counter exhausted state: reject without swap or root charge theft.

### Applicability and open decisions

No durable state, physical address identity, checksum-as-receipt, WAL, restart replay or persistent fallback belongs to this file. Key equality/comparison derives from qualified existing semantics, not raw CV1 wire bytes, map iteration order or reimplementing type authority. Catalog/data epoch and logical outcome are supplied by owner port, not assigned by store.

**Open before D4:** Review exact immutable container and safe fallible allocation choice, comparator handoff and resource transfer identity, preallocation and owner fence. Actual atomic swap evidence and resource exhaustion scheduling remain unexecuted.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

G1-V full-root preparation must account for the old live root, every retained prior root, the complete successor, all edit/map/descriptor metadata, reference ownership metadata and staging scratch at their simultaneous peak. A granted byte count is not allocator success. Before qualifying recoverable refusal, identify the actual Safe Rust container/copy/reference construction and identify every allocation site; use fallible or already-reserved capacity on the qualified path. If this cannot be shown for a required construction path, do not label it recoverably resource-safe. Run no allocation, resize or formatting inside the final root swap; an actual process/host failure remains outside volatile recoverable guarantees. Retire only completed ownership after the final dependent pin releases.

Controlling design references: [engine.contract.md](engine.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-A1171CE64480A5763EFE-R155-01.** The memory store MUST distinguish admitted bytes from proven allocation and MUST reserve complete successor/metadata/peak scratch before entering publication.

**TEST-A1171CE64480A5763EFE-R155-01 (NotRun; verifies REQ-A1171CE64480A5763EFE-R155-01).** NotRun: keep old root pinned and current root live; grant candidate bytes but inject failure at a successor metadata allocation after row-copy allocation. Verify zero frontier advance, live root and old pin unchanged, stage reservation settled after drain, no fallible allocation path called inside publication.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Fallible root preparation and capacity ownership

Store the owner-composed complete logical root as an ordered immutable payload of opaque byte members (private ordinal and Vec<u8>) in flat Vec storage. Logical descriptor and row/KV maps are composed and canonically encoded by the authorized model/catalog/transaction owners outside provider locks; storage preserves exact member order, extents, bytes and root identity. Storage does not decode typed values, compare keys, or sort bytes as logical keys. No direct types/model dependency or raw lexicographic substitution. Typed comparator/order and exact decode remain with owner via approved profile codec. The reference path permits linear checked member traversal; no hashing, map-node/Arc clones, unsafe or infallible allocating Clone/collect. Prepare a complete independent successor, with no cross-root payload sharing or hidden dedup. Every allocating vector in root payload, nested variable-length value, temporary buffer and registry requires a checked resource bound and native conversion, then Vec::try_reserve_exact before extending or copying. Never use vec literals, Clone, insertion or convenience calls that allocate unchecked; after reserve, writes/moves within capacity only. If the allocator returns capacity greater than the held approved bound, refuse and dispose of private allocation, record actual capacity and do not release charge before disposal; do not claim knowledge of allocator physical overhead. A live registry must not be directly grown on a failed capacity admission: reserve a candidate replacement Vec outside the final publication gate, verify actual capacity, then under the mutex recheck current registry generation and transfer occupied entries only into the reserved capacity (no new allocation); if it no longer fits, reject or reprepare, do not make an unreserved growth. Maintain stable physical indices within a registry replacement. Preserve old charges until detached allocation actually disposed; separately reserved replacement charges cover overlap.

Copy immutable source root via bounded granted chunks from its counted pin under the gate; no reference escapes. Deep byte copy outside the gate where possible, owner-side typed comparison and validation outside the provider gate; obtain opaque owned payload with all allocations preflighted. The owner may use a bounded fallible merge into separately reserved Vec storage under its qualified comparator; the provider only verifies exact ordered member identities and extents, never reconstructs a logical ordering or uses a fallback comparator. Root building failure detaches only private candidate, leaves committed source and existing reader pins, prior stage according to caller stage/commit disposition. Root charge is an exact owner ticket, associated with private prepared slot before publication; same ticket transfers to installed slot exactly once. Release retired payload by moving it out into cleanup-owned value under mutex once counted dependents vanish; destroy payload outside lock then acknowledge resource return. No drop callback or allocator release required inside final publication section.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [engine.contract.md](engine.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-A1171CE64480A5763EFE-R156-01.** Every variable-length allocation MUST reserve checked capacity under the owner grant before allocation and bound actual returned capacity; complete root construction failure MUST preserve current root and existing pins.

**TEST-A1171CE64480A5763EFE-R156-01 (NotRun; verifies REQ-A1171CE64480A5763EFE-R156-01).** NotRun — Build second root containing long Text and wide exact Decimal; inject capacity refusal for nested second value or returned excess capacity. Old root and reader remain, no new stamp; private cleanup releases charge only after disposal.

**REQ-A1171CE64480A5763EFE-R156-02.** Arena growth MUST stage replacement storage using measured reserved capacity and preserve exact index/ID associations without hidden allocation in the swap.

**TEST-A1171CE64480A5763EFE-R156-02 (NotRun; verifies REQ-A1171CE64480A5763EFE-R156-02).** NotRun — Fill registry capacity with live root/pins; force candidate replacement allocation failure, assert existing indices and counts unchanged. Repeat with allowed capacity and compare old token lookup before and after relocation.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

**Capacity basis and failure disposition.** The preflight covers every requested logical/native capacity (checked u64 count/bytes and checked usize including element layout), registry replacement overlap, old and new root bytes and admitted pin/response/scratch. Vec::try_reserve_exact is a fallible allocation request, not a guarantee of allocator private overhead or an exact physical upper bound. On actual reported capacity greater than admitted bound, stop preparation immediately before copy/install/serving or any follow-on allocation; keep the original outstanding provisional ticket, record observed actual capacity and excess as scoped rejected-attempt evidence, drain and destroy the private allocation before acknowledging the original held ticket return. Do not saturate accounting, silently extend quota, borrow another reservation, count excess as accepted resident allocation, or describe the rejected extent as within grant. If a policy requires a hard cap on every transient physical native allocation rather than budgeted logical/native requests plus measured accepted capacities, this generic safe Vec path cannot demonstrate it without independently qualified allocator bound; refuse that strict policy/target before allocation. No promise covering host allocator overhead, physical OOM or host death. Registry replacement needs complete overlapping reserved candidate capacity and generation check; failed candidate leaves old registry and its charges untouched.

Controlling design references: [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [engine.contract.md](engine.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-A1171CE64480A5763EFE-R157-01.** G1-V memory preparation MUST distinguish checked requested capacity, actual reported capacity and accepted retained charge; exceeding held bound blocks admission and is not claimed as a proven strict physical cap.

**TEST-A1171CE64480A5763EFE-R157-01 (NotRun; verifies REQ-A1171CE64480A5763EFE-R157-01).** NotRun: synthetic reserve returns capacity above the requested and held limit; verify no copy/install, no quota extension or success, provisional ticket retained until actual private disposal, scoped excess observation preserved. Separately require strict physical-cap policy without qualified bound; refusal occurs before allocator hook.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 214 — original writer LV5 cancellation and synthetic observation

### Original writer publication state
Retain `WriterRecord { id, child, pin_slot, pin_id, root, publication }` in the existing exclusive writer registry and owner mutex, with exact counted base pin. Publication state is monotonic Open to Cancelled or Published for the lifetime of that nonreused writer. The Cancelled state forbids new writer staging or publication; Published confirms the existing known physical switch and prohibits a second switch. Release detaches the original writer and any still-private stage only once, outside-gate resource settlement after detachment. Never reset a flag for the same ordinal, release another writer's reservation, or convert the final state to a durable receipt. No independent writer mutex, cancellation registry, per-operation dynamic allocation or new resource authority.

**REQ-A1171CE64480A5763EFE-R214-01.** The existing writer record MUST keep a single monotonic publication state under the exact root designation mutex, with exact original owner and base pin identity, and preserve canceled/installed state until original writer drain.

**TEST-A1171CE64480A5763EFE-R214-01.** Observe actual cancel-before/publication-after LV5 and original cleanup; current root stays unchanged on pre-switch refusal, installed state stays known after swap, and a stale cancellation cannot affect a fresh writer. See verified-file register for executed subset.
