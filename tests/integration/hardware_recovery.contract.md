---
document_id: "SDB-DOC-D852749778FBF5B5A3A2"
title: "Contract: tests/integration/hardware_recovery.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "tests/integration/hardware_recovery.rs"
contract_level: 5
design_path: "tests/integration/hardware_recovery.contract.md"
implementation_path: "tests/integration/hardware_recovery.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D852749778FBF5B5A3A2-R154-01","REQ-D852749778FBF5B5A3A2-R154-02"]
test_ids: ["TEST-D852749778FBF5B5A3A2-440AC05233","TEST-D852749778FBF5B5A3A2-E2D51FA9E8","TEST-D852749778FBF5B5A3A2-9F9797D6C9","TEST-D852749778FBF5B5A3A2-R154-01","TEST-D852749778FBF5B5A3A2-R154-02"]
referenced_requirement_ids: ["P010","P019","P020","P099"]
prior_document_sha256: "583782b7fb9455d1a6a8aa523bb0b6ce42379a45d1bc4945b62ef5e63ced3ed5"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6ecd291bdcd9cf1dc2f145604d50ff696044957cd85cf2fdcad02d7993294bf4"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D852749778FBF5B5A3A2-9F9797D6C9"],"verification":["TEST-D852749778FBF5B5A3A2-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-D852749778FBF5B5A3A2-R154-01","test":"TEST-D852749778FBF5B5A3A2-R154-01","status":"NotRun"},{"requirement":"REQ-D852749778FBF5B5A3A2-R154-02","test":"TEST-D852749778FBF5B5A3A2-R154-02","status":"NotRun"}]
---

# Contract: tests/integration/hardware_recovery.rs

**Proposed test source, design only.** Owner: testkit. [P010](../../docs/implementation/268-p010-precision-hardware-parity.md) · [P019](../../docs/implementation/269-p019-wall-clock-restore-targeting.md) · [P020](../../docs/implementation/270-p020-recovery-slo-measurement.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent boundary fixtures (R080)

Fault at monotonic t=110 after acknowledgments at 101,104,108, losing only the middle one: report one loss and elapsed RPO 6. A successful read at t=112 with no qualifying write does not establish RTO; absent ledger yields Unmeasurable, not success.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-025](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-025).

Hold canonical snapshot and fault schedule constant under two separately qualified hardware/OS provider profiles. Compare logical values and declared durability evidence only where both implement the exact contract. Inject a provider without verified barrier support and refuse durable admission; core must not choose persistence based on hardware label or processor family.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

With three acknowledged writes at times 1,3,5 and failure at 6, only time 3 missing gives loss count one and elapsed RPO 3 in this independent oracle even when latest survives. Require unmeasurable if verified source acknowledgements cannot be reconstructed. Do not classify process restart time as RTO absent sustained authorized read/write observation.

## Paired interface R092 · V02

[Integration rule V02](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v02) · [Counterpart](../../tests/fault/protected_storage.contract.md).

V02 measurement half: attach the same synthetic phased ledger to a recovery drill, then remove independently expected custody/service read-write proof while leaving timestamps intact. Observed reopen time does not determine RTO; classify unmeasurable for the affected objective as defined. Positive control records completed authorized read/write and configured stability window. Report simulated evidence separately from physical and protected-provider qualification.

## Implementation acceptance R096-TESTS-13

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C13 fixture: independent RTO drill monotonic t0=100; read succeeds at 102, write at 104, both stable under approved window ending 107. Candidate beginning point is 104, not reopen or first-read. Insert authorization regression at 106; first window invalid, no recorded RTO until a new sustained interval. Emit observed read/write and window evidence; documentary drill not real power-loss certification.

## End-to-end schedule R101-V07-3

[Implementation schedule V07](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v07) · [Step 1](../../examples/backup_restore/src/main.contract.md#end-to-end-schedule-r101-v07-1) · [Step 2](../../tests/fault/replica_failure.contract.md#end-to-end-schedule-r101-v07-2). Documentary acceptance only; not executed.

V07 independent observable: record candidate timestamps and independent required evidence before declaring authorized recoverable read/write. In negative case k=8 matches but absence of F precludes Ready and measured time-to-recovery at advertised guarantees; cannot use root-open time. Positive control qualifies only its synthetic evidence class and exact restore cut, preserving source k=9. NotRun.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V07-3 bind the exact synthetic provider/drill tuple, one monotonic clock, known C/F evidence ledger and independently observed sustained authorized read/write success. Missing F defeats reported Ready despite k=8, while missing clock or stability instrumentation makes objective measurement Incomplete. Never promote an elapsed reopen timestamp or simulator run into physical-host RTO qualification.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Enable only with qualified provider mapping in samueldb-platform/src/provider.rs and current verified restoration from samueldb-recovery/src/recovery_state.rs. Capture independent original acknowledged event ledger and advertised guarantee/stability criteria before invoking host drill. Recovery readiness consumes sustained authorized read/write and verified store authority separately; absent calibrated clock, required evidence or approved target probe blocks measured RTO, even when reopening is observable.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R101-V07-3: refusal to report Ready/RTO when required F missing is expected; reached claiming exact guarantees or recovery solely from row k=8/reopen timestamp is Fail. Missing monotonic clock or qualified read/write window observation is Incomplete, not deadline breach. Keep original drill evidence and immutable source/clone digests, rerun the same declared synthetic or measured-host profile separately, never upgrade simulated result.

## Master clause reconciliation R119 M43-005

[Pinned master clause M43-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2861-L2861) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m43-005). Reviewed-partial; design only, runtime NotRun.

