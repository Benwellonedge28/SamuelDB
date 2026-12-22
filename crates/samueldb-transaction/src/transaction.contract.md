---
document_id: "SDB-DOC-A7849A04DE14814CBD84"
title: "Rust contract: crates/samueldb-transaction/src/transaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 194
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/transaction.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/transaction.contract.md"
implementation_path: "crates/samueldb-transaction/src/transaction.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A7849A04DE14814CBD84-813FFB0E44","REQ-A7849A04DE14814CBD84-6D2BA34116","REQ-A7849A04DE14814CBD84-R150-01","REQ-A7849A04DE14814CBD84-R150-02","REQ-A7849A04DE14814CBD84-R155-01","REQ-A7849A04DE14814CBD84-R156-01","REQ-A7849A04DE14814CBD84-R157-01","REQ-A7849A04DE14814CBD84-R159-01","REQ-A7849A04DE14814CBD84-R160-01","REQ-A7849A04DE14814CBD84-R160-02","REQ-A7849A04DE14814CBD84-R161-01","REQ-A7849A04DE14814CBD84-R164-01","REQ-A7849A04DE14814CBD84-R166-01","REQ-A7849A04DE14814CBD84-R167-01","REQ-A7849A04DE14814CBD84-R168-01","REQ-A7849A04DE14814CBD84-R169-01","REQ-A7849A04DE14814CBD84-R170-01","REQ-A7849A04DE14814CBD84-R171-01","REQ-A7849A04DE14814CBD84-R171-02","REQ-A7849A04DE14814CBD84-R187-01","REQ-A7849A04DE14814CBD84-R194-01"]
test_ids: ["TEST-A7849A04DE14814CBD84-A2E94225D0","TEST-A7849A04DE14814CBD84-AEE86CD38A","TEST-A7849A04DE14814CBD84-D02B76DF0E","TEST-A7849A04DE14814CBD84-R150-01","TEST-A7849A04DE14814CBD84-R150-02","TEST-A7849A04DE14814CBD84-R155-01","TEST-A7849A04DE14814CBD84-R156-01","TEST-A7849A04DE14814CBD84-R157-01","TEST-A7849A04DE14814CBD84-R159-01","TEST-A7849A04DE14814CBD84-R160-01","TEST-A7849A04DE14814CBD84-R160-02","TEST-A7849A04DE14814CBD84-R161-01","TEST-A7849A04DE14814CBD84-R164-01","TEST-A7849A04DE14814CBD84-R166-01","TEST-A7849A04DE14814CBD84-R167-01","TEST-A7849A04DE14814CBD84-R168-01","TEST-A7849A04DE14814CBD84-R169-01","TEST-A7849A04DE14814CBD84-R170-01","TEST-A7849A04DE14814CBD84-R171-01","TEST-A7849A04DE14814CBD84-R171-02","TEST-A7849A04DE14814CBD84-R187-01","TEST-A7849A04DE14814CBD84-R194-01"]
referenced_requirement_ids: ["F04","F11","F13","F67","P099"]
prior_document_sha256: "d83805bc5de30282095a583e528fdec191de884b416eea94beb8502f4fcdc909"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f0a442695309a89c216ac532107358e4d05dcda2e80f546d4311975bc7579fe"
paired_requirement_tests: [{"requirement":"REQ-A7849A04DE14814CBD84-R150-01","test":"TEST-A7849A04DE14814CBD84-R150-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R150-02","test":"TEST-A7849A04DE14814CBD84-R150-02","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R155-01","test":"TEST-A7849A04DE14814CBD84-R155-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R156-01","test":"TEST-A7849A04DE14814CBD84-R156-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R157-01","test":"TEST-A7849A04DE14814CBD84-R157-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R159-01","test":"TEST-A7849A04DE14814CBD84-R159-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R160-01","test":"TEST-A7849A04DE14814CBD84-R160-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R160-02","test":"TEST-A7849A04DE14814CBD84-R160-02","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R161-01","test":"TEST-A7849A04DE14814CBD84-R161-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R164-01","test":"TEST-A7849A04DE14814CBD84-R164-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R166-01","test":"TEST-A7849A04DE14814CBD84-R166-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R167-01","test":"TEST-A7849A04DE14814CBD84-R167-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R168-01","test":"TEST-A7849A04DE14814CBD84-R168-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R169-01","test":"TEST-A7849A04DE14814CBD84-R169-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R170-01","test":"TEST-A7849A04DE14814CBD84-R170-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R171-01","test":"TEST-A7849A04DE14814CBD84-R171-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R171-02","test":"TEST-A7849A04DE14814CBD84-R171-02","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R187-01","test":"TEST-A7849A04DE14814CBD84-R187-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R194-01","test":"TEST-A7849A04DE14814CBD84-R194-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
---

# Rust contract: crates/samueldb-transaction/src/transaction.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/transaction.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md), [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized transaction context and immutable snapshot plus staged actions → verified state transition or intent

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Retain permissions, read predicates and validated effects; only transaction owner publishes decision

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflict, Denied, Stale, Cancelled or UnknownOutcome according to phase

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Staged and durable differ after interruption; idempotent retry resolves recorded decision
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V typed mutations (R060)

Use conceptual calls `CreateRelation/CreateKV(&mut WriteTxn, ExpectedCatalogEpoch, NormalizedDescriptor) → Staged`; `Put(&mut WriteTxn, ObjectRef, TypedKey, FullValue) → Staged`; `Delete(&mut WriteTxn, ObjectRef, TypedKey) → Staged | NotFound`; `Abort(WriteTxn) → AbortedVolatile`. The unique mutable writer owns staging. Bind object descriptor, key and full row to the same captured incarnation/catalog epoch. Type-check, reserve and validate privately before changing overlay and invalidate old overlay cursors only on admitted changes. Existing G1-V reduction governs net no-effect insert→delete and byte-identical Put. Catalog create is its own transaction; no DDL mixed with row edits. Model/schema errors leave older staged changes intact, whereas cancellation/expiry of the transaction discards all unpublished changes. Do not expose durable receipt, retry identity, CAS, savepoint, SQL or SDL through this profile.

## LOCAL-OCC1 original base witnesses (R062)

On first actual touch of scoped object/key capture exact live version or typed absence from S under its declared comparator. Keep witness even if final private operation replaces that effect several times; no silent rebase or refresh from live state. Bind exact canonical key and effect to original request identity and compare complete intervening journal, including committed insert/delete or same-byte rewrites. Any overlapping change under required evidence invalidates the original point witness even if visible current value equals the old one. Fixture K absent at S, other transactions insert K then erase K; a stalled original Put K cannot validate just because K is absent again. Existing one-writer profiles remain untouched.

## Generation-bound cancellation and effect resolution (R075)

Once durable decision authority owns the request, cancellation is cooperative input. Only that authority can attest definite abort or commit under existing barriers. Cancellation arriving after terminal decision is not rollback; unknown outcome still requires same scoped Resolve.

## Transaction ownership, identities and staged resource lifetimes (R081)

Reserve stage resources and validate normalized input and authorization before attaching a statement effect. A resource failure while constructing a multi-row candidate may discard private work but must not expose an unverified prefix or erase effects of earlier successful statements unless the declared profile explicitly aborts the root. Uncertain publication still resolves through the decision owner.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-003), [M14-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-005), [M14-056](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-056), [M14-063](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-063).

Use one scoped staged effect graph for a qualified transaction touching several records or models. Validate required constraints, authorization, reads and writes before the single outcome transition; no model adapter can independently commit. In a fixture, stage a document edit and a graph edge whose required endpoint fails; neither is visible at a new snapshot. Accounting-specific posting invariants remain outside this coordinator, and volatile profiles do not imply the durability component of ACID.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: typed relation/KV mutation, exact schema epoch and pinned base/overlay. Output: replacement private overlay entry and incremented overlay generation on accepted mutation. Retain the first original row witness; subsequent staging replaces only the proposed final effect. Insert then delete of a previously absent key removes its entry; resulting empty commit refuses without new frontier. Invalid late stage changes neither earlier staged values nor overlay generation, whereas accepted mutation invalidates old writer cursors.

## Paired interface R089 · T04

[Integration rule T04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t04) · [Counterpart](../../../crates/samueldb-mvcc/src/conflict.contract.md).

T04 producer for samueldb-mvcc/src/conflict: under explicit LOCAL-OCC1 seal original base, metadata generation, immutable intended effects and every registered result-relevant witness before queueing. A closed cursor's previously observed range remains part of sealed evidence; closing it only returns view resources. In a [20,30) scan LIMIT 1 fixture with later key 24 insert, the read receipt must protect that interval even though initial only emitted key is 27.

## Implementation acceptance R094-ROOT-08

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-08. On eligible typed row/KV write overlay, initially absent k receives Put(9), then a disallowed malformed stage for another key, then Delete(k). Second stage must not change prior value or overlay generation; final successful delete cancels the original absent key, leaving empty effective write. Commit refuses with unchanged frontier and no receipt. Positive control Put alone publishes 9, invalidating prior writer cursor only on successful mutation.

## End-to-end schedule R098-T03-1

[Implementation schedule T03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t03) · [Step 2](../../../crates/samueldb-transaction/src/durability.contract.md#end-to-end-schedule-r098-t03-2) · [Step 3](../../../crates/samueldb-transaction/src/retry.contract.md#end-to-end-schedule-r098-t03-3). Documentary acceptance only; not executed.

T03 · Step 1 of 3, prepare logical D1C request K under exact original scope. Freeze typed final effects and canonical digest/prior version at position c2, with no public mutation identity re-derived from later state. Approve only existing synthetic epoch-1 route. Interrupt after handing immutable intent to decision path while awaiting result; caller disconnect or later organization of visible rows cannot mutate sealed intent.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T03 record the original synthetic D1C scope, canonical intent digest and same-request identity at the first private stage. Preserve an independent observation of published-row count and decision state through reply loss. A changed intent under the original label cannot begin a second effect or learn the original receipt; successful private staging itself is never public commit proof.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Start only from admitted instance context, exact writer ownership and a bounded parent grant. Bind canonical intent and attempt identity before creating private edits, then hand the transaction owner a staged request for scoped validation. G1-V keeps volatile scope; mode 2 accepts only qualified synthetic D1C, and either path must refuse unsupported effects before opening any durable work.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

For the original staged operation, early malformed or unauthorized intent refuses before any effect and releases private admission. Once the admitted owner may have reached a durable decision, keep the original scoped intent and its protections until exact lookup verifies the result. Do not reuse the plain label with changed bytes or retry as a fresh transaction; G1-V never claims durable resolution.

## Master clause reconciliation R118 M14-005

[Pinned master clause M14-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L703-L703) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-005). Reviewed-partial; design only, runtime NotRun.

Accumulate participating model effects under one exact transaction scope and original intent before effect admission. Validate every participating capability and declared field effect against the selected profile before staging is eligible for atomic publication. A transaction cannot use one model adapter's success as commit evidence for another; reject the whole attempt if any required atomic capability is absent.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

For G1-V block acceptance unless an exact scoped, single-writer private attempt checks admitted typed stages before publication and refuses unsupported work without durable or network activity. Synthetic D1C must be separately gated; keep all uncertain durable outcomes local and preserve original identity when qualified to attempt the synthetic mode.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Construct the qualified private attempt using allowed core/resource/schema and storage-API interfaces; catalog/model evidence can inform typed scope, not commit. Avoid direct host/provider, client or language ownership, and keep unsupported models outside this attempt's capability set. Without a current scoped lease and typed intent refuse before staging effects.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet ROOT-TYPED-MUTATION-ATOMICITY, NotRun: in explicit G1-V admitted typed root, stage two valid exact scoped writes, then inject cancellation before root-owner publication; independent same-cut row oracle expects neither visible and no durable outcome. Positive matching root publishes volatile result only. Reviewer captures ownership handoff and original operation trace; optional LOCAL-OCC1 original witness behavior and synthetic D1C/barrier semantics require separate profile-specific evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R085 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L85: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L97: Release qualification relevance R123 | Review section |
| Observability | L73: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A7849A04DE14814CBD84-813FFB0E44 | 12 | requirement_group |
| REQ-A7849A04DE14814CBD84-6D2BA34116 | 17 | requirement_group |
| TEST-A7849A04DE14814CBD84-A2E94225D0 | 22 | evidence_group |
| TEST-A7849A04DE14814CBD84-AEE86CD38A | 73 | evidence_group |
| TEST-A7849A04DE14814CBD84-D02B76DF0E | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns admitted transaction-local collection over one captured immutable root and exact typed schema scope. Input checked action and original witness; output private overlay transition or refusal. Publication only via coordinator and qualified engine boundary.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [state.contract.md](state.contract.md) · [isolation.contract.md](isolation.contract.md) · [commit.contract.md](commit.contract.md).

### Normative behaviour and paired verification

**REQ-A7849A04DE14814CBD84-R150-01.** MUST retain first original live row/version or absence witness and replace only final proposed effect for a key. On accepted stage increment private overlay generation; rejected ordinary stage leaves actual earlier private work and cursors unchanged; explicit transaction cancellation instead terminates unpublished effects. Create is an exclusive staged operation, no create/data mixing.

**TEST-A7849A04DE14814CBD84-R150-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R150-01).** Stage Put of new key k=7 then invalid wrong-type Put for another key. Confirm k stays staged, overlay generation unchanged by failure, same-old cursor remains valid; then valid Put k=8 at same key invalidates prior cursor and retains original absence witness. Delete originally absent base key after Put collapses net effect; empty commit refuses, old root and frontier unchanged.

