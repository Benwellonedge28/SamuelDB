---
document_id: "SDB-DOC-B6EF2269EC4DCACF0313"
title: "Rust contract: crates/samueldb-mvcc/src/conflict.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/conflict.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/conflict.contract.md"
implementation_path: "crates/samueldb-mvcc/src/conflict.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B6EF2269EC4DCACF0313-813FFB0E44","REQ-B6EF2269EC4DCACF0313-6D2BA34116","REQ-B6EF2269EC4DCACF0313-R150-01","REQ-B6EF2269EC4DCACF0313-R150-02","REQ-B6EF2269EC4DCACF0313-R158-01","REQ-B6EF2269EC4DCACF0313-R159-01","REQ-B6EF2269EC4DCACF0313-R160-01","REQ-B6EF2269EC4DCACF0313-R197-01","REQ-B6EF2269EC4DCACF0313-R237-01"]
test_ids: ["TEST-B6EF2269EC4DCACF0313-A2E94225D0","TEST-B6EF2269EC4DCACF0313-25FC8B2EAD","TEST-B6EF2269EC4DCACF0313-7D0995E982","TEST-B6EF2269EC4DCACF0313-R150-01","TEST-B6EF2269EC4DCACF0313-R150-02","TEST-B6EF2269EC4DCACF0313-R158-01","TEST-B6EF2269EC4DCACF0313-R159-01","TEST-B6EF2269EC4DCACF0313-R160-01","TEST-B6EF2269EC4DCACF0313-R197-01","TEST-B6EF2269EC4DCACF0313-R237-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "22f8996fdfe67b08104fbda2d1c29707f62014ff5496e591892ff15c1caf3a8f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5943248b1beac80ad9f5f8a2ebff01c91817fef80c3b447dc718dd8d22f38a7e"
paired_requirement_tests: [{"requirement":"REQ-B6EF2269EC4DCACF0313-R150-01","test":"TEST-B6EF2269EC4DCACF0313-R150-01","status":"NotRun"},{"requirement":"REQ-B6EF2269EC4DCACF0313-R150-02","test":"TEST-B6EF2269EC4DCACF0313-R150-02","status":"NotRun"},{"requirement":"REQ-B6EF2269EC4DCACF0313-R158-01","test":"TEST-B6EF2269EC4DCACF0313-R158-01","status":"NotRun"},{"requirement":"REQ-B6EF2269EC4DCACF0313-R159-01","test":"TEST-B6EF2269EC4DCACF0313-R159-01","status":"NotRun"},{"requirement":"REQ-B6EF2269EC4DCACF0313-R160-01","test":"TEST-B6EF2269EC4DCACF0313-R160-01","status":"NotRun"},{"requirement":"REQ-B6EF2269EC4DCACF0313-R197-01","test":"TEST-B6EF2269EC4DCACF0313-R197-01","status":"NotRun"},{"requirement":"REQ-B6EF2269EC4DCACF0313-R237-01","test":"TEST-B6EF2269EC4DCACF0313-R237-01","status":"NotRun"}]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified."}
---

# Rust contract: crates/samueldb-mvcc/src/conflict.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/conflict.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Observed point/range dependencies and bounded mutation journal produce validation evidence.

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Record empty predicates and conservatively cover unprovable spans at whole-object granularity.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
SerializationRetry rejects when required evidence pruned or predicate changed.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Read empty range then insert matching key elsewhere; reader writer cannot both certify incompatible state.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## LOCAL-OCC1 exact intersection and conservative absence (R062)

Inputs are typed scoped read footprint and original write witnesses, resolved descriptor generation and exact gap-free journal over (S,H] to validate under decision order. Compare canonical logical key order through declared comparator, not raw CV1 byte order; check old or new key plus result-affecting row writes. Treat ABA insert/delete as intervening changes, not equality revival. Missing predecessor or unsupported query dependency cannot produce Valid. Use a grant for conservative whole-object coverage or refuse; avoid cross-tenant leak in reported conflict details. Fixture signed Integer range [−2,2) intersects new −1 and not endpoint 2; independently validate byte order cannot be used to reverse this.

## MVCC visibility, version evidence and retention (R081)

Keep dependency evidence for logical row attributes capable of changing filter, projection, order or predicate coverage. An unchanged primary key with a qualifier moving from false to true intersects the predicate when the admitted proof requires that field. If provider summaries cannot rule out such a mutation, use the authorized conservative dependency or report retry; never mark Valid from unchanged keys alone.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-025](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-025), [M14-026](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-026).

