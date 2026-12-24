---
document_id: "SDB-DOC-51902A0797B464C769EF"
title: "Rust contract: crates/samueldb-transaction/src/isolation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 14
package_revision: 224
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-transaction/src/isolation.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/isolation.contract.md"
implementation_path: "crates/samueldb-transaction/src/isolation.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-51902A0797B464C769EF-9E73E878F3","REQ-51902A0797B464C769EF-53D0C7ED15","REQ-51902A0797B464C769EF-R150-01","REQ-51902A0797B464C769EF-R150-02","REQ-51902A0797B464C769EF-R159-01","REQ-51902A0797B464C769EF-R161-01","REQ-51902A0797B464C769EF-R209-01","REQ-51902A0797B464C769EF-R214-01","REQ-51902A0797B464C769EF-R215-01","REQ-51902A0797B464C769EF-R216-01","REQ-51902A0797B464C769EF-R217-01","REQ-51902A0797B464C769EF-R218-01","REQ-51902A0797B464C769EF-R219-01","REQ-51902A0797B464C769EF-R220-01","REQ-51902A0797B464C769EF-R220-02","REQ-51902A0797B464C769EF-R221-01","REQ-51902A0797B464C769EF-R221-K1-01","REQ-51902A0797B464C769EF-R224-01"]
test_ids: ["TEST-51902A0797B464C769EF-2B1D6194EB","TEST-51902A0797B464C769EF-E095C56BC5","TEST-51902A0797B464C769EF-92A28466EA","TEST-51902A0797B464C769EF-R150-01","TEST-51902A0797B464C769EF-R150-02","TEST-51902A0797B464C769EF-R159-01","TEST-51902A0797B464C769EF-R161-01","TEST-51902A0797B464C769EF-R209-01","TEST-51902A0797B464C769EF-R214-01","TEST-51902A0797B464C769EF-R215-01","TEST-51902A0797B464C769EF-R216-01","TEST-51902A0797B464C769EF-R217-01","TEST-51902A0797B464C769EF-R218-01","TEST-51902A0797B464C769EF-R219-01","TEST-51902A0797B464C769EF-R220-01","TEST-51902A0797B464C769EF-R220-02","TEST-51902A0797B464C769EF-R221-01","TEST-51902A0797B464C769EF-R221-K1-01","TEST-51902A0797B464C769EF-R224-01"]
referenced_requirement_ids: ["F12","F13","F76","P021","P099"]
prior_document_sha256: "3672551ec68aaeff341f21cb5d11c696c4ea0c7666a73fa5b028764452fb6a40"
source_revision: "Rev145"
coverage_status: "R209 local owner liveness refinement; scoped runtime evidence separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22af8c317f934a5f296d6dd70557f70db0ef2428a50e8d7726ae153c5dcababc"
paired_requirement_tests: [{"requirement":"REQ-51902A0797B464C769EF-R150-01","test":"TEST-51902A0797B464C769EF-R150-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R150-02","test":"TEST-51902A0797B464C769EF-R150-02","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R159-01","test":"TEST-51902A0797B464C769EF-R159-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R161-01","test":"TEST-51902A0797B464C769EF-R161-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R209-01","test":"TEST-51902A0797B464C769EF-R209-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R214-01","test":"TEST-51902A0797B464C769EF-R214-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R215-01","test":"TEST-51902A0797B464C769EF-R215-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R216-01","test":"TEST-51902A0797B464C769EF-R216-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R217-01","test":"TEST-51902A0797B464C769EF-R217-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R218-01","test":"TEST-51902A0797B464C769EF-R218-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R219-01","test":"TEST-51902A0797B464C769EF-R219-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R220-01","test":"TEST-51902A0797B464C769EF-R220-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R220-02","test":"TEST-51902A0797B464C769EF-R220-02","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R221-01","test":"TEST-51902A0797B464C769EF-R221-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R221-K1-01","test":"TEST-51902A0797B464C769EF-R221-K1-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R224-01","test":"TEST-51902A0797B464C769EF-R224-01","status":"NotRun"}]
r214_prior_document_sha256: "de99f294a1e3b4bad32ded8467048849722e954fa9694fde26c19fe6965d45d0"
r215_prior_document_sha256: "b3b3e1b7fb7344f7b6aa56d0a72b5128860e7f93ae570d17df9fcdf35776f670"
r216_prior_document_sha256: "90ea098fb3ee56283c8e236182e0407e91a58f6a1680cc2a3db720cc8ad08491"
r217_prior_document_sha256: "e910e060048e06e4f9918ace94393599c77a56084df8a40a70aa277b56c9adf2"
r218_prior_document_sha256: "b5d3c90245dbbcc5f31ef06f11512c9adb45c5add4cd8d549ebae469c4f297d4"
r219_prior_document_sha256: "3ce0f0363a5490eb0cdaeefcf18353aa65896bbba543b3a530f18905fbf0b780"
r220_prior_document_sha256: "e9e1e021e120797afdb9065153e0d1bbff3e88b17359eeb84ad2fdd55cc12a52"
r221_prior_document_sha256: "baaeb867396cefdb6d682e262fd7f3edb29c44bcf4821e49887b02a754c1c7f1"
r221_review: {"disposition":"local-source-compiled; integration separately assessed","remaining_gate":"Exact selected host integration and release/hosted qualification tracked separately; prior paired statuses preserved."}
r221_integrated_review: {"join_source":"29d4fee2b3d408d1bc0cbabcb7e78b4fb9085f7a16f39531c40ebd1c09ef84ca","k1_source":"87b9a00eed9b50ebf0bcf8d0ac43d0829a9a49f5719e601e3078646863143c43","scope":"Original base contract preserved; both separately scoped implementation candidate clauses, paired tests, and build features retained. Actual host and release evidence recorded separately."}
---