**REQ-A7849A04DE14814CBD84-R150-02.** MUST keep context, captured catalog scope, resource proof and original operation identity frozen before authorized handoff. Under optional LOCAL-OCC1 seal full result-relevant dependency footprint and original witnesses before queueing, including closed cursors; never replace a first witness with last overlay value or inspect unrelated private writer work.

**TEST-A7849A04DE14814CBD84-R150-02 (NotRun; verifies REQ-A7849A04DE14814CBD84-R150-02).** Separately qualify LOCAL-OCC1: writer A reads [20,30) LIMIT 1 yielding 27, closes cursor, stages disjoint write; B commits insertion 24, then A tries validate. Expect no A terminal effect and SerializationRetry or qualified explicit refusal; original predicate evidence retained irrespective of cursor closure. G1-V separately rejects concurrent writer.

### Applicability and open decisions

G1-V/D1C one writer; LOCAL-OCC1 explicitly separate. Transaction-local staging does not own catalog validity, typed semantics, storage layout or durable receipt identity.

**Open before D4:** Concrete port shape, ownership and resource instrumentation pending actual source; independent staged-overlay and concurrent-profile tests NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

G1-V generation exhaustion follows the ordinary failed-stage path if the transaction is still authorized and uncanceled. Before replacing private overlay contents or issuing a new overlay-dependent continuation, derive the next generation with checked non-reuse arithmetic. Reject an otherwise valid mutation if its increment is not representable; no wrap, saturation-as-success, or reuse. Preserve earlier staged effects and current-generation cursor eligibility exactly as for any other ordinary stage refusal. Explicit transaction cancel/expiry remains terminal, not this path. The committed frontier and catalog epoch are separate owner coordinates. Counter representation and error mapping are design choices subject to checked identity/resource and error contracts.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [visibility.contract.md](../../samueldb-mvcc/src/visibility.contract.md) · [version.contract.md](../../samueldb-mvcc/src/version.contract.md).