Detect conflicts using affected logical keys and relevant predicate/range evidence, not physical layout location. Stage one writer after reading absence in an authorized range while another inserts into that range under an admitted serializable profile. At most a legal serial history validates even when the first writes a distinct key or the index is rebuilt.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: profile, original base version or absence witness and staged canonical key. Output: qualified version validation or typed refusal. First-profile serialized writer freezes one base; compare expected version against preimage, ignoring old tombstones as live row proofs. A fixture delete/reinsert with equal bytes in a separately admitted conditional profile must still reject stale version use; G1-V does not provide conditional Put.

## Paired interface R089 · T04

[Integration rule T04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t04) · [Counterpart](../../../crates/samueldb-transaction/src/transaction.contract.md).

T04 consumer of samueldb-transaction/src/transaction: compare sealed snapshot, frontier, exact role and complete journal (S,H] under the decision lease. Fixture key 24 insertion conflicts after LIMIT 1 and cursor close; key 30 is outside the half-open predicate. Missing interval or incompatible comparator refuses rather than returning a narrow based-on-visible-rows proof; G1-V and D1C base do not acquire concurrent writes here.

## Implementation acceptance R094-ROOT-13

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-13. In separately named LOCAL-OCC1 fixture staged A reads bounded [20,30) under admitted semantics and closes cursor after result 27; B inserts 24 before A's root validation. With full journal, A refuses stale predicate dependency, independent of chosen LIMIT cap. Positive control B inserts 30 outside boundary under unchanged dependencies, allowing eligible A to continue. Unproved intervening history must refuse even when latest samples match; base G1-V/D1C are not concurrent-write lanes.

## End-to-end schedule R100-T03-2

[Implementation schedule T03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t03) · [Step 1](../../../crates/samueldb-transaction/src/savepoint.contract.md#end-to-end-schedule-r100-t03-1) · [Step 3](../../../crates/samueldb-transaction/src/isolation.contract.md#end-to-end-schedule-r100-t03-3). Documentary acceptance only; not executed.

T03 · Step 2 of 3. Between that root's read and validation, commit B inserting k within [a,m). Compare exact interval evidence, not row-count changes for unrelated keys. A paired positive control inserts z outside the interval with no other overlap; it must not produce a conflict for this predicate alone.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-T03 pause after rollback to the savepoint and measure the still-live predicate evidence. Check the independently sorted interval [a,m) against key k and z, then observe the validator's journal/cut and publication eligibility. Dropping the dependency or conflicting merely on unrelated count changes blocks sign-off despite passing a general write-conflict test.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Only wire validation after transaction observation and the current comparable journal/coverage owners supply same-scope evidence. Compare point/range facts and relevant read dependencies before reporting conflict or admissible status to the isolation owner. Losing a relevant read in savepoint cleanup or comparing a count instead of presence/phantom proof blocks the decision rather than choosing weaker isolation.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A verified matching comparison cut and inclusive/exclusive interval rules can produce a dependency decision. Missing prefix, incompatible scope or stale observation is not no conflict; an in-range change can block publication even after a savepoint removed a private suffix. Private stage cleanup never erases relevant root dependency before classification; retry under fresh qualified history.

## Master clause reconciliation R117 M14-026

[Pinned master clause M14-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L728-L728) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-026). Reviewed-partial; design only, runtime NotRun.

