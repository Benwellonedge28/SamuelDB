---
document_id: "SDB-DOC-51902A0797B464C769EF"
title: "Rust contract: crates/samueldb-transaction/src/isolation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 161
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/isolation.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/isolation.contract.md"
implementation_path: "crates/samueldb-transaction/src/isolation.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-51902A0797B464C769EF-9E73E878F3","REQ-51902A0797B464C769EF-53D0C7ED15","REQ-51902A0797B464C769EF-R150-01","REQ-51902A0797B464C769EF-R150-02","REQ-51902A0797B464C769EF-R159-01","REQ-51902A0797B464C769EF-R161-01"]
test_ids: ["TEST-51902A0797B464C769EF-2B1D6194EB","TEST-51902A0797B464C769EF-E095C56BC5","TEST-51902A0797B464C769EF-92A28466EA","TEST-51902A0797B464C769EF-R150-01","TEST-51902A0797B464C769EF-R150-02","TEST-51902A0797B464C769EF-R159-01","TEST-51902A0797B464C769EF-R161-01"]
referenced_requirement_ids: ["F12","F13","F76","P021","P099"]
prior_document_sha256: "0c45d1e974d9c942a822aeb978a4026008052ef1e6cdbc8a57df901523ff0536"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "93fbd829ac03554198dd5cdf88440768e2b8b1dafc980ed9ed392293a05aad88"
paired_requirement_tests: [{"requirement":"REQ-51902A0797B464C769EF-R150-01","test":"TEST-51902A0797B464C769EF-R150-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R150-02","test":"TEST-51902A0797B464C769EF-R150-02","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R159-01","test":"TEST-51902A0797B464C769EF-R159-01","status":"NotRun"},{"requirement":"REQ-51902A0797B464C769EF-R161-01","test":"TEST-51902A0797B464C769EF-R161-01","status":"NotRun"}]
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