**REQ-A7849A04DE14814CBD84-R155-01.** Before admitting a successful G1-V overlay mutation, the transaction owner MUST qualify an unused next overlay generation; if exhausted, reject before overlay mutation and keep existing private effects, current cursor scope and accounting unchanged, unless independently canceled/expired.

**TEST-A7849A04DE14814CBD84-R155-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R155-01).** NotRun — fixture stages key 5 at the last representable overlay generation, opens its writer cursor, then attempts valid Put of key 6. Check typed pre-effect refusal, unchanged staged key 5, generation and charges, current cursor still bound to original overlay, and no key 6. Commit original nonempty stage if otherwise eligible; fresh writer may admit. In separate one-before-last control, successful Put advances generation and old cursor refuses.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

**Reusable first-profile adapter.** Existing transaction owner supplies VolatileAdapter<S: VolatileStorePort>, host-owned and borrowed by Core EnginePort binding. No concrete storage-memory dependency is introduced. The adapter's Core associated ReadRequest = model-owned G1vReadRequest<TxnCursor>, ReadResult = model-owned G1vReadResult<TxnCursor>, WriteRequest = model-owned G1vWriteRequest<TxnCursor>, WriteResult = model-owned G1vWriteResult<TxnCursor>; TxnCursor is a transaction-owned opaque, nonforgeable continuation bound to exact live token, range, delivered position and overlay generation; it invokes authorized schema/catalog validation for CreateRelation/CreateKV, model operations for Get/Put/Delete/Scan, and transaction owner private staging/overlay decisions. These design names select canonical model carriers, not new duplicate value families. Associated InstanceToken is an adapter-owned opaque instance reference; ReadToken owns provider counted read pin plus coherent stamp and authorized context; WriteToken owns exclusive provider writer token, base cut, overlay/attempt identity and private staged state. Noncloneable, private construction/extraction. Transaction result associated VolatileCommit = transaction-owner CommittedVolatile containing in-process frontier/stamp only; no durable fields or historical retry identity. All fallible operations use error-owner G1vError; never reinterpret storage error as logical commit.

