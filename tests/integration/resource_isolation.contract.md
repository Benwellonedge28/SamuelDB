---
document_id: "SDB-DOC-3B65660F5513822EBDB6"
title: "Contract: tests/integration/resource_isolation.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 15
package_revision: 195
status: "draft"
implementation_status: "not-started"
component: "tests/integration/resource_isolation.rs"
contract_level: 5
design_path: "tests/integration/resource_isolation.contract.md"
implementation_path: "tests/integration/resource_isolation.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3B65660F5513822EBDB6-R150-01","REQ-3B65660F5513822EBDB6-R150-02","REQ-3B65660F5513822EBDB6-R158-01","REQ-3B65660F5513822EBDB6-R160-01","REQ-3B65660F5513822EBDB6-R164-01","REQ-3B65660F5513822EBDB6-R167-01","REQ-3B65660F5513822EBDB6-R168-01","REQ-3B65660F5513822EBDB6-R170-01","REQ-3B65660F5513822EBDB6-R171-01","REQ-3B65660F5513822EBDB6-R172-01","REQ-3B65660F5513822EBDB6-R187-01","REQ-3B65660F5513822EBDB6-R190-01","REQ-3B65660F5513822EBDB6-R193-01","REQ-3B65660F5513822EBDB6-R194-01","REQ-3B65660F5513822EBDB6-R195-01"]
test_ids: ["TEST-3B65660F5513822EBDB6-440AC05233","TEST-3B65660F5513822EBDB6-E296A0FEDD","TEST-3B65660F5513822EBDB6-FB3ACCBF33","TEST-3B65660F5513822EBDB6-R150-01","TEST-3B65660F5513822EBDB6-R150-02","TEST-3B65660F5513822EBDB6-R158-01","TEST-3B65660F5513822EBDB6-R160-01","TEST-3B65660F5513822EBDB6-R164-01","TEST-3B65660F5513822EBDB6-R167-01","TEST-3B65660F5513822EBDB6-R168-01","TEST-3B65660F5513822EBDB6-R170-01","TEST-3B65660F5513822EBDB6-R171-01","TEST-3B65660F5513822EBDB6-R172-01","TEST-3B65660F5513822EBDB6-R187-01","TEST-3B65660F5513822EBDB6-R190-01","TEST-3B65660F5513822EBDB6-R193-01","TEST-3B65660F5513822EBDB6-R194-01","TEST-3B65660F5513822EBDB6-R195-01"]
referenced_requirement_ids: ["P049","P050","P099"]
prior_document_sha256: "d3797c32f6650577d45abe55e29aea0aec0e0387e87f68b11adc7c65b84e699e"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4fe467bb749755eec3c279c5bcfcf2a13311ac3f2d3eaff53a5e6e90eabf0a60"
paired_requirement_tests: [{"requirement":"REQ-3B65660F5513822EBDB6-R150-01","test":"TEST-3B65660F5513822EBDB6-R150-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R150-02","test":"TEST-3B65660F5513822EBDB6-R150-02","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R158-01","test":"TEST-3B65660F5513822EBDB6-R158-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R160-01","test":"TEST-3B65660F5513822EBDB6-R160-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R164-01","test":"TEST-3B65660F5513822EBDB6-R164-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R167-01","test":"TEST-3B65660F5513822EBDB6-R167-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R168-01","test":"TEST-3B65660F5513822EBDB6-R168-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R170-01","test":"TEST-3B65660F5513822EBDB6-R170-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R171-01","test":"TEST-3B65660F5513822EBDB6-R171-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R172-01","test":"TEST-3B65660F5513822EBDB6-R172-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R187-01","test":"TEST-3B65660F5513822EBDB6-R187-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R190-01","test":"TEST-3B65660F5513822EBDB6-R190-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R193-01","test":"TEST-3B65660F5513822EBDB6-R193-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R194-01","test":"TEST-3B65660F5513822EBDB6-R194-01","status":"NotRun"},{"requirement":"REQ-3B65660F5513822EBDB6-R195-01","test":"TEST-3B65660F5513822EBDB6-R195-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P049/P050 qualified isolated extension host and tenant resource accounting."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited G1-V retained-state verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Broader tenant abuse, extension isolation, physical allocator/RSS and other distinct selected branches. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["G1-V retained-state verification: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/resource_isolation.rs

**Proposed test source, design only.** Owner: testkit. [P049](../../docs/implementation/287-p049-untrusted-extension-isolation.md) · [P050](../../docs/implementation/288-p050-tenant-resource-abuse-controls.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Native workers and fan-in fixtures (R063)

Under an admitted bounded parent, reject a third worker with capacity two and no orphaned spawn. A canceled worker retains its charged private buffer during paused provider work; new worker refuses until actual cleanup. Resume and duplicate cleanup must return exactly once. Force required fan-in capacity 40+40+30 against grant 100, verify zero starts, then admit 110 and reverse completion order. Add a blocked shutdown worker and verify stale generation never publishes even after owner deadline. Test synthetic observations separately from runtime qualification.

## Spill merge overlap and exact result release (R064)

Model a merge pass while predecessors remain retained and force insufficient staged/candidate quota. Verify no early release or mutation of prior scratch inventory. Complete under adequate grant and compare canonical sorted result against memory reference at the same authorized cut. Inject late run loss with top k already buffered: no successful partial output or page. Force proof of actual disposal to release record and bytes exactly once; errant second release cannot add grant. Key/policy changes remain separately checked before output.

## Cache generation and waiter ownership (R078)

A starts fill, B joins same scoped artifact, then A cancels. With B still independently authorized producer can finish under engine-owned flight; A releases only its reply lease. If B also cancels, obsolete worker result cannot fill later generation. While old entry remains pinned charge its bytes plus new stage. Cross-tenant same key never joins.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M44-011](../../docs/implementation/414-r083-master-clause-contract-audit.md#m44-011), [M50-011](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-011).

Fixture with two isolated synthetic scopes each granted two work units: A reserves two and a third request refuses before scheduling; B still receives its separate admission where global headroom is independently proved. Cancel A during execution and require charge to remain until worker joins and all borrowed buffers return, then release once. No timing-based hidden-load claims or load sent to external targets.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M33-009](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m33-009).

Hold validated canonical transaction state while a deterministic allocator grants N and refuses N+1 in private preparation. Independently compare base data, durable outcome/receipt count and active scoped reservations across refusal. A grant exceeding N in a subsequent compatible control succeeds without carrying partial staging forward. Exclude postdecision transport failures from this no-mutation oracle.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Derive scope policy from deterministic per-fixture charge units, not allocator byte predictions. Use retained root pin P at frontier 1 and make next admission lack one required unit. Releasing writer's temporary charge without P cannot reclaim P; after P and descendants drain and independent pins are absent retry admits. Emit events for admission, ownership, final release and exact charge, negative no-op on duplicate release.

## Paired interface R089 · V09

[Integration rule V09](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v09) · [Counterpart](../../tests/security/tenant_isolation.contract.md).

V09 budget half paired with tests/security/tenant_isolation: with global pool 4 and explicit two-unit grants per scope, stage and retain A's 2-unit child and prove B can still reserve its own 2. A's attempted extra refusal occurs before task dispatch. After cancelling A, pinned child retains charge until released; control closes both and restores exact aggregate pool. Emit scoped mutable grant transitions and independent counters.

## Implementation acceptance R094-TESTS-05

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A05 condition: fixed global grant six, parent has four, child owns transferred two, and sibling requests two remaining. Interrupt parent at cancelled-before-child-join. Parent returns only its still-owned two after cleanup; child charge remains until drain, stale parent close does not double release. Emit claimant scopes, granted/refused statuses, units outstanding after each fence, and an independently summed final balance of six. Scope excludes host scheduling fairness guarantees.

## End-to-end schedule R100-V01-2

[Implementation schedule V01](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v01) · [Step 1](../../examples/embedded/src/main.contract.md#end-to-end-schedule-r100-v01-1) · [Step 3](../../tests/integration/database_lifecycle.contract.md#end-to-end-schedule-r100-v01-3). Documentary acceptance only; not executed.

V01 controlled fault: after reserving preparation but before root swap, refuse one required extra unit because retained P still owns charge. No publication, stale handle or frontier advance. Release only owned private work; if P is still live retain its charge. Positive second attempt after P and its children release may admit with same exact workload. Missing headroom-control observation leaves scenario incomplete, not pass. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V01 attach same-target resource-policy generation, independent starting capacity and operation-scoped reservation/retention/release event trace. One-short reservation while P live cannot change root; independently drain P then verify controlled retry and zero double refund. Missing child drain or ownership-transfer observer is Incomplete, not a leak verdict or a successful cleanup.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wait for samueldb-resource/src/admission.rs and samueldb-resource/src/accounting.rs to supply checked scoped grants and ownership transitions alongside fixture-determined charge units. Drive admission before staging, retain child observers after close, reconcile release as independent output for readiness review. Counter instrumentation must be test observation only; without matching scope/unit alphabet or drain proof the accounting claim is blocked even if requests return.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R100-V01-2: one-short G1-V reservation caused by retained pin P rightly refuses without frontier change. A reached earlier refund, over-admission or root switch is Fail; missing readiness of headroom/last-child release observer is Incomplete. Retain scoped fixed-unit ledger, release only actually owned reservations after drain, and rerun fresh pin/charge schedule at same limits instead of treating reduced workload as original case.

## Master clause reconciliation R119 M42-011

[Pinned master clause M42-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2850-L2850) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m42-011). Reviewed-partial; design only, runtime NotRun.

Hold a long-running old read pin through multiple qualified local publishes and reserve a fixed retained budget. A new writer which would overshoot must refuse before root switch, while old reader sees only pinned state. Cancellation of pin owner cannot refund resources while admitted child still borrows them; then successful final drain releases exactly once. Observe independently verified retained/current charges rather than time-based GC assumptions.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required G1-V for checked admission, temporary construction and capacity held by old pins through child drain. Independently account one-unit-short refusal before root swap, conclusive final release and separate fresh admission. Missing measured reserve/transfer/drain means Incomplete, not qualified volatile readiness. This path certifies no multi-tenant production resource isolation or distributed/physical quota behavior.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use admitted scope grants in samueldb-resource/src/admission.rs and committed charge rules in samueldb-resource/src/accounting.rs. Synthetic cost counters are an independent oracle, not permissions or a raw refund input. Missing ownership/child-drain confirmation blocks refund and qualification; ensure unsupported operations or over-budget refusal don't consume another scope's reserve or temporarily unlock denied authority to satisfy success assertions.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK12 deterministic headroom: fixed admitted charge units, retained pin P consumes capacity needed for one extra candidate unit. Undergrant blocks preparation or publication at the named resource gate with unchanged frontier and independent resident pin ownership. Close parent and last child before qualified retry, compare exact refund once. Retain grant/charge deltas and actual observation instead of inferring allocator byte use from host profile. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-007

**Decimal exponent metadata.**

- **Input and exact expected result:** G1-V Decimal E=10^45, values coefficient/exponent pairs (123,E−2),(12301,E−4). Same adjusted exponent E, compare digit streams 12300<12301 without materializing 10^E. Independent symbolic comparison record expects Less on exact qualified comparator while explicit full expansion exceeds fixture output grant.
- **Scope, failure and reviewer evidence:** Record pre/peak/post accounting heights and private scratch, canonical coefficient/exponent buffers and comparator work, not scale magnitude as actual memory. Exhausted render cannot erase valid compare or round. No resource/timing figures assumed. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L16: Cache generation and waiter ownership (R078) | Review section |
| Does not own | L86: Dependency and authority boundary R129 | Review section |
| Requirements | L20: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L10: literal candidate | Review context |
| Dependencies | L62: Build prerequisites and handoff R108 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L32: Implementation handoff R085 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/resource_isolation.rs | Review section |
| Concurrency | L1: Contract: tests/integration/resource_isolation.rs | Review section |
| Scalability | L10: literal candidate | Review context |
| Determinism | L14: literal candidate | Review context |
| Resource safety | L1: Contract: tests/integration/resource_isolation.rs | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L68: Failure decisions R116 | Review section |
| Recovery | L68: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L80: Release qualification relevance R122 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/resource_isolation.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L1: Contract: tests/integration/resource_isolation.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-3B65660F5513822EBDB6-440AC05233 | 5 | evidence_group |
| TEST-3B65660F5513822EBDB6-E296A0FEDD | 56 | evidence_group |
| TEST-3B65660F5513822EBDB6-FB3ACCBF33 | 92 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Testkit supplies isolated finite parent/child grants, admitted worker/reader handles, scoped accounting observations and deterministic pause/release events. Resource owns grant facts; MVCC owner pins immutable root; transaction controls publication.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [403-r062-native-concurrent-writer-profile.md](../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [retention.contract.md](../../crates/samueldb-mvcc/src/retention.contract.md) · [404-r063-native-worker-lifecycle-and-reduction.md](../../docs/implementation/404-r063-native-worker-lifecycle-and-reduction.md) · [405-r064-protected-parallel-sort-spill.md](../../docs/implementation/405-r064-protected-parallel-sort-spill.md).

### Normative behaviour and paired verification

**REQ-3B65660F5513822EBDB6-R150-01.** MUST prove retained root bytes remain charged through last actual pin and cleanup, not simply newest publication or cancel flag. Rejected successor grant must preserve root and writer outcome. A stale release cannot refund another generation.

**TEST-3B65660F5513822EBDB6-R150-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R150-01).** Pin R0 on root A with retained charge 4. Root B requires 4 and scratch 2; parent capacity 9 denies simultaneous required 10, existing A and R0 intact. Release actual last R0 when allowed by current root lifecycle; no synthetic free while A remains live. Separately admit under capacity 10, publish B, retain A charge while old reader pinned; duplicate stale cleanup refunds A only after proven final pin.

**REQ-3B65660F5513822EBDB6-R150-02.** MUST keep bounded native worker and spill fan-in optional profiles separate, reserve aggregate work/data before starting all-or-none fan-in, and preserve pending provider ownership under cancel until actual drain. Unavailable grant or late failed run cannot yield falsely complete output.

**TEST-3B65660F5513822EBDB6-R150-02 (NotRun; verifies REQ-3B65660F5513822EBDB6-R150-02).** Qualified worker lane cap 2 accepts two and rejects third with no orphaned spawn. Pause worker with charged private buffer, cancel, third still refused until actual cleanup. Qualified spill fan-in 40+40+30 against 100 refuses with zero starts; grant 110 allows, reverse completion and compare canonical result; late missing run prevents complete page.

### Applicability and open decisions

Fixture does not implement provider allocation, scheduler or storage migration; no production data or durability inference. Reference arithmetic only separate from compiled engine.

**Open before D4:** Actual pin lifetimes and allocation instrumentation, qualified worker/spill profiles and host evidence open; all acceptance NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### Measured charge and child lifetime
The R150 conceptual cost fixture is a logical accounting oracle, not evidence of actual allocation bytes. Observe requested allocation capacity separately from actual safely observable capacity; if excess is not grantable, dispose of private allocation before refund. Do not claim an allocator-transient ceiling that the platform cannot qualify. For counted immutable roots, include independent in-flight child read borrows as well as reader pins; last parent End alone does not imply last physical owner. Keep the actual current root charge until replacement or retirement.

Controlling design references: [memory.contract.md](../../crates/samueldb-platform/src/memory.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [snapshot.contract.md](../../crates/samueldb-storage-memory/src/snapshot.contract.md).

**REQ-3B65660F5513822EBDB6-R158-01.** The resource harness MUST measure observed retained capacity and actual last dependent drain before crediting ownership release.

**TEST-3B65660F5513822EBDB6-R158-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R158-01).** NotRun: request a private successor buffer capacity four, observe capacity exceeding admitted logical grant, require disposal before refund and unchanged root. In separate case hold read child on A across B publication, End parent, verify A charge retained until child actually drains; measure final exact refund once.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Eventual ledger retention preflight and measured capacity, no silent pruning. Use original resource custody and provider retention evidence; graceful undergrant refusal before reservation. This is a distinct planned mode3 verification branch using existing named source target and actual public adapter; existing G1-V and mode2 observations remain independently scoped.

Controlling design references: [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-3B65660F5513822EBDB6-R160-01.** ID1 resource fixture MUST account only actual held metadata and verify prior outstanding allocation retention under a refused successor grant.

**TEST-3B65660F5513822EBDB6-R160-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R160-01).** NotRun: H2 ledger entry retained, undergrant for new entry; no reservation append/issue, H2 unchanged. Free transient descriptor scratch only, retained evidence remains.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope: proposed G1-V typed native reference-only read qualification, no actual engine evidence. Legacy SQL0/SDL0 and non-reference providers remain separate. No new target, file, dependency, or default feature.

Controlling design references: [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [100-sql0-goldens-and-conformance.md](../../docs/implementation/100-sql0-goldens-and-conformance.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-3B65660F5513822EBDB6-R164-01.** MUST require complete bounded reference output and charge scan/predicate/projection/result grants before corresponding work. Abort before publication on exhaustion or cancellation; release transient allocations without granting more resources.

**TEST-3B65660F5513822EBDB6-R164-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R164-01).** NotRun: Allow traversal to see two matches but configure grant insufficient for their complete result. Return bounded failure with no one-row success, no provider fallback, and no retained transient leases/resources.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Use already declared resource_isolation target separately invoked for Q0. Test resource inventory of exact original retained ticket, staged bytes and metadata, outstanding scan child, owner attempt slot, and recipient custody using sanctioned independent readback. Before transfer refusal cleanup retained until proved, never double disposer. After transfer source charge not refunded until receiver release. Test observer reads counts/dispositions but never creates or impersonates tickets.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-3B65660F5513822EBDB6-R167-01.** MUST independently prove exact resource conservation across refusal, pending drain, accepted transfer and recipient disposal.

**TEST-3B65660F5513822EBDB6-R167-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R167-01).** Proposed NotRun: reserve exact ticket T and close child; run scope-loss-before-transfer variant with withheld drain readback and observe T still charged until one actual disposal. Transfer-first variant leaves T with destination after source close, one recipient refund and zero source refund.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Prospective SQL0-Q0 / sql0-q0 only, distinct opt-in adapter over the existing qualified Q0 borrowed read. No change to earlier SQL0 vectors or native Q0 scope, no independent source/transaction/provider authority, activation or runtime result. Observe separately charged parser/binder input/temporary state and Q0 attempt-owned cursor and exact result ticket using sanctioned test-only metadata. Refusal before dispatch releases only frontend-owned work; threshold exhaustion or cancellation after dispatch retains actual owner obligations and cannot publish a prefix. Successful transfer attaches original charge to recipient; later frontend disposal cannot reclaim that charge. No testkit runtime dependency or new target.

Controlling design references: [100-sql0-goldens-and-conformance.md](../../docs/implementation/100-sql0-goldens-and-conformance.md) · [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-3B65660F5513822EBDB6-R168-01.** MUST record distinct resource effects before and after dispatch and prove original ticket released once by its actual owner.

**TEST-3B65660F5513822EBDB6-R168-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R168-01).** Proposed NotRun: malformed suffix consumes parser quota only; exact bind passes but result grant is one measured unit short in variant, yielding no batch. Transfer-first positive control leaves result charge with receiver until its single disposal.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed SQL-J1-local / sqlj1-local reference candidate only. Preserve legacy SQL-J1 and original J/JN case IDs, SQL0-Q0, SDL-Q0 and one-relation Q0 graph and semantics. No runtime/source or fixture execution evidence; no new target or dependency. If independently selected existing resource fixture target qualifies this cell, independently observe left scan/grant, each sequential right child/disposal and joined private result envelope/account. Each visited pair consumes actual budget even if no result matches. Missing or pending drain of either role blocks transfer; an unrelated close cannot offset reserved work or refund ticket. No undo of transferred result on later fence; receiver refunds it once. Observe sanctioned owner events outside lock only.

Controlling design references: [104-sqlj1-goldens-and-qualification.md](../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [102-sqlj1-join-execution-and-order.md](../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-3B65660F5513822EBDB6-R170-01.** MUST require completed exact per-role scoped drain and one funded final transfer; never use one role disposal as evidence for another.

**TEST-3B65660F5513822EBDB6-R170-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R170-01).** Proposed NotRun: positive two-role nested scan match then two variants with pending right drain and pending left drain, each with no output and actual outstanding charge retained. In transfer-first control old close does not refund recipient ticket.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed typed G1-V-AGG0 / agg0-global only, one already authorized immutable volatile relation and existing owner read/transfer boundary. No syntax, WHERE, grouping, sort, DISTINCT, index, alternate plan, spill or parallel reduction. Preserve existing Q0, SQL/SDL/join, earlier formats and profile qualification; no new target, runtime enablement or actual qualified fixture. Record actual source advance, exact numeric accumulator growth and per-slot retained result metadata/grant separately. Each repeated reducer slot consumes its declared work/output accounting with no implicit dedup or emitted prefix. Cancel/resource refusal before gate retains no public result and release only actually owned state after proved drain; success hands original exact charge to receiver, no source refund on later close. Sanctioned owner observer only; existing fixture target must be independently qualified.

Controlling design references: [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [aggregation.contract.md](../../crates/samueldb-query/src/execution/aggregation.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-3B65660F5513822EBDB6-R171-01.** MUST distinguish bounded traversal/accumulator/result grants and prove exactly-once disposal independently of compact final output.

**TEST-3B65660F5513822EBDB6-R171-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R171-01).** Proposed NotRun: allow first wide accumulator update then deny checked growth or per-occurrence output metadata on duplicate SUM. Return resource refusal/no row; pending close stays charged. Exact-grant successful control transfers once and refunds only on actual receiver disposal.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed local typed GROUP0 / agg0-grouped only; one authorized original immutable G1-V relation and one exact nullable BigInteger grouping key. No SQL/SDL text, WHERE, HAVING, caller ORDER/sort, alternate comparator, parallelism, index, spill, or more than one grouping key. Key ordering is intrinsic output semantics, not an admitted sort operation. Preserve agg0-global, Q0 and other earlier profiles; no new target/format or actual evidence. Observe actual exact new group admission, group map/comparison, nullable and wide accumulators and each retained reducer occurrence as separate already-approved resource charges; no cardinality cap substitute, per-group flush or spill fallback. On failure keep exact outstanding attempt/cursor/buffer ownership until drain; no volume-derived claim that complete result transferred. On success only receiver disposes original charge, not caller close.

Controlling design references: [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [aggregation.contract.md](../../crates/samueldb-query/src/execution/aggregation.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-3B65660F5513822EBDB6-R172-01.** MUST refuse whole grouped result when late group/key/accumulator or output slot charge is unavailable, while preserving exact pending drain ownership.

**TEST-3B65660F5513822EBDB6-R172-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R172-01).** Proposed NotRun: admit earlier negative and NULL groups, withhold comparison/retained slot grant for later +2^128 key or final duplicate SUM metadata in separate trials. No prefix; cleanup once after drain. Exact grant control observes only one complete transfer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

Keep Q0-ORDER1 candidate fixtures separate from existing resource assertions. Trace staged row and key allocations, two permutation buffers when N>=2, checked merge work, projection output reserve, actual release and gate result independently. Include empty and singleton cases, large Integer limbs and late comparison grants. Do not compare byte budget only with the final result size; control runs must use original same-cut source.

Controlling design references: [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md).

**REQ-3B65660F5513822EBDB6-R187-01.** Acceptance MUST distinguish underfunded stage, comparison, index or output backing from successful ordered completion.

**TEST-3B65660F5513822EBDB6-R187-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R187-01).** O-18: fund golden fixture through final merge but withhold output materialization capacity; no prefix, cleanup exact. Repeat with full grant and observe one complete transfer.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

Add independently controlled proposed ordered-cell capacity cases to existing resource-isolation acceptance. Record original entitlement, actual observed capacities, private excess, child scope, pass starts, output transfer and release. Fixtures may inject synthetic measured capacity decisions via authorized test control without claiming actual allocator behavior; in later real qualification require actual owner allocation evidence. No source inspection before the applicable grants.

Controlling design references: [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [memory.contract.md](../../crates/samueldb-platform/src/memory.contract.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md).

**REQ-3B65660F5513822EBDB6-R190-01.** Acceptance MUST distinguish documentary or synthetic capacity-refusal controls from actual selected allocator measurements and cleanup.

**TEST-3B65660F5513822EBDB6-R190-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R190-01).** O-39–O-48: measure exact observations per case; a deeply copied child and excessive second permutation buffer must not be credited from a mere expected trace.


## Revision 193 — Remaining source-companion contract reconciliation

Use separately reserved tenant and extension budgets, track actual custody independently of terminal status. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [287-p049-untrusted-extension-isolation.md](../../docs/implementation/287-p049-untrusted-extension-isolation.md) · [288-p050-tenant-resource-abuse-controls.md](../../docs/implementation/288-p050-tenant-resource-abuse-controls.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [tenant_isolation.contract.md](../security/tenant_isolation.contract.md).

**REQ-3B65660F5513822EBDB6-R193-01.** Tenant A MUST NOT consume tenant B grant or keep execution/result custody after cancellation cleanup.

**TEST-3B65660F5513822EBDB6-R193-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R193-01).** Two synthetic scopes grant A 2 work units and B 4; A exhausts 2 and attempts 3rd, refusal without B budget change. Cancel isolated extension request after private allocation, compare exact refund on confirmed disposal, no result. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P049/P050 qualified isolated extension host and tenant resource accounting..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Only LV7/R158 measured logical resource test under g1-v is credited here. Preserve separate Q0/AGG0/GROUP0/Q0-ORDER1 test amendments; not an unrestricted tenant/extension isolation or provider/RSS certification. Record held entitlement, measured retained custody and actual disposal independently, with no charge extrapolation from requested capacity. Existing package target is samueldb-example-embedded, explicit integration name resource_isolation, manifest-relative ../../tests/integration/resource_isolation.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md).

**REQ-3B65660F5513822EBDB6-R194-01.** The measured logical resource fixture MUST account for privately overallocated backing and retained pinned roots until the last proven owner relinquishes custody.

**TEST-3B65660F5513822EBDB6-R194-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R194-01).** NotRun: grant measured successor entitlement 4; observe actual capacity greater than 4, require disposal of unadmitted backing before original entitlement refund once, frontier unchanged. Hold read child on root A during B publication; ending parent cannot refund A until actual last child release. Independent charge ledger and root identity before/after, exact one disposal/refund. Negative missing observer gives incomplete, not pass.

**Design handoff disposition:** D4 scoped documentary handoff for inherited G1-V retained-state verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Broader tenant abuse, extension isolation, physical allocator/RSS and other distinct selected branches. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/resource_isolation.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): G1-V retained-state verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3B65660F5513822EBDB6-R195-01.** Preserve the approved role boundary for G1-V retained-state verification; do not use its documented handoff to widen the component or assert execution.

**TEST-3B65660F5513822EBDB6-R195-01 (NotRun; verifies REQ-3B65660F5513822EBDB6-R195-01).** RV195-APPROVAL-resource_isolation.contract.md: verify this exact role against Rev194 scope membership G1-V retained-state verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
