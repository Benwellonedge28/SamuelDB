---
document_id: "SDB-DOC-003FF73F6F083160300F"
title: "Contract: tests/integration/transaction_boundaries.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 242
status: "draft"
implementation_status: "not-started"
component: "tests/integration/transaction_boundaries.rs"
contract_level: 5
design_path: "tests/integration/transaction_boundaries.contract.md"
implementation_path: "tests/integration/transaction_boundaries.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-003FF73F6F083160300F-R150-01","REQ-003FF73F6F083160300F-R150-02","REQ-003FF73F6F083160300F-R160-01","REQ-003FF73F6F083160300F-R193-01","REQ-003FF73F6F083160300F-R194-01","REQ-003FF73F6F083160300F-R195-01","REQ-003FF73F6F083160300F-R238-01","REQ-003FF73F6F083160300F-R242-01"]
test_ids: ["TEST-003FF73F6F083160300F-440AC05233","TEST-003FF73F6F083160300F-CCFBFB2E27","TEST-003FF73F6F083160300F-22E2D81215","TEST-003FF73F6F083160300F-R150-01","TEST-003FF73F6F083160300F-R150-02","TEST-003FF73F6F083160300F-R160-01","TEST-003FF73F6F083160300F-R193-01","TEST-003FF73F6F083160300F-R194-01","TEST-003FF73F6F083160300F-R195-01","TEST-003FF73F6F083160300F-R238-01","TEST-003FF73F6F083160300F-R242-01"]
referenced_requirement_ids: ["P024","P025","P031","P099"]
prior_document_sha256: "692599b8e2cf7af8d14d2d169d36730427bead07a21bb4a3201ade82ec17b3ad"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4fad130e5881d1a1110d5053df3c09bd34070e2a73edd93b39e168e2b049e88d"
paired_requirement_tests: [{"requirement":"REQ-003FF73F6F083160300F-R150-01","test":"TEST-003FF73F6F083160300F-R150-01","status":"NotRun"},{"requirement":"REQ-003FF73F6F083160300F-R150-02","test":"TEST-003FF73F6F083160300F-R150-02","status":"NotRun"},{"requirement":"REQ-003FF73F6F083160300F-R160-01","test":"TEST-003FF73F6F083160300F-R160-01","status":"NotRun"},{"requirement":"REQ-003FF73F6F083160300F-R193-01","test":"TEST-003FF73F6F083160300F-R193-01","status":"NotRun"},{"requirement":"REQ-003FF73F6F083160300F-R194-01","test":"TEST-003FF73F6F083160300F-R194-01","status":"NotRun"},{"requirement":"REQ-003FF73F6F083160300F-R195-01","test":"TEST-003FF73F6F083160300F-R195-01","status":"NotRun"},{"requirement":"REQ-003FF73F6F083160300F-R238-01","test":"TEST-003FF73F6F083160300F-R238-01","status":"NotRun"},{"requirement":"REQ-003FF73F6F083160300F-R242-01","test":"TEST-003FF73F6F083160300F-R242-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P024/P025/P031 savepoint, deadlock and conditional-batch profiles."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited D1C-ID1 allocation and original-resolution verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: P024/P025/P031 broader transaction semantics and unrelated profile combinations. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["D1C-ID1 allocation and original-resolution verification: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/transaction_boundaries.rs

**Proposed test source, design only.** Owner: testkit. [P024](../../docs/implementation/271-p024-savepoint-resource-release.md) · [P025](../../docs/implementation/272-p025-deadlock-victim-decisions.md) · [P031](../../docs/implementation/278-p031-kv-conditional-batch.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## LOCAL-OCC1 bounded queue, recovery and reader boundaries (R062)

Use deterministic native scheduling barriers, not sleep. Queue A,B,C in authority order at capacity 3, reject D without ticket, cancel B, validate A then C at updated cut. During uncertainty in A, show no C terminal or new ordinary current read. Preserve an authorized old immutable reader at original cut; disabled/mismatched profile never falls back from requested concurrent mode. Reopen to A proven once, revalidate C dependencies or refuse. Keep admission, logical result and durable evidence distinct and check final accounting exactly once.

## Fenced shared-to-exclusive lock conversion (R076)

Cancel wait nonce 7 and start nonce 8 on identical root/resource. Delayed grant, abort hint or deadline for 7 changes nothing in 8 and cannot release root's shared hold. Mixed prepared/decision-pending blocker is not an eligible victim.

## Comparable adaptive trials and bounded decisions (R079)

Use cold baseline versus warm treatment: refuse the benchmark comparison despite speedup. Repeat with matched cohorts and one treatment timeout; do not remove timeout from the denominator. Change dependency after approved trial: owner rejects promotion and retains ordinary behavior.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M42-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m42-001), [M42-006](../../docs/implementation/414-r083-master-clause-contract-audit.md#m42-006), [M50-005](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-005).

Run the LOCK-VICTIM1 fixture through an admitted local lock provider and compare to a separate enumerator of wait edges and canonical victim order. At equal priority choose admission 10 over 9 only when both current edges still close the cycle; remove an edge immediately before the decision and require no victim. A definitive abort precedes the typed retryable deadlock result. Prepared participants and unqualified lock providers are excluded and never create a successful deadlock verdict.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M32-008](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m32-008).

Enumerate two holders and two pending conversion requests with generation-stamped edges; one stale edge must not participate in a current deadlock proof. Model the atomic boundary of confirming abort before releasing a selected victim. No eligible victim or unsupported provider yields scoped inability to decide, not resource release. Preserve separate assumptions and guards for fairness-based progress claims.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use the D1C trace H with existing V6 price 12.3; write overlay explicit Null while an outside pin still reads 12.3. Cancel before proven decision and assert no data advance without assuming durable Abort. Separate F with verified aborted terminal must stay resolvable at unchanged logical frontier. Emit overlay, published cut and terminal proof category.

## Paired interface R091 · L11

[Integration rule L11](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l11) · [Counterpart](../../tests/integration/database_lifecycle.contract.md).

L11 owner half: control races cancellation after coherent root switch, producing known CommittedVolatile with k=1 while earlier pinned reader keeps old view. Cancellation-first variant publishes no k. No closing handle can turn completed volatile publication into abort or durability. Emit read cuts, terminal category and zero durable receipts.

## Implementation acceptance R096-TESTS-23

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C23 fixture: qualified D1C typed Step H stages replacing price 12.3 with explicit Null; reader at existing cut still sees 12.3. Interrupt before decision proof, discard private overlay only; no authoritative typed abort claim unless proven separately. Positive admitted replacement scope tests Null distinct from missing row. Emit overlay result, visibility cut and decision evidence class.

## End-to-end schedule R101-V03-3

[Implementation schedule V03](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v03) · [Step 1](../../examples/transactions/src/main.contract.md#end-to-end-schedule-r101-v03-1) · [Step 2](../../tests/fault/serializable_predicate_fences.contract.md#end-to-end-schedule-r101-v03-2). Documentary acceptance only; not executed.

V03 independent observable: after both attempted decisions exactly one row remains enabled and no second durable/volatile commit for stale B; pre-existing admitted old read sees two. Record observed current predicate, stale refusal or explicit abstention, effect count and grant release separately. This exact-control fixture does not grant multiwriter support to first-build G1-V. NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R101-V03-3 sign-off compare same LOCAL-OCC1 target and immutable history projection with old reader count 2, current count 1, A decision and refused/abstained B. Verified fail-closed result requires old predicate before A decision and B validation or fresh observation after it. Missing gate ordering or charged-stage release trace gives Incomplete, not inferred serializable completion.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require owner admission/state from samueldb-transaction/src/state.rs and current authority at samueldb-transaction/src/commit.rs before wiring volatile publication, separately qualified durability or optional LOCAL-OCC1 scenarios. Freeze named independent old/new roots and expected hook order before selecting which profile to exercise. Transaction release evidence consumes private stage, switch, external result and drain separately; absent hook/provider blocks that profile and does not turn known volatile into durable proof.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R101-V03-3: after stale B validation exactly one eligible disabling effect stands; matching old pinned reader still sees two. A reached second stale decision or rewritten A disposition is Fail; missing B validation, current predicate or drain witness is Incomplete, unsupported isolation profile separate. Preserve immutable result/order oracle and release only B-owned draft, rerun fresh manually controlled same-cut schedule.

## Master clause reconciliation R118 M42-006

[Pinned master clause M42-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2845-L2845) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m42-006). Reviewed-partial; design only, runtime NotRun.

Stage separately admitted LOCK-VICTIM1 cycle with T1 ordinal 9, T2 ordinal 10, equal priority, and exact generation-bound wait identities. A valid cycle can definitively abort T2 once; remove one edge then recreate same endpoints under a new nonce before arbitration and require old proof to take no action. Prepared/decided ineligible control preserves locks, and outside observers receive no fixture edge identities from other scopes.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Split release demand by scoped operation/outcome. Required G1-V owner evidence covers no mixed root, volatile decision and real cancel boundary, but savepoint/extended lock, durable terminal and scoped replay branches require separately admitted modes. Missing corresponding hook leaves that branch unqualified without weakening exact older proof; no assertion of global ACID from one local boundary.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use sanctioned typed transition/commit outcome through samueldb-transaction/src/state.rs and samueldb-transaction/src/commit.rs; fixture cancellation time can be controlled without mutating outcome state or fake durable classification. Verify independently observed before/after expected fence through scoped public calls. Absent eligible isolation/profile evidence refuses that branch, and missing event leaves Incomplete without changing known decision.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR27 fixture: G1-V stage k=1, before versus after coherent root switch cancel under independently reached gate. Expected old view/no new outcome versus known CommittedVolatile at exactly next frontier; old snapshot unchanged. Hold child lease through owner drain then count release once. Retain named cancellation/barrier event ordering and zero durable-receipt evidence, isolate optional durable profiles. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L86: Dependency and authority boundary R130 | Review section |
| Does not own | L86: Dependency and authority boundary R130 | Review section |
| Requirements | L20: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L10: literal candidate | Review context |
| Dependencies | L62: Build prerequisites and handoff R111 | Review section |
| Data model | L24: literal candidate | Review context |
| Interfaces | L32: Implementation handoff R085 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/transaction_boundaries.rs | Review section |
| Concurrency | L12: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L3: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L68: Failure decisions R116 | Review section |
| Recovery | L8: LOCAL-OCC1 bounded queue, recovery and reader boundaries (R062) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L12: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/transaction_boundaries.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L20: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-003FF73F6F083160300F-440AC05233 | 5 | evidence_group |
| TEST-003FF73F6F083160300F-CCFBFB2E27 | 56 | evidence_group |
| TEST-003FF73F6F083160300F-22E2D81215 | 92 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Test fixture independently exercises base versus separately qualified P024/P025/P031 and LOCAL-OCC1; records resource grants, scope/nonce, logical stage and authoritative terminal proof. Never activate an unsupported boundary to make a fixture pass.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [403-r062-native-concurrent-writer-profile.md](../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [271-p024-savepoint-resource-release.md](../../docs/implementation/271-p024-savepoint-resource-release.md) · [272-p025-deadlock-victim-decisions.md](../../docs/implementation/272-p025-deadlock-victim-decisions.md) · [278-p031-kv-conditional-batch.md](../../docs/implementation/278-p031-kv-conditional-batch.md).

### Normative behaviour and paired verification

**REQ-003FF73F6F083160300F-R150-01.** MUST refuse unsupported savepoint/conditional/deadlock-wait semantics at baseline entry before effects. In qualified P024, rollback-to-savepoint may free only post-savepoint owned resources and preserve required original observed dependencies and earlier valid staged effects.

**TEST-003FF73F6F083160300F-R150-01 (NotRun; verifies REQ-003FF73F6F083160300F-R150-01).** In G1-V perform staged Put then request savepoint: Unsupported, previous stage unchanged. In qualified P024 stage A before marker, B after marker, hold earlier read dependency; rollback B then repeat cleanup. A and original dependency remain, B hidden and refunded once; no published root.

**REQ-003FF73F6F083160300F-R150-02.** MUST verify optional queue and lock generation fencing independently from transaction outcome. Canceling a queued ticket or lock conversion cannot release another holder; when terminal/barrier ambiguous retain original resolve and prevent ordinary new-current reads/decisions as profile requires.

**TEST-003FF73F6F083160300F-R150-02 (NotRun; verifies REQ-003FF73F6F083160300F-R150-02).** LOCAL-OCC1 queue capacity 3: A,B,C admitted, D refused without ticket; cancel B, pause A uncertainty, assert C cannot decide and current reader refused while old authorized pinned reader valid. Resolve A exactly once and revalidate C. P025/P076 separate conversion nonce 7 canceled, nonce 8 alive: delayed grant/deadline for 7 cannot mutate 8 or release retained shared hold.

### Applicability and open decisions

Test harness neither owns lock victims, savepoint operation nor durable retry. The optional profiles require separate activation and exact provider evidence.

**Open before D4:** Actual concurrent coordinator/resource evidence and qualified durable terminal resolution remain NotRun, optional code/lease representation not decided here.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 original key scope, frozen create D1C.1 digest, reserve-only same key and full terminal proof. Resolve same key with exact matching digest under current scope, conflict on changed digest, never retry under new identity implicitly. This is a distinct planned mode3 verification branch using existing named source target and actual public adapter; existing G1-V and mode2 observations remain independently scoped.

Controlling design references: [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-003FF73F6F083160300F-R160-01.** ID1 boundary fixture MUST retain original reservation despite failed create/restart and distinguish NotAdmitted, UnknownOutcome and proven terminal disposition.

**TEST-003FF73F6F083160300F-R160-01 (NotRun; verifies REQ-003FF73F6F083160300F-R160-01).** NotRun: before submission fail validation, no ID issue. After reserve-only recover matching request unknown; changed digest conflicts and foreign key denied. New explicit distinct operation alone can propose ID3.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Separate savepoint custody, victim selection and conditional batch semantics; verify each owner decision. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [271-p024-savepoint-resource-release.md](../../docs/implementation/271-p024-savepoint-resource-release.md) · [272-p025-deadlock-victim-decisions.md](../../docs/implementation/272-p025-deadlock-victim-decisions.md) · [278-p031-kv-conditional-batch.md](../../docs/implementation/278-p031-kv-conditional-batch.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md).

**REQ-003FF73F6F083160300F-R193-01.** Rollback to savepoint MUST release only that savepoint's owned resources, and false condition MUST not partly apply batch.

**TEST-003FF73F6F083160300F-R193-01 (NotRun; verifies REQ-003FF73F6F083160300F-R193-01).** Parent retains resource A, child acquires B then rollback; A still live and B disposed once. Conditional batch two conditions, second false: zero writes. Deadlock victim control compare selected deterministic decision only when scope specifies exact rule. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P024/P025/P031 savepoint, deadlock and conditional-batch profiles..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Select only mode3 d1c-id1 target using root R161 exact graph and encoding owner digest. This branch is durable identity allocation and original request resolution only, not the older broad savepoint/deadlock/conditional-batch contract. Admission, ID issue, original receipt and external delivery are different observations. Existing package target is samueldb-example-embedded, explicit integration name transaction_boundaries, manifest-relative ../../tests/integration/transaction_boundaries.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [355-r052-durable-implementation-handoff.md](../../docs/implementation/355-r052-durable-implementation-handoff.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [catalog.contract.md](../../crates/samueldb-catalog/src/catalog.contract.md).

**REQ-003FF73F6F083160300F-R194-01.** One exact admitted operation identity MUST be bound to its original reservation and resolution, with no ID issue before admission and no reservation reuse.

**TEST-003FF73F6F083160300F-R194-01 (NotRun; verifies REQ-003FF73F6F083160300F-R194-01).** NotRun: validation refusal before submission leaves H1, F0, E0, no ID issued. Reserve original K with ID2 then interrupt and recover H2/F0/E0, unknown original terminal; matching Resolve K remains that exact original, changed digest conflicts, foreign key denies. Only a separate authorized new operation can propose ID3. Independent ledger entries, original request identity and absence of duplicate effects form oracle.

**Design handoff disposition:** D4 scoped documentary handoff for inherited D1C-ID1 allocation and original-resolution verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: P024/P025/P031 broader transaction semantics and unrelated profile combinations. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/transaction_boundaries.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): D1C-ID1 allocation and original-resolution verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-003FF73F6F083160300F-R195-01.** Preserve the approved role boundary for D1C-ID1 allocation and original-resolution verification; do not use its documented handoff to widen the component or assert execution.

**TEST-003FF73F6F083160300F-R195-01 (NotRun; verifies REQ-003FF73F6F083160300F-R195-01).** RV195-APPROVAL-transaction_boundaries.contract.md: verify this exact role against Rev194 scope membership D1C-ID1 allocation and original-resolution verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 238 — Proposed private D1C verification fixture (pending grouped approval)

Proposed pending grouped owner approval: actual private native mode3 original allocation fixture. Fresh qualified native genesis with retained actual owner physical receipt (no existing recovered root), wrong digest Stage refused leaving exact Doc67 header, correct private Stage and Reserve writes exact golden reservation ID2, no terminal or public Resolve. Drop original private scope, independent read-only reopened native bytes, exact owner ReplayState observes scanned original ReserveOnly; matched original remains unknown, changed digest Conflict, foreign Store denied, same key cannot propose allocation; distinct original key may propose ID3 only. Testkit compares full expected independent H/F/E, allocation original and required prefix, missing reservation despite identical logical empty state fails. Actual reopened recovery rejects unknown terminal; CURRENT.A and original reservation remain, no writer readiness, public receipt, reuse, recovery activation or process crash claim.

**REQ-003FF73F6F083160300F-R238-01.** Preserve the exact scoped independent fixture and withheld public authority; no approval follows from tested draft.

**TEST-003FF73F6F083160300F-R238-01 (NotRun contractual register; verifies REQ-003FF73F6F083160300F-R238-01).** Reproduce the named selected actual owner/private observations and independent negative cases; separately record local draft tests. No production or hosted readiness follows.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 242 — Independent actual current Security owner identity control

**REQ-003FF73F6F083160300F-R242-01.** Append a test-only module to the existing selected D1C fixture host. Use two actual Core Registry roots and same shared ledger, exact equal inert provider/store/scope/principal labels and independent existing DurablePolicy owners. The original current principal is bound under each actual Core OpenPermit; inside an actual current DurableAttempt, check Get/object positive only at owning current root, wrong object and Scan denied; independently admitted same-ledger grant and foreign same-label principal denied. Revoke the owning original policy during a still-borrowed current authorization and require both revalidate and fresh authorization Denied. EnginePort test owner uses inert synthetic opening proof and returns Refused, never a row/receipt/provider verification. Complete both original fixture closures. Existing physical reserve/recovery test remains unchanged. This is current identity qualification only, not historical authority; no new registered target/edge.

**TEST-003FF73F6F083160300F-R242-01 (NotRun documentary obligation; verifies REQ-003FF73F6F083160300F-R242-01).** Run selected transaction_boundaries existing physical fixture and new independent root/current-policy test, strict Clippy; no historical source lookup/result.

Earlier contract body preserved. Actual local verification evidence is separate; historical integration and production qualifications remain held.