At begin, Core supplies valid scope permit and grant, adapter obtains exact scoped provider lease and binds semantic context to captured cut. For reads copy only admitted opaque physical member extents to reserved owned buffers, reconstruct owner canonical typed values through approved model/codec boundaries, return model ReadResult. For writes choose model operations and compute private candidate under same base; DDL exclusive, net empty refusal and overlay cursor invalidation remain as named profile. At commit validate transaction authorization, expected current root, admitted writer, complete prepared payload and reservation. Call provider publish using Commit-phase permit, prepared token and writer; provider checks and performs one physical swap inside its existing owner mutex, with no adapter callback or allocations in swap. Transaction owner alone converts exact known InstalledVolatile into preconstructed outcome after successful switch. Explicit End/Abort invoke storage owner cleanup and report Result only after verified cleanup; internal unprovable cleanup fences Unavailable, retains accounting. Core transports result unchanged. Cancellation after switch returns known volatile success; no process-restart resolver. No changes to manager's existing overall transaction responsibility or commit publication algorithm. Host/example creates concrete storage-memory and supplies this reusable adapter; tests use same adapter rather than implementing transactions in fixture/example.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [lib.contract.md](lib.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-A7849A04DE14814CBD84-R156-01.** The transaction adapter MUST select owner-defined typed carriers, use injected storage-api only and remain sole logical decision adapter above provider installed evidence.

**TEST-A7849A04DE14814CBD84-R156-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R156-01).** NotRun: run one reusable generic adapter with concrete memory provider and independently instrumented reference StoragePort test fixture; exact typed model operation outputs match intended reference, and provider test probes return only installed-root evidence, no commit receipt. No transaction→storage-memory dependency.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### R157 adapter correspondence and operation ownership

