---
document_id: "SDB-DOC-6E1FD1FD514F10B26941"
title: "Contract: tests/fault/serializable_predicate_fences.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "tests/fault/serializable_predicate_fences.rs"
contract_level: 5
design_path: "tests/fault/serializable_predicate_fences.contract.md"
implementation_path: "tests/fault/serializable_predicate_fences.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6E1FD1FD514F10B26941-R154-01","REQ-6E1FD1FD514F10B26941-R154-02","REQ-6E1FD1FD514F10B26941-R193-01","REQ-6E1FD1FD514F10B26941-R197-01","REQ-6E1FD1FD514F10B26941-R198-01","REQ-6E1FD1FD514F10B26941-R237-01"]
test_ids: ["TEST-6E1FD1FD514F10B26941-17CB705FB6","TEST-6E1FD1FD514F10B26941-D66C8349D9","TEST-6E1FD1FD514F10B26941-6E76D776AF","TEST-6E1FD1FD514F10B26941-R154-01","TEST-6E1FD1FD514F10B26941-R154-02","TEST-6E1FD1FD514F10B26941-R193-01","TEST-6E1FD1FD514F10B26941-R197-01","TEST-6E1FD1FD514F10B26941-R198-01","TEST-6E1FD1FD514F10B26941-R237-01"]
referenced_requirement_ids: ["P021","P099"]
prior_document_sha256: "1545ea204d90a81569956a1e3afebe91b9247f86e62cae51c4519bd3d1246780"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2791fcd28ed2af7c8ce7f5d38f915c0483945f943901ebda33c26beaabb8efc2"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-6E1FD1FD514F10B26941-6E76D776AF"],"verification":["TEST-6E1FD1FD514F10B26941-6E76D776AF"]}}
paired_requirement_tests: [{"requirement":"REQ-6E1FD1FD514F10B26941-R154-01","test":"TEST-6E1FD1FD514F10B26941-R154-01","status":"NotRun"},{"requirement":"REQ-6E1FD1FD514F10B26941-R154-02","test":"TEST-6E1FD1FD514F10B26941-R154-02","status":"NotRun"},{"requirement":"REQ-6E1FD1FD514F10B26941-R193-01","test":"TEST-6E1FD1FD514F10B26941-R193-01","status":"NotRun"},{"requirement":"REQ-6E1FD1FD514F10B26941-R197-01","test":"TEST-6E1FD1FD514F10B26941-R197-01","status":"NotRun"},{"requirement":"REQ-6E1FD1FD514F10B26941-R198-01","test":"TEST-6E1FD1FD514F10B26941-R198-01","status":"NotRun"},{"requirement":"REQ-6E1FD1FD514F10B26941-R237-01","test":"TEST-6E1FD1FD514F10B26941-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified serializable isolation profile, fence/comparator and history retention."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified."}
approved_design_scopes: ["PREDICATE-FENCE0-VERIFY: D4 scoped; runtime NotRun"]
---

# Contract: tests/fault/serializable_predicate_fences.rs

**Proposed Safe Rust test source, not implemented.** Owner: testkit. [Controlling acceptance](../../docs/implementation/205-p021-serializable-predicate-conflicts.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Independent fixtures
Verify phantom, movement, write-skew, omitted history and lost terminal reply. Include negative, interruption and recovery cases in the controlling design; assert no unauthorized output, duplicate effect or unaccounted resource where relevant.

## LOCAL-OCC1 controlled overlap cases (R062)

Use explicit safe phase gates and an independent tiny serial-history oracle. At common S, stage two writes to disjoint keys and verify both serialize; same original key conflicts. Phantom fixture [20,30) LIMIT 1 emits 27, cancel page, insert 24 from another writer: no stale decision on first intent. Test 30-only change as nonintersection. Insert/delete ABA on absent original key refuses even after absence restored. Swap journal or descriptor generation at chosen phase and verify no new terminal unless final seal already won. Then require original Resolve, not runtime retry. Do not claim real engine execution from checking a reference model.

## Executable examples and independent proof boundaries (R081)

At common cut both enabled rows satisfy count=2; concurrently stage disabling different rows only when count=2. In either legal serial order one disables and the other must abstain or conflict. Publishing both fails serializability despite disjoint write keys.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M50-010](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-010).

Run two deterministic schedules around validation: same predicate initially yields A and B, with concurrent writers each deleting the row the other read; then alter schedule to serialize admission. Independently enumerate allowed serial outcomes; reject publication of both based on the same stale predicate. Attach peer handoff, cancellation and grant-release observations to exact run identity rather than assuming simultaneous thread start.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-113](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-113).

Schedule two transactions and a retained reader with deterministic barriers around conflict validation and decision, recording the admission and observable cuts. Show denied out-of-scope access does not affect available authorized histories and a blocked writer holding no effect cannot be treated as committed. Assert reference results after actual interleaving, not simply that multiple threads ran.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Pin predicate [20,30). From another transaction move key 31→29, touching interior through a new committed key; first stale validation must refuse under admitted serializable profile. Control moves 31→30 and has no predicate overlap at upper-exclusive bound; assert no predicate-conflict reason, not a guarantee that unrelated validation always passes. Record old/new owner epoch and verified write-set evidence.

## Paired interface R089 · V04

[Integration rule V04](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v04) · [Counterpart](../../tests/fault/online_index_cutover.contract.md).

V04 effect half paired with tests/fault/online_index_cutover: authorized range [20,30), key 25 with row version V3, and pinned read. Concurrent typed replacement changes value at same key to V4. For an exact qualified predicate that observed value, stale write validation cannot ignore relevant version change just because key comparator still equals. Independent oracle records read dependency and matching logical effect, with no adjudication of unqualified isolation.

## Implementation acceptance R094-TESTS-07

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A07 condition: qualified local serializable predicate [20,30), old tuple k=25,v=1 transitively used to stage disjoint write. Interrupt candidate at validation while another writer changes v→2 at k=25. First transaction stale guard must refuse even though index key unchanged; discard only its staging and retain committed replacement. Emit dependency witness, validation generation and typed qualified conflict; write observation must show no stale additional effect.

## End-to-end schedule R101-V03-2

[Implementation schedule V03](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v03) · [Step 1](../../examples/transactions/src/main.contract.md#end-to-end-schedule-r101-v03-1) · [Step 3](../../tests/integration/transaction_boundaries.contract.md#end-to-end-schedule-r101-v03-3). Documentary acceptance only; not executed.

V03 controlled fault: release writer A through verified decision, pause B before conditional predicate validation with original read range and dependency proof. Changed visible tuple within predicate must fence B's stale second disable, even disjoint write keys. In separate control rebind B at new cut and have it observe count 1. Discard only B staging, keep A proof and retained readers. NotRun.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V03-2 freeze exact independently qualified LOCAL-OCC1 target, same base cut and observed predicate [both enabled] dependency. Comparator independent of lock implementation requires at most one disabling effect in stale-intent case; new-cut control observes one then abstains. Missing A publication/B validation ordering or pin/drain counters leaves Incomplete, not a valid serial history by assumption.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Start only after optional LOCAL-OCC1 requirements in samueldb-transaction/src/isolation.rs and samueldb-mvcc/src/conflict.rs are independently qualified. Freeze predicate/read-set oracle before two prepared candidates, then observe matched stale validation fence and compare allowed serial histories. Transaction-boundary signoff consumes proof/order/decision evidence; missing hook or profile keeps concurrency case unqualified and does not silently change first G1-V writer model.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R101-V03-2: stale B under admitted LOCAL-OCC1 must refuse after observed A predicate-changing commit, while a fresh current B may abstain. A reached second stale effect is Fail; missing A publication, B validation or original dependency witness is Incomplete. Preserve authoritative initial/final histories and reservation counters; rerun a fresh deterministic schedule under same optional qualified profile, never substitute single-writer G1-V.

## Master clause reconciliation R119 M42-003

[Pinned master clause M42-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2842-L2842) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m42-003). Reviewed-partial; design only, runtime NotRun.

On qualified LOCAL-OCC1, test half-open predicate [20,30) with same key replacement at observed row 27 and an independently typed control at exclusive endpoint 30. Replacing the live depended-on row must stale the decision, even when the index key set is unchanged; endpoint-only write supplies no range-intersection conflict although other checks may refuse. Emit predicate/version witness and final authority independently.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later independently admitted LOCAL-OCC1/P021 or other specifically qualified serializable-validation profile. Missing exact predicate tracking and final dependency/fence proof is unsupported or incomplete, never silent snapshot/multiwriter substitution. Preserve G1-V's single-writer declared isolation independently; fixtures exercising predicate races do not imply globally qualified serializable snapshots.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Run only separately qualified local validation through samueldb-transaction/src/isolation.rs and scoped dependency proof in samueldb-mvcc/src/conflict.rs. Harness can gate named actors and independently enumerate serial histories; must not mutate read-set proofs or drop actual blockers to obtain a wished-for permit. Absent exact validation/cut or transition observer keeps test Incomplete, while unqualified isolation is Unsupported before staging.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP13 predicate worksheet: LOCAL-OCC1 two admitted writers at same cut observe both A/B enabled and independently stage disjoint disables. Enumerate serial reference paths: after first disables, second must abstain on fresh observation or stale validation refuses. Record read predicate, observed commit ordering, actual effects and rollback grant disposal, not a successful serializable label inferred from disjoint writes. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L26: literal candidate | Review context |
| Ownership | L82: Dependency and authority boundary R128 | Review section |
| Does not own | L82: Dependency and authority boundary R128 | Review section |
| Requirements | L16: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L32: literal candidate | Review context |
| Dependencies | L58: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L28: Implementation handoff R087 | Review section |
| Behaviour | L20: literal candidate | Review context |
| Integration | L28: Implementation handoff R087 | Review section |
| Concurrency | L1: Contract: tests/fault/serializable_predicate_fences.rs | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L20: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L64: Failure decisions R113 | Review section |
| Recovery | L64: Failure decisions R113 | Review section |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L76: Release qualification relevance R123 | Review section |
| Observability | L52: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Contract: tests/fault/serializable_predicate_fences.rs | Review section |
| Acceptance criteria | L40: Implementation acceptance R094-TESTS-07 | Review section |
| Traceability | L16: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6E1FD1FD514F10B26941-17CB705FB6 | 5 | evidence_group |
| TEST-6E1FD1FD514F10B26941-D66C8349D9 | 52 | evidence_group |
| TEST-6E1FD1FD514F10B26941-6E76D776AF | 88 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L29–34, Implementation handoff R087; L33: Pin predicate [20,30). From another transaction move key 31→29, touching interior through a new committed key; first stale validation must refuse under admitted serializable profile. Control moves 31→30 and has no predicate overlap at upper-exclusive bound; assert no predicate-conflict reason, not a guarantee that unrelated validation always passes. Record old/new owner epoch and verified write-set evidence. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L83–88, Dependency and authority boundary R128; L87: Run only separately qualified local validation through samueldb-transaction/src/isolation.rs and scoped dependency proof in samueldb-mvcc/src/conflict.rs. Harness can gate named actors and independently enumerate serial histories; must not mutate read-set proofs or drop actual blockers to obtain a wished-for permit. Absent exact validation/cut or transition observer keeps test Incomplete, while unqualified isolation is Unsupported before staging.; existing IDs TEST-6E1FD1FD514F10B26941-6E76D776AF | Review applicability and completeness |
| Failure/recovery | L65–70, Failure decisions R113; L69: R101-V03-2: stale B under admitted LOCAL-OCC1 must refuse after observed A predicate-changing commit, while a fresh current B may abstain. A reached second stale effect is Fail; missing A publication, B validation or original dependency witness is Incomplete. Preserve authoritative initial/final histories and reservation counters; rerun a fresh deterministic schedule under same optional qualified profile, never substitute single-writer G1-V. | Review applicability and completeness |
| Acceptance evidence | L89–95, Implementation evidence packet R133; L93: VP13 predicate worksheet: LOCAL-OCC1 two admitted writers at same cut observe both A/B enabled and independently stage disjoint disables. Enumerate serial reference paths: after first disables, second must abstain on fresh observation or stale validation refuses. Record read predicate, observed commit ordering, actual effects and rollback grant disposal, not a successful serializable label inferred from disjoint writes. NotRun.; existing IDs TEST-6E1FD1FD514F10B26941-6E76D776AF | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Serializable predicate fence tests use deterministic overlap schedule and independent serial-history oracle against owner transaction seam.

Controlling and related design paths: [205-p021-serializable-predicate-conflicts.md](../../docs/implementation/205-p021-serializable-predicate-conflicts.md).

### Normative behaviour and paired acceptance

**REQ-6E1FD1FD514F10B26941-R154-01.** Predicate fence MUST reject a conflicting interior phantom even after page cancellation.

**TEST-6E1FD1FD514F10B26941-R154-01 (NotRun; verifies REQ-6E1FD1FD514F10B26941-R154-01).** NotRun: At shared cut read [20,30) LIMIT 1 observing 27, cancel scan page; insert 24 on second intent and commit. Assert first stale intent cannot publish a terminal effect.

**REQ-6E1FD1FD514F10B26941-R154-02.** ABA history MUST NOT be missed merely because final observed key is absent again.

**TEST-6E1FD1FD514F10B26941-R154-02 (NotRun; verifies REQ-6E1FD1FD514F10B26941-R154-02).** NotRun: Observe missing key k at original cut; concurrent writer inserts and deletes k, restoring absence. Assert first conditioned write refuses stale history, and same operation identity resolves lost terminal response rather than reruns.

### Applicability and remaining decisions

Reference schedule alone is not engine execution; official fence behavior needs instrumentation.

**Open before D4:** Actual phase control, retained history and loss-of-reply recovery remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Model exact predicate set and concurrent writes independently of queried rows; zero-row predicate still participates in conflict evidence. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [205-p021-serializable-predicate-conflicts.md](../../docs/implementation/205-p021-serializable-predicate-conflicts.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [online_index_cutover.contract.md](online_index_cutover.contract.md) · [425-r094-implementation-acceptance-cards.md](../../docs/implementation/425-r094-implementation-acceptance-cards.md) · [432-r101-end-to-end-schedules-round-four.md](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

**REQ-6E1FD1FD514F10B26941-R193-01.** An insertion matching a recorded empty predicate MUST not be omitted from serializability validation.

**TEST-6E1FD1FD514F10B26941-R193-01 (NotRun; verifies REQ-6E1FD1FD514F10B26941-R193-01).** T1 observes empty range [10,20), T2 inserts key 15 and commits; T1 stages conflicting dependent write. Assert no pair of commits that violates stated serial ordering; compare committed history and predicate witness independently. Repeat with insertion 25 as nonintersecting control where allowed. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified serializable isolation profile, fence/comparator and history retention..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

Selected fault test invokes actual MVCC predicate-fence0-reference evaluator, not live LOCAL-OCC1 engine and not duplicated test validation logic. Construct exact original scope, sealed point/range read witness even absent/empty results or LIMIT1, complete synthetic journal and metadata markers. PFV-01–05 prove interior insert vs excluded upper endpoint, old/new movement, non-key update, ABA, exact missing history, same original comparator, checked S/H, simulated validation order write-skew and bounded work stop. Independent expected outcomes are tabular constants and small mathematical examples; report fixture eligibility only, no even one actual serializable commit or durable recovery claim. Separate predicate-fence0-reference selector on samueldb-mvcc default off; exactly lib.rs and conflict.rs, normal direct Resource/g1-v and Error/g1-v only (defaults off), Resource→Error/Error→none; no Core/Types, actual MVCC provider or normal g1-v feature union. Test target serializable_predicate_fences at ../../tests/fault/serializable_predicate_fences.rs from crates/samueldb-mvcc with required selector; no new files, dev/build/external dependency or extra target. Exact 18 selected source paths 2 MVCC+15 inherited+1 test, x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [205-p021-serializable-predicate-conflicts.md](../../docs/implementation/205-p021-serializable-predicate-conflicts.md) · [mvcc.md](../../docs/implementation/crates/mvcc.md) · [Cargo.toml.contract.md](../../crates/samueldb-mvcc/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-mvcc/src/lib.contract.md) · [conflict.contract.md](../../crates/samueldb-mvcc/src/conflict.contract.md).

**REQ-6E1FD1FD514F10B26941-R197-01.** Fault verification MUST use actual owner reference comparison and positively exercise no-conflict as well as true phantom/ABA conflicts; no assumption real OCC implementation executed.

**TEST-6E1FD1FD514F10B26941-R197-01 (NotRun; verifies REQ-6E1FD1FD514F10B26941-R197-01).** PFV-01–05 all exact fixture vectors, test graph and resource negative observations; actual tests NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/fault/serializable_predicate_fences.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): PREDICATE-FENCE0-VERIFY. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6E1FD1FD514F10B26941-R198-01.** Preserve exact approved role tests/fault/serializable_predicate_fences.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6E1FD1FD514F10B26941-R198-01 (NotRun; verifies REQ-6E1FD1FD514F10B26941-R198-01).** RV198-APPROVAL: compare exact tests/fault/serializable_predicate_fences.contract.md membership and scope PREDICATE-FENCE0-VERIFY with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected owner-scoped implementation

PFV-01–05 exercise actual selected owner algorithm: half-open boundaries, absent point, empty and reversed ranges, old/new movement, non-key same key, metadata changes, whole-object, ABA, invalid history/metadata/markers, max frontier, independent simulated ordered write-skew and exhaustion after earlier hit. Separate independent finite-set oracle enumerates 525 small signed-domain endpoint pairs. Explicit grant settles after result; no real OCC or durable authority.

**REQ-6E1FD1FD514F10B26941-R237-01.** Preserve the exact approved scope, ownership and fail-closed selector.

**TEST-6E1FD1FD514F10B26941-R237-01 (NotRun contract register; verifies REQ-6E1FD1FD514F10B26941-R237-01).** Reproduce the actual scoped positive and negative observations listed above; record separately collected local evidence without production or hosted readiness claims.