For qualified synthetic replica recovery compare eligible source cut C, exact installed logical/control evidence and current target incarnation before service. A target with validated rows and stale installed config cannot serve merely because latency/RTO looks favorable; independent qualified current membership and exact protected metadata required. Report staged install, verified serving and temporal measurement as separate observations, not host qualification from artifact readability.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later measured physical provider/host durability and recovery objectives only. Exact affected fault population, independent acknowledged operations, qualified restored cut and sustained authorized service are required to claim RPO/RTO. Missing independent measurement means Unmeasurable/Incomplete, not success from restart or elapsed time. A synthetic qualified state-machine test does not certify target hardware or whole-system readiness.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Run approved synthetic timing/failure test or separately qualified physical-host drill via declared provider in samueldb-platform/src/provider.rs and sourced verified restart authority through samueldb-recovery/src/recovery_state.rs. Testclock cannot certify real monotonic clocks or durable effects; never time from process health alone. Missing authorized sustained read/write or independent failure timing leaves unmeasurable/Incomplete, not RTO proof.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ15 recovery-objective worksheet: trace acknowledged writes at 1,3,5 and fault onset 6 on one monotonic clock; missing only time 3 implies count one and elapsed RPO 3 when complete evidence proves interior loss. For RTO distinguish process reopen and first sustained authorized read/write. Drop acknowledgment/witness as Unmeasurable control. Archive simulator versus qualified host profile and stability window separately. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R129 | Review section |
| Does not own | L8: Independent boundary fixtures (R080) | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L40: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R087 | Review section |
| Behaviour | L34: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/hardware_recovery.rs | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L16: literal candidate | Review context |
| Resource safety | L56: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R115 | Review section |
| Recovery | L1: Contract: tests/integration/hardware_recovery.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/hardware_recovery.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D852749778FBF5B5A3A2-440AC05233 | 5 | evidence_group |
| TEST-D852749778FBF5B5A3A2-E2D51FA9E8 | 42 | evidence_group |
| TEST-D852749778FBF5B5A3A2-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: With three acknowledged writes at times 1,3,5 and failure at 6, only time 3 missing gives loss count one and elapsed RPO 3 in this independent oracle even when latest survives. Require unmeasurable if verified source acknowledgements cannot be reconstructed. Do not classify process restart time as RTO absent sustained authorized read/write observation. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R129; L77: Run approved synthetic timing/failure test or separately qualified physical-host drill via declared provider in samueldb-platform/src/provider.rs and sourced verified restart authority through samueldb-recovery/src/recovery_state.rs. Testclock cannot certify real monotonic clocks or durable effects; never time from process health alone. Missing authorized sustained read/write or independent failure timing leaves unmeasurable/Incomplete, not RTO proof.; existing IDs TEST-D852749778FBF5B5A3A2-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R115; L59: R101-V07-3: refusal to report Ready/RTO when required F missing is expected; reached claiming exact guarantees or recovery solely from row k=8/reopen timestamp is Fail. Missing monotonic clock or qualified read/write window observation is Incomplete, not deadline breach. Keep original drill evidence and immutable source/clone digests, rerun the same declared synthetic or measured-host profile separately, never upgrade simulated result. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: VQ15 recovery-objective worksheet: trace acknowledged writes at 1,3,5 and fault onset 6 on one monotonic clock; missing only time 3 implies count one and elapsed RPO 3 when complete evidence proves interior loss. For RTO distinguish process reopen and first sustained authorized read/write. Drop acknowledgment/witness as Unmeasurable control. Archive simulator versus qualified host profile and stability window separately. NotRun.; existing IDs TEST-D852749778FBF5B5A3A2-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved synthetic schedule or qualified physical drill with independent ack inventory → observed recovery objective evidence. Design boundary, not a verified Rust API.

Controlling and related design paths: [268-p010-precision-hardware-parity.md](../../docs/implementation/268-p010-precision-hardware-parity.md) · [269-p019-wall-clock-restore-targeting.md](../../docs/implementation/269-p019-wall-clock-restore-targeting.md) · [270-p020-recovery-slo-measurement.md](../../docs/implementation/270-p020-recovery-slo-measurement.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-D852749778FBF5B5A3A2-R154-01.** MUST bind timing/fault population and acknowledged operations to recovered cut before RPO/RTO claim

**TEST-D852749778FBF5B5A3A2-R154-01 (NotRun; verifies REQ-D852749778FBF5B5A3A2-R154-01).** Fixture commits c7 before approved restart, restore only c6; record lost acknowledged operation and fail claimed zero loss. (NotRun).

**REQ-D852749778FBF5B5A3A2-R154-02.** MUST not use simulated testclock as physical recovery measurement

**TEST-D852749778FBF5B5A3A2-R154-02 (NotRun; verifies REQ-D852749778FBF5B5A3A2-R154-02).** Synthetic schedule 3 ticks reaches Ready; no wall-time RTO claim unless separately qualified physical instrumentation and sustained authorized service evidence exist. (NotRun).

### Applicability and remaining decisions

Later qualified host/provider recovery. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