Implement the revised statically generic EnginePort (database) and VolatileStorePort (engine) with transaction-owned VolatileAbort = AbortedVolatile, VolatileCommit = CommittedVolatile. Initialize moves RequestGrant through provider initialization; checked pending registry lease and public Ready remain Core/registry, not adapter. Read and write tokens retain exact admitted provider instance and pin/writer/base scope; each member access operation explicitly admits one counted provider child borrow, enumerates immutable complete member count/shapes, copies exact covered extents through reserved buffers and drains child once on every disposition. Writer base acquisition uses the provider's existing base pin, not a second root or cursor pin. Reconstruct complete relevant typed descriptor/key/row state under owner validation from the in-memory membership layout in storage-api/batch, invoking only the narrow existing encoding-role pass-through exposed through approved storage-api; model-owned carriers contain the canonical Value and typed key/row types. No direct dependency on encoding/types and no independent encoder. Validate full relevant inventory/descriptor/key coverage and live operation scope before concluding NotFound, successful Page or final disposition; incomplete, denied, malformed or resource-blocked member state is typed refusal, not partial success or hidden inventory disclosure.

Resolve caller ObjectRef by exact name in admitted main or opaque qualified object handle under same pinned catalog; never treat raw ID bytes as authority or bind latest catalog to old snapshot. Create input is declaration-only spec excluding authoritative raw identifiers; adapter invokes single catalog identity allocator for object/field IDs and preserves burn on private failure. Relation/KV model validates types/shape/null/key domain and exact canonical key identity; overlay returns staged marker not invented visible position. Point committed Get and page entries preserve original visible_commit_position; modified records only gain new prospective position at validated successor, public confirmed only after owner switch. Cursor continuation remains scoped token, Page disposition More(C)|Complete, no empty success to hide missing cover.

Adapter abort consumes only its active WriteToken, verifies no known switch and invokes exact prepared/writer cleanup; returns transaction-owned AbortedVolatile only on proven abort/no-publication and required cleanup. Commit freezes exact payload and calls provider one physical switch; if canceled or refused before publish, discard prepared explicitly when not transferred. Consumed provider publish failure ownership remains provider-private exact cleanup/fenced accounting; no duplicate discard. On installed evidence map precomputed CommittedVolatile unchanged even if later cleanup fails. Adapter close_admission and retire_instance delegate existing exact provider gate/cleanup observations, never manufacture Closed from dropped token or abandon unresolved accounting. Close remains non-admitting even when DrainIncomplete. These refinements do not add optional features or change the selected first-cell graph.

Object-scoped user reads admit only the exact authorized data partition and catalog binding metadata view; do not enumerate global hidden objects or expose raw count. Complete root preparation preserves untouched members by independently admitted internal opaque maintenance-copy role and resource grant. It does not decode or project those unrelated protected values; if complete copy authorization or coverage cannot be demonstrated, refuse before provider prepare/publication.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [commit.contract.md](commit.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-A7849A04DE14814CBD84-R157-01.** MUST bind typed requests to complete authorized physical inventory and preserve logical position/outcome evidence across reconstructed reads and rollback.

**TEST-A7849A04DE14814CBD84-R157-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R157-01).** NotRun: create relation at (1,1), insert key=7 at frontier2; old pinned reader retains committed value/position2 after writer stages updated value (Staged with no position). Abort writer produces AbortedVolatile after exact drain. Fresh read remains committed position2; corrupt/incomplete member inventory refuses before any NotFound or complete page.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Late mutation after durable batch freeze.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-A7849A04DE14814CBD84-R159-01.** D1C MUST freeze the named authorized operation, its original scope, coherent base and final supported nonempty effect before WAL handoff; no late stage or cursor closure may alter that effect.

**TEST-A7849A04DE14814CBD84-R159-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R159-01).** NotRun: Freeze one accepted Put; attempt another stage after Deciding; resolve exact first batch only and reject contradictory replay.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Private intended descriptor must bind exactly to reserved target. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

### Durable adapter and recovered-state authority handoff
The transaction-owned reusable D1C-ID1 adapter implements the Core DurableEnginePort through allowed Core, WAL, storage-api and catalog/model/schema/security/resource owners. Recovery is injected via a transaction-owned abstract RecoveredStateSource contract: recovery crate implements it (existing recovery→transaction), returning an owner-witnessed opaque recovered state tied to the exact already held provider instance, current fence, selected mode3, StoreID, coherent cut and complete allocation/outcome evidence. It is consumed by move/adoption; cannot supply arbitrary Ready or reconstruct from display identity. Transaction cannot import the recovery crate or own checkpoint selection. Host/composition supplies the same qualified provider lease and injected adapter; only transaction owner publishes the coherent state/outcome after recoverable handoff. Pure catalog validation of supplied H/ID returns inert candidate descriptor, not owner issuance. Transaction owns physical reservation barrier witness and original scope before allowing qualified identity issue; catalog owns logical candidate/descriptor and checked role validation, not physical truth. Existing G1-V adapter remains unchanged.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [recovery_state.contract.md](../../samueldb-recovery/src/recovery_state.contract.md).