Compare exact changed intervals and their endpoints at a compatible authoritative scope, not counts or shared display labels. A retained read of [a,m) conflicts with later admitted k in that interval under the relevant serializable profile; independent z does not conflict for this dependency alone. Missing comparable journal evidence blocks instead of certifying no conflict.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Where G1-V only exposes the sole writer, keep LOCAL-OCC1 and any later serializable-concurrency claims independent. Release the named optional conflict path only after exact pre-effect journal/predicate evidence plus relevant retained-root dependency controls cover phantoms and stale authority. Missing protection cannot fall back to a weaker success.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Provide exact typed comparable dependency evidence over the approved MVCC cut and changed-key inputs; the transaction owner decides whether and how to retry. A reverse dependency on transaction manager, query planner or concrete indexes cannot reconstruct a missing predicate journal. Incomparable history blocks the requested conflict proof rather than granting no-conflict.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-NO-OCC-HANDOVER: Demand an additional writable isolation mode while the sole volatile writer stays admitted. Capture rejection before any alternate write path, plus unchanged owner identity for the real writer. A Busy result from an ordinary competing writer is admission evidence only and cannot be substituted for optional OCC validation evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L75: literal candidate | Review context |
| Compatibility | L31: MVCC visibility, version evidence and retention (R081) | Review section |
| Observability | L31: MVCC visibility, version evidence and retention (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B6EF2269EC4DCACF0313-813FFB0E44 | 12 | requirement_group |
| REQ-B6EF2269EC4DCACF0313-6D2BA34116 | 17 | requirement_group |
| TEST-B6EF2269EC4DCACF0313-A2E94225D0 | 22 | evidence_group |
| TEST-B6EF2269EC4DCACF0313-25FC8B2EAD | 65 | evidence_group |
| TEST-B6EF2269EC4DCACF0313-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: admitted snapshot/descriptor/comparator/scope and exact original key version or absence witnesses, plus complete point/range/predicate dependencies and bounded changed-key evidence. Output: comparable validation evidence (conflict, no demonstrated conflict within complete proof, unavailable/retry), not writer gate/terminal decision.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [ISOLATION.md](../../../docs/transactions/ISOLATION.md) · [snapshot.contract.md](snapshot.contract.md) · [version.contract.md](version.contract.md) · [205-p021-serializable-predicate-conflicts.md](../../../docs/implementation/205-p021-serializable-predicate-conflicts.md).

### Normative behaviour and paired verification

**REQ-B6EF2269EC4DCACF0313-R150-01.** MUST maintain G1-V serialized writer semantics: only one live writer owns private overlay under frozen base; ordinary competing BeginWrite returns Busy, and unqualified multiple writable admission is unsupported. Compare expected original preimage where required; do not offer conditional Put/savepoints merely because evidence can be represented.

**TEST-B6EF2269EC4DCACF0313-R150-01 (NotRun; verifies REQ-B6EF2269EC4DCACF0313-R150-01).** NotRun: W1 holds sole admitted writer at cut 3 with key absent, stages put then delete. Request ordinary W2 and optional conditional Put/OCC mode while W1 live: Busy/unsupported as appropriate before any private overlay or ownership change. Empty net mutation refuses commit without advancing root; existing reader unchanged.

**REQ-B6EF2269EC4DCACF0313-R150-02.** MUST in separately qualified LOCAL-OCC1 validate original read/write witnesses against exact complete same-incarnation journal (S,H], including blind writes, empty predicates, predicate-relevant old/new changes and stable half-open comparator limits. A changed qualifier with same primary key still conflicts if it changes result; incomplete history/stale descriptor or journal generation refuses rather than no-conflict. A conservative whole-object dependency is allowed only where qualified/budgeted; release/cancel cursor does not erase observed dependency.

**TEST-B6EF2269EC4DCACF0313-R150-02 (NotRun; verifies REQ-B6EF2269EC4DCACF0313-R150-02).** NotRun: private writer scans [20,30) ORDER BY key LIMIT 1, gets 27 then closes cursor; competing commit inserts 24, so validation refuses before terminal despite disjoint final write. Control insertion exactly 30 outside range can qualify if all other dependencies satisfied; remove one journal entry or mutate qualifying predicate field without changing key and verify neither yields no-conflict.

### Applicability and open decisions

No scheduling, retry issuance, terminal persistence, query planner/index or direct transaction dependency; transaction coordinator revalidates owner evidence under same decision ordering. Serializable optional profile is not inferred from baseline Busy or snapshot read.

**Open before D4:** Dependency representation for full-result-relevant predicates, actual journal coverage and proof lifetime, conditional profiles and Safe Rust concurrent scheduler remain gated; NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

In the selected G1-V conflict module the only positive role is checking authorized writer's exact original scoped root/preimage and the current gate owner witness for the serialized decision; it does not allocate predicates or a competing journal. On a proved same-scope expected predecessor mismatch return the existing native Serialization code, whereas an unauthorized foreign token is Denied and ordinary second writer is Busy at manager, not a conflict-module retry. LOCAL-OCC1, predicate journal, conditional Put and savepoints stay cfg-excluded. No durable retry or external resolver.

Controlling design references: [manager.contract.md](../../samueldb-transaction/src/manager.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-B6EF2269EC4DCACF0313-R158-01.** The G1-V conflict module MUST validate only the admitted single-writer preimage/owner boundary and MUST NOT collect or require an optional OCC journal.

**TEST-B6EF2269EC4DCACF0313-R158-01 (NotRun; verifies REQ-B6EF2269EC4DCACF0313-R158-01).** NotRun: admitted W1 has exact original predecessor; stage and verify expected gate evidence with optional journal absent. Try second writer -> Busy, same-scope mismatched predecessor -> Serialization, foreign token -> Denied; no journal provider hook or root advance on refusal.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Local conflict validation MUST consume the selected verified snapshot plus its declared read/write conflict evidence, never reconstruct success from cached precrash validation. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-B6EF2269EC4DCACF0313-R159-01.** Local conflict validation MUST consume the selected verified snapshot plus its declared read/write conflict evidence, never reconstruct success from cached precrash validation.

**TEST-B6EF2269EC4DCACF0313-R159-01 (NotRun; verifies REQ-B6EF2269EC4DCACF0313-R159-01).** A precrash proposal passes validation but terminal proof is missing after restart; conflict validation cannot publish it as committed.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Conflict MUST check the expected predecessor of the qualified local cut only; optional OCC and branch semantics are excluded. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-B6EF2269EC4DCACF0313-R160-01.** Conflict MUST check the expected predecessor of the qualified local cut only; optional OCC and branch semantics are excluded.

**TEST-B6EF2269EC4DCACF0313-R160-01 (NotRun; verifies REQ-B6EF2269EC4DCACF0313-R160-01).** Same object and equal bytes but wrong predecessor revision; refuse apply and leave reservation burned.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 197 — Candidate design closure

PREDICATE-FENCE0 selects actual pure owner algorithm (not G1-V conflict branch). Validate complete exact original scope/footprints and contiguous full per-commit fixture coverage (S,H]; checked positions, explicit empty-complete record proof. Scan all old OR new result-relevant changed keys against every original point/range/whole object, including absence, LIMIT and closed cursor requirements, metadata change conflicts, ABA retained history. Full proof before positive eligibility or conclusive conflict; malformed/missing history/mismatched generation refuses, no external retry/commit authority. Resource work metering per visited record/endpoint/compare. No actual writer or history acquisition.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [205-p021-serializable-predicate-conflicts.md](../../../docs/implementation/205-p021-serializable-predicate-conflicts.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md).

**REQ-B6EF2269EC4DCACF0313-R197-01.** Reference conflict comparator MUST preserve half-open boundary, old/new movement and ABA conflict; missing history cannot qualify no-conflict.

**TEST-B6EF2269EC4DCACF0313-R197-01 (NotRun; verifies REQ-B6EF2269EC4DCACF0313-R197-01).** PFV-01–05 actual independent expected intersection/coverage result, no authority or partial success. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected owner-scoped implementation

Exact inert signed i64 sealed point/half-open range/whole-object read footprints and complete scoped contiguous S+1..H journal. Reject unknown/unsealed, mismatched tenant/object/schema/comparator, invalid interval, missing/duplicate/extra/invalid records, unproved empty list. Compare every old and new endpoint, including equal key non-key changes and ABA across journal. Metadata dependency from range/whole or explicit marker independently conflicts. Explicit no-row-effect marker required for empty changes, metadata change independent. No result until full history validates; checked successor at actual needed step supports H=max. Each record/list/element/endpoint/comparison charged; no allocation, no actual publication or serializable decision.

**REQ-B6EF2269EC4DCACF0313-R237-01.** Preserve the exact approved scope, ownership and fail-closed selector.

**TEST-B6EF2269EC4DCACF0313-R237-01 (NotRun contract register; verifies REQ-B6EF2269EC4DCACF0313-R237-01).** Reproduce the actual scoped positive and negative observations listed above; record separately collected local evidence without production or hosted readiness claims.