# Rust contract: crates/samueldb-transaction/src/isolation.rs

**Revision 041 P021:** [Controlling candidate refinement](../../../docs/implementation/205-p021-serializable-predicate-conflicts.md); no authority transfer.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/isolation.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F76](../../../docs/implementation/features/F76.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested qualified mode, observations and current frontier produce validation disposition.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check write-write constraints in snapshot mode and predicate conflicts for serializable profile.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
SerializationRetry reports a changed dependency rather than downgrading guarantees.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Run two transactions that would cause write skew and ensure incompatible serializable pair cannot both succeed.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Optional native multi-writer candidate (R061)

The engine can admit several unique write handles that stage independently over pinned cuts only when the explicit concurrent-write lane qualifies. Keep one serialized validation/decision authority for the local domain. Compare current writes and independently tracked reads/predicates (including absence, complete ranges and constraints) under the exact pinned schema/comparator against complete intervening committed change evidence as in P021. Validation and terminal decision ordering cannot be interleaved by another accepted write; a conflict is a predecision retry only when non-admission/abort is actually proven under the profile. Once terminal may exist, resolve original identity. Missing journal, budget or expired pin refuses; no silent weaker isolation or runtime fallback. Baseline D1C still admits one active writer.

## LOCAL-OCC1 validate a predicate before exposing its result (R062)

Bind full result-relevant typed ranges/points, including absence and order/limit dependencies, to coherent read snapshot and descriptor. Record under grant before returning a first row, empty result or cursor completion. Cancellation or closing a cursor never shrinks an observed footprint; first profile conservatively retains all admitted dependencies through terminal validation. Under ordered decision validate both original write versions and old/new key/value impacts against immutable complete journal and current comparator. A LIMIT page is not proof of narrowed predicate. Example [20,30) first emits 27, closes cursor, stages unrelated key; insert 24 conflicts. Insert at upper bound 30 alone does not.

## Fenced shared-to-exclusive lock conversion (R076)

First local shared-to-exclusive conversion explicitly requests the same canonical scope; retain S until compatible atomic conversion or definitive root abort. Never release/reacquire or widen the range in this profile. Use admitted fairness order and exclude the transaction's own S when constructing blockers.

## Transaction ownership, identities and staged resource lifetimes (R081)

Do not treat physical locator stability, selected execution path, or row count as evidence that a semantic read dependency stayed valid. For a qualified serializable mode, compare the retained semantic footprint against its authoritative dependency evidence; if a predicate's descriptor or comparator changes, reject or revalidate only under that profile's rules. A same-count replacement inside the range does not preserve the prior result.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-009](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-009), [M14-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-010), [M14-011](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-011), [M14-046](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-046), [M14-054](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-054).