**REQ-A7849A04DE14814CBD84-R160-01.** Mode3 create MUST build full supported descriptor and existing D1C.1 canonical frozen request privately using proposed H+1; field IDs assigned from 1 in creation order with complete schema qualification. Do not expose pending object ID or accept arbitrary supplied IDs. After qualified standalone reserve, create MUST consume exact target/digest once using normal supported create semantics.

**TEST-A7849A04DE14814CBD84-R160-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R160-01).** NotRun: With H=1 prepare nonzero ID2 and field IDs1,2 privately; reject bad schema before submit. After qualified reserve deny added field/change name under same original identity, never rewrite reservation or reallocate.

**REQ-A7849A04DE14814CBD84-R160-02.** The durable transaction adapter MUST consume recovered state from the injected owner on the same actual held provider/fence and refuse an independently reconstructed readiness token without importing recovery directly.

**TEST-A7849A04DE14814CBD84-R160-02 (NotRun; verifies REQ-A7849A04DE14814CBD84-R160-02).** NotRun: inject a matching qualified recovery owner and exact current provider, adopt one coherent F/E/H cut; independently swap to a same-label provider with another fence or remove allocation proof; refuse before serving and retain original cleanup. Compile-negative transaction→recovery direct edge.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. The adapter MUST adopt the recovered handoff at most once with the exact bound provider instance and fence; duplicate delivery cannot create a second owner. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-A7849A04DE14814CBD84-R161-01.** The adapter MUST adopt the recovered handoff at most once with the exact bound provider instance and fence; duplicate delivery cannot create a second owner.

**TEST-A7849A04DE14814CBD84-R161-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R161-01).** Adopt once, lose acknowledgement and deliver identical handoff again; one adapter owns authority. Same StoreID on another provider instance fails adoption.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

The proposed G1-V-Q0 bridge is transaction-owned, consuming the existing bound read admission via host composition; query only depends on the narrow Transaction read interface, not Core or physical storage. Semantic interface (not Rust ABI): admit borrowed read + relation/scope/request budget → private attempt lease with exact immutable source descriptor and profile; open full typed relation scan under attempt → owned scan child; next consumes previous internal continuation and returns privately charged ordered page + More(opaque replacement) or Exhausted, distinct from refusal; close scan child → release checked only for that child; finish consumes attempt with verified exhaustion and charged staged output, then linearizes transfer under existing parent/scope/deadline/cancellation gate. Maintain output-attempt registration through gate even after scan child is closed; it is a separate accounting/lifecycle obligation, never another Read. Failed or ambiguous drain yields no successful result and preserves cleanup ownership. No public cursor/lease re-export and no new direct Transaction dependency.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md).

**REQ-A7849A04DE14814CBD84-R164-01.** Transaction MUST validate and release against the original parent at the final gate with cursor work drained but the attempt lease still registered; do not authorize a closed/fenced parent from the continued existence of a child.

**TEST-A7849A04DE14814CBD84-R164-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R164-01).** NotRun: complete page N and close scan cursor; pause before finish then End parent and resume; no result, parent retention drains once. Control finish wins first, result successfully transferred exactly once.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 166 — Architecture and owner boundary reconciliation

Transaction owns a narrow host-forwarded Q0 read port whose public shape contains no Core token/type: Begin returns opaque Attempt; Open consumes its unique open right and creates one owned Scan child; page borrows Scan with private exact next position and returns More(page) or Last(page, Exhausted witness); empty More is not exhaustion. Only Transaction issues Exhausted when the frozen storage read owner proves complete reference coverage. Explicit Close consumes Scan and returns bound Drained for that attempt or remains cleanup-pending, never synthesizing Drained. Finish consumes Attempt plus authentic Exhausted and Drained for same source/attempt and a Resource-owned charged output envelope, checks current parent/scope and result budget, then moves original charge+value once; no datatype-specific callbacks within transfer. On denial all charged output remains with exactly one cleanup owner; never both return an owned value and schedule its drop. Abort/drop releases only attempt-owned resources once. Witnesses are non-forgeable, noncopyable and generation/scope-bound, never publicly exposed to arbitrary host/query callers.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [lib.contract.md](../../samueldb-query/src/lib.contract.md).

**REQ-A7849A04DE14814CBD84-R166-01.** Transaction MUST keep owner attempt alive through finish after child drain; reject incomplete, cross-attempt, duplicated or foreign witnesses and unqualified result charges, without closing caller Read.

**TEST-A7849A04DE14814CBD84-R166-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R166-01).** NotRun: Try Exhausted from attempt A, Drained from B and a same-size result envelope charged in C; refuse all such substitutions. Valid A witnesses plus A charge commit once, while second consumption is statically unavailable or refused before transfer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [state.contract.md](state.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [iterator.contract.md](../../samueldb-storage-api/src/iterator.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md).

**REQ-A7849A04DE14814CBD84-R167-01.** Transaction MUST mint Exhausted only after consuming all checked view-relative ordinals and each member extent exactly once in one admitted Relation partition, using existing descriptor/typed codec and strict canonical key order validation; no zero-effective grant, NoRows, final-looking page, duplicate or truncated extent proves exhaustion. Close consumes only scan and retains attempt registration. Submit immutable prepared evidence and one Resource-owned charged envelope to the Core final gate; compare parent’s captured root/cut, not current global root. Neither Transaction nor Storage may hold a second public release lock.

**TEST-A7849A04DE14814CBD84-R167-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R167-01).** NotRun: Pin R1 with keys -1,2,256; publish R2 while scan progresses. R1 result still completes once in old order. Truncate last member or inject duplicate canonical key despite matching count: no Exhausted/result. End original parent after proven drain but before finish: no transfer, exact attempt charges cleaned once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

For optional narrow SQL0-Q0 only, expose an owner-issued non-escaping relation scope from the exact borrowed Q0 Read plus an explicitly selected previously authorized stable RelationID. The adapter resolves that single ID through existing pinned Catalog and Security gates, not by exposing catalog lookups to caller SQL. It projects the exact authorized reference names and allowed field IDs/types/use roles internally; names return no hidden fields and no general discovery. Bind expected tenant/incarnation, parent, root/frontier/catalog epoch, schema, comparator and local scope revision; stale revisions refuse. Host data values and AST never constitute this scope. Authorize all reference uses including implicit PK ordering and guarded predicates. Begin uses the same checked scope and same parent when receiving exact typed request; scope resolution starts no scan and consumes no separate Read or writer. The entry vends no raw handles, independent lease renewal, external comparator, receipt or publication authority. Release through Q0 unchanged.

Controlling design references: [catalog.contract.md](../../samueldb-catalog/src/catalog.contract.md) · [97-sql0-dialect-and-entry.md](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-A7849A04DE14814CBD84-R168-01.** Transaction MUST mint owner-private single-relation binding from the original typed read capability and refuse stale/foreign/spliced descriptor evidence before any Q0 scan.

**TEST-A7849A04DE14814CBD84-R168-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R168-01).** NotRun: same spelling items in different incarnations and changed epoch. A read pinned to the first incarnation cannot use scope, field aliases or SQL result rights from the second, and neither failed translation nor retry acquires another Read.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

For the separate SDL0-Q0 adapter, reuse the checked one-relation naming/descriptor capability already described for SQL0-Q0, as an internal adapter owner operation over the original Q0 borrowed Read. The descriptor, authority and current scope are dialect-independent; do not call the SQL surface or activate its selector. Supply only the same exact authorized spelling, immutable descriptor and allowed field usage from the named RelationID on this same cut; SDL bare folding and quotes are frontend input rules not an alternate Catalog lookup. Two eligible callers with matching display names cannot exchange relation scopes. Existing typed proof and final-transfer gate are unchanged. No new Transaction dependency or extra read, and no public neutral argument authority.

Controlling design references: [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [catalog.contract.md](../../samueldb-catalog/src/catalog.contract.md).

**REQ-A7849A04DE14814CBD84-R169-01.** Transaction MUST expose the same owner-private single-relation descriptor scope on the already authorized Q0 Read without activating any SQL or SDL parser package inside Transaction.

**TEST-A7849A04DE14814CBD84-R169-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R169-01).** NotRun: Query with separately compiled SDL scope can bind old admitted relation after new head; a fabricated spelling or foreign descriptor refuses without a second read or SQL module.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate candidate for the restricted local volatile two-role join on an already admitted G1-V Read. No modification to existing single-source Q0 semantics, broader SQL-J1 LIMIT/ORDER BY/D1C alternatives, physical providers, layouts, graph or build/runtime selection. One Core final release authority, no public cursor.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [state.contract.md](state.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [iterator.contract.md](../../samueldb-storage-api/src/iterator.contract.md).

**REQ-A7849A04DE14814CBD84-R170-01.** Transaction MUST admit one JoinAttempt with exact captured parent/cut, distinct L/R role handles and typed bindings even for same ObjectID. Open one left scan; issue the next outer ordinal only after validating an actual next left row, with checked unique no-wrap ordinal and frozen owned charged row. Open exactly one fresh right replay from its scoped start for that exact outer row and same original cut (never latest). Each right EOF and Drained proof binds attempt, role, exact child, outer ordinal and frozen view, both consumed before completing that outer row or accepting next. Full left EOF and drain plus checked completion of one right replay per accepted outer row yield one private join-complete witness; zero left rows require zero right replays but both roles still bound/authorized. No LIMIT/ORDER BY special completion/early stop, no two single-source public attempts.

**TEST-A7849A04DE14814CBD84-R170-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R170-01).** NotRun: Left keys [1,2] and right [3,4]; replay right fully independently for each left. Substitute right EOF from outer1 for outer2 or swap self-join roles: refuse no output. Right empty with exact EOF permits one left-null decision per qualified left row; right error before EOF cannot be interpreted as unmatched.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Restricted proposed typed one-source global reduction using original Q0 and sole Core final gate. No new authority, grouping, HAVING, spill, remote, join, SQL adapter, format or runtime activation claimed here. This branch uses existing generic by-value final-transfer slot through the trusted Q0 adapter and original Core gate. Query builds distinct CompleteAggregate backing and validates synthetic position/type shape outside the gate; Resource owns ChargedBuffer<CompleteAggregate> and the exact original ticket, while Transaction authenticates source scope, exhaustion/drain and charged-envelope association without inspecting aggregate semantics or requiring immutable stored FieldIds on output. Existing source-row CompleteRead is unchanged. No second result path, callback or allocation inside the Core gate. AGG0 does not admit filters or policy transformation operators; immutable local row visibility and deny-before-scan still apply.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [state.contract.md](state.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md).