Advertise exact isolation and concurrency as a coherent profile; a lock-based strategy and an optimistic validation strategy may realize a declared guarantee but neither name proves serializability. In a two-row write-skew fixture with initially true joint predicate, disjoint writers must not both succeed under a qualified serializable profile; a snapshot-only profile is neither silently promoted nor used as fallback.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-105](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-105), [M39-112](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-112).

Separate formal profile claim from chosen concurrency mechanism. Reference schedule: under one qualified serializable domain, two transactions begin at the same cut and choose different writes from the same protected predicate observation. Compare trace to allowed serial histories; completion of both against stale predicate is failure, not a benchmark pass.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: requested read/write guarantee and current qualified concurrency profile. Output: pinned compatible reader or exclusive writer, never a downgraded guarantee. G1-V serializes writer collection/commit; readers linearize at coherent cut acquisition. D1C may separately admit its declared restricted snapshot/serializable operations; an optional OCC profile cannot be substituted. Fixture checks reader pinned before a DDL commit lacks the new object while reader after sees the complete new descriptor.

## Paired interface R091 · M05

[Integration rule M05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m05) · [Counterpart](../../../crates/samueldb-transaction/src/savepoint.contract.md).

M05 producer for transaction/src/savepoint: expose owner-issued active transaction evidence with declared exact isolation and optional nested/savepoint permissions. Qualification of one guarantee does not infer child rollback or let savepoints narrow retained read dependencies. G1-V/D1C base return unsupported for savepoint before any child effect or reservations.

## Implementation acceptance R096-ROOT-11

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C11. First profiles use one writer. Hold existing writer during typed read at captured coherent cut; second writer refuses without borrowing authorization from a read pin. Optional LOCAL-OCC1 control uses declared scoped predicate [5,9) with insert at 9, no conflict for that predicate alone; replace by insert at 8 and uniformly observe conflict before terminal. Never apply concurrency capability retroactively to base variant.

## End-to-end schedule R100-T03-3

[Implementation schedule T03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t03) · [Step 1](../../../crates/samueldb-transaction/src/savepoint.contract.md#end-to-end-schedule-r100-t03-1) · [Step 2](../../../crates/samueldb-mvcc/src/conflict.contract.md#end-to-end-schedule-r100-t03-2). Documentary acceptance only; not executed.

T03 · Step 3 of 3. In the intersecting case abort publication of A with a serialization retry before effect; publication count is one for B, and no X is visible. In the nonintersecting control A can commit its retained intent after remaining checks. Never discard a root dependency with its rolled-back stage or downgrade isolation to pass.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

On R100-T03 preserve exact requested isolation through validation and capture the pre-publication witness for both contenders. Compare public versions and effect count with a reference history for intersecting and unrelated inserts. Refuse sign-off if the serializable negative reports success by choosing weaker isolation or publishes even a partial A stage.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume the explicitly negotiated isolation plus typed pinned observations and authoritative journal bounds. After private staging, run exact write/write or predicate validation according to that named mode, then return an admissible disposition or retry to the transaction owner before effect. Missing comparable evidence cannot be replaced with a weaker mode, latest read or a count-only comparison.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

If current named isolation checks support the retained dependencies, pass private stage eligibility to commit, not terminal success. A verified dependency conflict refuses before effect; missing journal coverage cannot be disguised as no conflict or snapshot downgrade. Preserve required original supervision and unwind private stage; retry starts from a newly authorized snapshot and transaction identity only when no prior effect remained unresolved.

## Master clause reconciliation R117 M14-009

[Pinned master clause M14-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L707-L707) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-009). Reviewed-partial; design only, runtime NotRun.

Bind the requested contract to an exact isolation profile before taking observations. Under the qualified serializable mode preserve predicate and point dependencies until prepublication validation; intervening incompatible changes retry rather than weakening isolation. Exact snapshot visibility does not by itself prove global serializability or authorize a stronger profile label.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