**REQ-A7849A04DE14814CBD84-R171-01.** Transaction MUST provide the existing original one-source Q0 scan and exact Exhausted plus Drained proofs without interpreting accumulator type, aggregate semantics, qualifying count or empty identity. Physical inventory and row-page sizes, denied/unavailable/canceled paths, and no visible row before EOF are not reducer inputs or proof of empty.

**TEST-A7849A04DE14814CBD84-R171-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R171-01).** NotRun: Source inventory includes header/fields plus one authorized row; no structural metadata becomes COUNT. Compare authorized empty terminal with cancellation before final scan and with failed drain: only first yields owner-qualified end and drain; latter paths produce no result.

**REQ-A7849A04DE14814CBD84-R171-02.** The original checked Transaction handoff MUST accept only the same attempt-bound opaque charged envelope and trustworthy completion evidence, without treating synthetic aggregate output slots as source-field identifiers or granting an alternate publication path.

**TEST-A7849A04DE14814CBD84-R171-02 (NotRun; verifies REQ-A7849A04DE14814CBD84-R171-02).** NotRun: aggregate proven complete on A, prepare compatible-looking envelope on B. Original final gate refuses mismatch and refunds via one owner; control A CompleteAggregate moves once with positional descriptors and no stored field allocations.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

In this cell provide the original Q0 scan and one exact Exhausted and Drained observation from the same attempt. Neither a completed permutation nor empty projection proves scan closure. Do not interpret sorting, comparator policy or output order at the transaction port; do not offer alternate reads, extra cursors or current-root retry. A new writer root does not replace the borrowed original cut.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md) · [cancellation.contract.md](../../samueldb-query/src/cancellation.contract.md).

**REQ-A7849A04DE14814CBD84-R187-01.** Transaction MUST preserve original single-source cut and separate EOF/drain proof through ordered processing.

**TEST-A7849A04DE14814CBD84-R187-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R187-01).** O-13: publish a newer writer root after original scan begins; completed sorted result may only refer to old captured cut, with exact Exhausted and Drained proof.


## Revision 194 — Scoped design closure

Point binding belongs to Transaction through the existing registered Core read adapter: BeginPoint takes the authenticated original read capability, already permitted immutable local namespace identity and typed inert lookup, then validates identity, exact KV kind and pinned descriptor, exact key type/codec and authorized lookup plus result use before one storage point-read. Resolve spelling against that explicitly permitted descriptor only; same-named Relation or another KV namespace does not enter read. Check current local policy fence at admission, use the original immutable root, and reserve private result backing before obtaining owner evidence. Run one point observation under the original borrowed token; no escaping token, raw provider handle or public native Get. Found carries the actual non-null TypedValue with owner-issued visible version evidence from the same cut; NotFound requires actual scoped point absence/tombstone evidence. A denied, failed, incomplete or unqualified observation cannot generate NotFound. Copy/materialize and charge privately; do not manufacture a receipt or expose version evidence from unauthorized key. Close the exact point child and create bound Drained only upon confirmed release. If closure is unknown retain the registered obligation and do not finish. Pass authenticated bound witnesses and prepared result to the Core Finish path, which alone transfers it. Resource/byte encoding remains existing G1-V authorities and no new durable formats.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [state.contract.md](state.contract.md) · [manager.contract.md](manager.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A7849A04DE14814CBD84-R194-01.** Transaction MUST prove the exact selected KV point observation and close its original child without publishing interim native Get results or manufacturing absence.

**TEST-A7849A04DE14814CBD84-R194-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R194-01).** K1-T1: two authorized visible objects have similar names, one Relation and one KV. Request is bound to the KV; mutate selector to Relation or wrong key type, require refusal before any point read. Genuine absent key yields NotFound only with completed point evidence; denied lookup, Null value or lost child-drain cannot return NotFound.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