G1-V proof of one writer and coherent pinned readers must not be marketed as separately qualified serializable optimistic or distributed isolation. Test the exact declared snapshot behavior; reject a request for unqualified isolation before opening more work. Later serializable/LOCAL-OCC1 proofs must include authoritative comparable journal and predicate/phantom evidence.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Validate requested isolation using owned read dependencies, allowed MVCC observation and authoritative comparable journal evidence. Do not import the planner, SQL or distributed coordinator to infer missing predicates or force a global profile. Unsupported consistency or journal gaps must not devolve into unchecked or weaker local success.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-ISO-HANDOVER: For each admitted isolation label exercise documented reader acquisition, then issue a snapshot-isolation write request. Record rejection before writer acquisition if that write mode is unsupported, rather than mapping it silently to the writer mode. For successful paths preserve the root/epoch/frontier acquisition point as witness; no global isolation claim follows.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L111: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L87: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L57: Implementation handoff R085 | Review section |
| Concurrency | L1: Rust contract: crates/samueldb-transaction/src/isolation.rs | Review section |
| Scalability | L31: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L93: Failure decisions R114 | Review section |
| Serialization | L79: literal candidate | Review context |
| Compatibility | L37: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L81: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-51902A0797B464C769EF-9E73E878F3 | 14 | requirement_group |
| REQ-51902A0797B464C769EF-53D0C7ED15 | 19 | requirement_group |
| TEST-51902A0797B464C769EF-2B1D6194EB | 24 | evidence_group |
| TEST-51902A0797B464C769EF-E095C56BC5 | 81 | evidence_group |
| TEST-51902A0797B464C769EF-92A28466EA | 117 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Accepts negotiated mode and pinned scope/observations, exact write/read witnesses and current frontier; supplies isolation validation disposition to serialized transaction decision owner. MVCC owns visibility and complete journal facts.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [205-p021-serializable-predicate-conflicts.md](../../../docs/implementation/205-p021-serializable-predicate-conflicts.md) · [transaction.contract.md](transaction.contract.md) · [savepoint.contract.md](savepoint.contract.md) · [conflict.contract.md](../../samueldb-mvcc/src/conflict.contract.md).

### Normative behaviour and paired verification

**REQ-51902A0797B464C769EF-R150-01.** MUST honor admitted guarantee exactly: baseline G1-V/D1C serialize single writer and linearize readers at coherent snapshot acquisition; no unpinned reads, implicit upgrade or fallback to weaker isolation. Additional snapshot-write or predicate modes require qualification and cannot be inferred from an in-memory provider.

**TEST-51902A0797B464C769EF-R150-01 (NotRun; verifies REQ-51902A0797B464C769EF-R150-01).** Reader R0 pins current descriptor cut, writer creates separate object and publishes; R0 cannot resolve new object, R1 sees it at whole successor. Attempt unqualified mode or read-to-write upgrade: refuse without acquiring writer/advancing frontier.

**REQ-51902A0797B464C769EF-R150-02.** MUST under LOCAL-OCC1 compare current original write versions and complete (S,H] journal with exact scoped read dependencies, including absence, empty predicates, old OR new changed keys, range limits and retained dependencies after cursor close. Missing/stale coverage or incomparable comparator refuses; never downgrade or retry after ambiguous decision.

**TEST-51902A0797B464C769EF-R150-02 (NotRun; verifies REQ-51902A0797B464C769EF-R150-02).** Optional serializable schedule A scans empty [20,30) at S; B inserts 25, A stages disjoint write and attempts decision: conflict. Control B inserts exactly 30 alone: no range conflict; separately old key 19→21 and same-key absence→presence→absence conflict. Remove journal segment before admission -> refuse without terminal.

### Applicability and open decisions

Baseline serializability uses ordered writer publication and read pin acquisition, not OCC proof. Snapshot isolation, lock arbitration and savepoints remain separately named optional profiles.

**Open before D4:** Independent serial-history checker, exact comparator and journal retention/lease proofs require runtime evidence; no existing source tested.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Coherent readers while durable result not applied.

Controlling design references: [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-51902A0797B464C769EF-R159-01.** D1C MUST NOT advance reader snapshots ahead of coherent root publication or use LOCAL-OCC1 to admit a second writer. Existing eligible immutable reader snapshots remain the exact acquired cuts.

**TEST-51902A0797B464C769EF-R159-01 (NotRun; verifies REQ-51902A0797B464C769EF-R159-01).** NotRun: Pause after barrier before apply, verify prior bound reader unchanged and no newly supplied future cut; second writer does not admit.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. Isolation MUST keep the eligible reader logical cut unchanged on a reserve-only H advance without making the proposed object visible or admitting another writer. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-51902A0797B464C769EF-R161-01.** Isolation MUST keep the eligible reader logical cut unchanged on a reserve-only H advance without making the proposed object visible or admitting another writer.

**TEST-51902A0797B464C769EF-R161-01 (NotRun; verifies REQ-51902A0797B464C769EF-R161-01).** Reader at F=0 E=0 observes no object 02 after durable reservation alone; after qualified terminal plus coherent publication a fresh reader may see it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 209 — authorized empty results retain owner lifetime checks

The selected G1-V transaction adapter MUST NOT classify a missing object, a private DDL-only descriptor's empty data set, or an equal-endpoint range as a successful read when the original physical pin or writer lifetime has expired. Scope and typed request validation remain the transaction/security/model owners' responsibilities; a denied read is not converted to an absence or a deadline oracle. Use the Storage API existing-owner pin validation described in [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) before acknowledging success on a no-content branch. No fresh pin, unrelated object traversal, public member inspection, new logical result authority, or extension of the active dependency graph is permitted. A physical check neither gives disclosure permission nor replaces the current Core operation/release boundary. Preserve original atomic cleanup and unchanged committed data when the original child expires.

**REQ-51902A0797B464C769EF-R209-01.** Every otherwise successful no-content result remains subject to the exact existing pin's current liveness and deadline.

**TEST-51902A0797B464C769EF-R209-01.** Compare healthy and expired same-scope reader missing Get/equal-range Scan and writer missing Get/private DDL Get/Scan. Assert typed Deadline rather than success after expiration and verify denied scope and exact original cleanup independently. Actual executed subsets are recorded in the separate verification register. No durable/production profile or full G1-V release is claimed here.

## Revision 214 — Original writer final private staging checkpoint

Under the approved writer-only LV5 scope, successful authorized Put/Delete must re-observe the original physical writer/base pin after the final typed owner authorization and complete relevant base lookup/comparison, before mutating the private overlay or returning a private staged/absent result. The actual provider's existing writer_base_pin gate checks exact identity, child, scope, fresh clock/deadline and now cancellation. This checkpoint observes the physical owner; no new pin, grant, callback under publication gate, or data publication occurs. Already observed cancellation refuses; no successful stage acknowledgement or committed result follows. A cancellation applied after this checkpoint may coexist with a private staged candidate; it still prevents publication if it wins the actual final provider gate. Disposal uses only exact original terminal cleanup. Existing base rows, comparison and stage allocation remain charged. No new provider/edge/profile; no claim that the checkpoint itself is a new atomic publication point.

**REQ-51902A0797B464C769EF-R214-01.** MUST perform the fresh original writer provider checkpoint after authorized typed preflight, base lookup and comparison in both Put and Delete before private overlay effects/acknowledgement, preserving actual final Commit cancellation semantics.

**TEST-51902A0797B464C769EF-R214-01 (separate local evidence; documentary NotRun).** Apply real original writer cancellation before an otherwise authorized Put/Delete; neither returns a successful staged result, explicit terminal writer drain succeeds, original committed value unchanged and fresh writer permitted. Confirm source ordering after last base access; the deterministic actual final publication boundary cases remain in the separate named LV5 transaction_atomicity control and are not replaced by this already-cancelled check.


## Revision 215 — Private full relation verification

**REQ-51902A0797B464C769EF-R215-01.** Given the exact current original read permit and pin, descriptor stamp and independent Security field-use grant, the private inspection MUST validate all roles before acquiring exactly one ObjectData child borrow. Enumerate the exact immutable count through budget-sized private pages, verify shape/extent and typed strict key order across page boundaries, check exact count and current field permission/pin on each page, and release every decoded entry. Reached EOF and actual exact provider end_members are separate obligations. Any failure drains or retains an unresolved obligation; only complete coverage plus successful drain creates the private closed observation. It does not create a registered Q0 attempt, result custody, public cursor or Core transfer authority. No callbacks, returned row references, whole-inventory collector or ordinary Scan dispatch.

**TEST-51902A0797B464C769EF-R215-01 (NotRun for complete production contract).** Run synthetic separate request through actual Core operation permit, Transaction and Memory: old and empty pinned relation reports private 0/1; five observed rows across pages 2/2/1 reports 5/3; ungranted projection denied without inventory; physical page budget exhaustion returns no inspection and exact held ledger is restored; same original pinned reader can retry, close drains. This tests private inventory only; full Q0 predicate/projection delivery, attempt binding and Core final gate remain NotRun.


## Revision 216 — Actual lending scan under registered attempt

**REQ-51902A0797B464C769EF-R216-01.** A single PrivateRelationInventory MUST bind original reader/pin, coherent owner cut, complete Security field-use authorization and exact Core attempt lineage. A lending scanner supplies only authorized ordered predicate/projection Value references to the statically prebound evaluator; it never exposes the full decoded Record, primary key not granted as output, physical member token, or mutable authority. Validate immutable total count, shape/canonical decoding, committed position and strict key order across finite charged pages. Explicit source EOF from next(None) and exact end_members drain are distinct. Every page and nested row/value/role backing is settled before owner prepares candidate. Any refusal terminally stops scan; attempt mismatch, early compiler termination or resource failure cannot masquerade as normal empty result. No arbitrary per-call callback and no change to ordinary Scan.

**TEST-51902A0797B464C769EF-R216-01 (NotRun for complete production contract).** Actual native Query fixture reads old/fresh pinned relation, exact primary order and projected fields, checks strict field roles, complete EOF and nested resource cleanup. Same original reader may retry a clean refusal; insufficient resource or incomplete scan cannot emit partial data. Independently verify LV5 baseline remains unchanged.


## Revision 217 — Cooperative original-attempt checkpoints and exact open refusal drain

**REQ-51902A0797B464C769EF-R217-01.** The original registered Q0 attempt MUST be checked before actual provider begin, after acquiring the exact child borrow and before count, before each new physical shape/copy and after decoded row work, at page completion, before and after lending role vectors, and before explicit EOF. These cooperative checkpoints use the Core attempt-specific cancellation/clock authority; never hold Core gate across provider locks or attempt to undo an already-in-flight physical copy. Cancellation at the next checkpoint terminally refuses private source progress, not absence/empty result. Owner cleanup always disposes its own exact original child and charged page/key backing independently of current cancellation. Pre-begin refusal proves no own borrow, so unrelated concurrent member activity on the same pin cannot convert a known no-borrow refusal to unresolved. A denied count after actual acquisition MUST end that exact borrow once; only successful checked end or positively proven failed-begin absence qualifies clean. Failed page/key/provider disposal is unresolved, never repaired by observing no current borrow. No original Read pin/registry close, writer cancellation or baseline Scan change.

**TEST-51902A0797B464C769EF-R217-01 (NotRun for complete contract; actual scoped evidence recorded separately).** Actual Q0 cancellation test controls accepted before dispatch, after prepared output before transfer and after known transfer; source review demonstrates before/after member checkpoints. Controlled mid-scan cancellation remains NotRun unless a real bounded provider observation exists, not inferred from a final-gate latch. A failed begin/disposal must never forge a drained certificate. Verify original reader remains usable after known-clean cancellation and exact charges are restored.

Approved synthetic mid-scan observation: after the trusted evaluator consumes a genuine nonempty private page, releases each lending row and the owner explicitly settles that decoded page, and strictly before another source page, the scanner may invoke the exact original attempt’s bounded static observer once. The counted provider borrow remains live; no provider/Core mutex, arbitrary callback, protected field/row/key data or public result is exposed. The observation is inert original-attempt metadata only. A one-page source may never reach this nonterminal checkpoint. Recheck authoritative cancellation immediately after the bounded wait; cancellation refuses further traversal and triggers exact drain and private result disposal. A test with two or more pages, actual pause and cancellation, independent original reader retry and exact charge restoration is required for controlled mid-scan evidence.

Scoped controlled observation reported by the actual host integration test `actual_q0_cancel_during_native_member_scan_drains_and_preserves_parent`: F3/E1, two real rows, page limit 1, bounded first nonterminal page checkpoint; accepted cancel before next page yields Cancelled, original read remains eligible for a fresh independent result [42,43], and exact held ledger restoration. This is not evidence of interrupted in-flight copy, exact provider call count, distributed cancellation, or broader runtime qualification.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-51902A0797B464C769EF-R218-01.** With_q0_selected_relation must bind exactly one original pinned relation, select by independently supplied inert stable ID, and check policy before the Catalog direct-ID lookup. An explicit ObjectRef::ExactName supplies only independent policy context; no Catalog name lookup occurs in this SQL branch. The observed Catalog name, identity and ID are checked before Model layout projection. Opaque handle selection retains original exact-incarnation and captured-epoch checks. Absent/mismatched scopes return the existing nondisclosing denial.

**TEST-51902A0797B464C769EF-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Original reader fixtures check exact projection, expected ID mismatch, hidden/absent field and SQL FROM mismatch. No live-source, durable or alternate-provider claim.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — static AGG0 owner interface and shared read lifecycle

**REQ-51902A0797B464C769EF-R219-01.** The existing private relation inventory takes disjoint original attempt-bound Security authorization variants. Projection retains exact predicate/projection role lending; aggregate lends only authorized operand references, never a Projection grant, and COUNT(*) has no per-row operand field vector/ticket/allocation. The aggregate scanner interface has only cooperative checkpoint/next, no physical cardinality accessor. Both variants consume the same actual ObjectData borrow, complete typed decode and strict canonical key order; exact EOF and successful provider drain remain independent requirements. Private aggregate exact-name selection first authorizes current policy name and aggregate relation prerequisites, walks the complete exact Catalog name comparison, uses reserved zero ID for absence in the independent aggregate-membership denial path, checks actual identity/name/ID authorization before detailed Model layout projection. Existing Handle branch verifies aggregate ID membership and original handle scope before source use. No second Read or provider source/count shortcut.

**TEST-51902A0797B464C769EF-R219-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** The selected Transaction scoped tests passed. Two independent compile-negative doctests deny public aggregate lending-row construction and use of a physical row count through the aggregate scanner interface. Actual registered host aggregate fixtures and reviewer controls reported separately. No D5/production or untested failure-injection claim.

This exact native volatile candidate changes no package edges, source formats, Core gate, external service, runtime activation or wider profile maturity. Earlier clauses remain authoritative outside this scoped refinement.


## Revision 220 — GROUP0 grouped owner integration

**REQ-51902A0797B464C769EF-R220-01.** The one existing private relation inventory and RelationScanner accept the additional disjoint original-attempt grouped Security proof. GROUP0 selection uses the same full charged exact Catalog name walk and original handle checks as AGG0, but independent group-purpose prechecks, so global aggregate authorization alone cannot qualify a group. The group key and only exact authorized reducer operands are lent to the grouped evaluator; if the key is also an operand, reuse the same decoded value reference, with both field-use roles independently checked. No physical count, raw row, repeated key-field lookup, duplicate physical read, or projector result is exposed. The existing authoritative source primary-key order, typed decode, EOF, drain and actual provider clock checks remain shared. Grouping order is Query output semantics, not physical source order.

**TEST-51902A0797B464C769EF-R220-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual GROUP0 registered-host tests, owner Security role refusals, and 2 new aggregate-group scanner/row compile-negative cases verify the scoped path. Full broader acceptance, fault injection beyond observed cases and production qualification remain NotRun.

This exact local candidate changes no package edges, source format, Core gate, external service or wider profile maturity. Earlier clauses remain authoritative outside this scoped refinement.


## Revision 220 — approved exact Q0-ORDER1 original owner handoff

**REQ-51902A0797B464C769EF-R220-02.** One original typed inventory supports an ordered authorization variant; a shared prechecked exact-object lookup applies only the corresponding Aggregate or Ordered relation policy before Model projection, with complete exact-name Catalog walk and reserved absent-ID refusal. ORDER1 lends only the separately authorized predicate/projection cells and one ranking loan; rank is not a projection grant, not a source row or physical owner. The existing immutable member borrow, canonical primary-key traversal, decoded row qualification, exhaustive EOF and checked drain are shared. Rank loan cannot outlive the exact page; selected predicate/projection buffers retain their checked custody; no public raw cursor/metadata.

**TEST-51902A0797B464C769EF-R220-02 (NotRun for full acceptance; scoped local evidence follows).** Selected Transaction 5 unit and 5 compile-fail doctests passed, including private ORDER1 row construction; actual independent host checks of permissions, current pinned snapshot and runtime order remain independently observed. No claim simultaneous writer publication during an outstanding metadata descriptor guard, only original cut preservation; lock is released before sort/final materialization.


### Joint Rev220 integration note

The GROUP0 and Q0-ORDER1 clauses above share the single inherited Transaction inventory/scan, explicit EOF, checked drain and Core transfer gate. The prechecked object selector now distinguishes Aggregate, Grouped and Ordered purpose variants without converting any one role to another. GROUP0 retains exact pre-scan charged preparation and single consumption; ORDER1 uses the distinct post-drain private materialization and cooperative current-attempt checkpoint. Each remains separately reviewed and activated, with no mixed request or new dependency.


## Revision 221 — SQL-J1 local reference owner implementation

**REQ-51902A0797B464C769EF-R221-01.** Authorize explicit role and original object before Model projection. Exact selected ID lookup stays on original Catalog, not parsed SQL name; original inert Handle validation is preserved. Reuse private RelationScanner and provider counted members, with separate Security Join role proof per descriptor. Freeze authorized equality, residual, predicate and projection values in charged owned row vectors; no raw physical row, ordinal or count leaves scanner. A checked u64 outer ordinal follows actual next left; one fresh right member borrow starts at same retained pin. Right None is allowed only after real terminal and checked drain; finish_outer consumes completion, next left requires that exact ordinal settled. Left None and final checked drain, all ordinals completed and no provider member obligations are required before candidate completion. On failure release both exact children; unknown closure cannot produce a stage. No physical-count shortcut or new provider edge.

**TEST-51902A0797B464C769EF-R221-01.** Actual selected static host must verify right replay per left, self-join distinct roles, EOF and empty handling, cancellation and resource failure with zero partial output. Scope-specific runtime integration tracked separately; no standalone provider qualification inferred.


## Rev221 — SDL-K1 transaction implementation

**REQ-51902A0797B464C769EF-R221-K1-01.** K1 exact selection prechecks independently supplied stable KV id under current Get and point rights before catalog descriptor projection, never searches a parsed namespace name. The original immutable native Get validates one counted ObjectData membership borrow, same pin and exact canonical member order/cut, checks cancellation during member validation, and obtains exact found or complete absence. This volatile reference performs physical inventory validation, not an index probe and not a second logical scan. A moved Found entry retains original committed position and attempt-lineage typed key/value; other entries are disposed with checked release. No intermediate publication.

**TEST-51902A0797B464C769EF-R221-K1-01 (verifies REQ-51902A0797B464C769EF-R221-K1-01).** Exercise authorized Found and absent; deny wrong model/name/identity/key type, disallow foreign attempt custody and corrupt/null stored value; failure during member observation/drain cannot infer absence. Independent final integration evidence is recorded in the separate verification register; hosted CI and production qualification remain NotRun.


### Joint Rev221 integration note

SQL-J1 and SDL-K1 remain separate, default-off statically reviewed roles on the same original Core transfer/cancellation gate. Join requires its exact same-pin left/right replay closure and may not substitute point evidence; K1 requires its exact single point child and may not substitute scan evidence. Both manifest feature selections can compile together without cross-admitting a request. No additional provider, publication gate, or dependency edge is introduced.

Rev221 R194 exact selector clarification: the request supplies only an inert stable ID and neutral syntax, not a raw-name ObjectRef. The trusted registered adapter checks current rights and retrieves the exact immutable descriptor by stable ID under the original captured Catalog cut; Model mints its opaque ObjectRef::Handle locally before Query receives any descriptor/key binding. No second lookup, caller-minted handle, or raw-name fallback is admitted. The handle is not returned to the requestor.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-51902A0797B464C769EF-R224-01.** Candidate cut refuses catalog epoch beyond decision frontier and reserved H=0. Reserve leaves decision frontier/catalog epoch untouched; candidate inspection does not become a reader visibility pin, actual applied state or writer authorization.

**TEST-51902A0797B464C769EF-R224-01 (verifies REQ-51902A0797B464C769EF-R224-01).** Actual reserve-only and abort candidate retain prior cut; exact commit decision candidate advances independently of actual logical apply. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.
