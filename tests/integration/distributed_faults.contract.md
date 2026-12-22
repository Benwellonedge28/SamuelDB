---
document_id: "SDB-DOC-78AC9C00EB126E2ECF33"
title: "Contract: tests/integration/distributed_faults.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "tests/integration/distributed_faults.rs"
contract_level: 5
design_path: "tests/integration/distributed_faults.contract.md"
implementation_path: "tests/integration/distributed_faults.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-78AC9C00EB126E2ECF33-R154-01","REQ-78AC9C00EB126E2ECF33-R154-02"]
test_ids: ["TEST-78AC9C00EB126E2ECF33-440AC05233","TEST-78AC9C00EB126E2ECF33-CA0B7888D9","TEST-78AC9C00EB126E2ECF33-9F9797D6C9","TEST-78AC9C00EB126E2ECF33-R154-01","TEST-78AC9C00EB126E2ECF33-R154-02"]
referenced_requirement_ids: ["P026","P027","P028","P029","P030","P099"]
prior_document_sha256: "bf40ed893e3519938235dcad75f0bc9a3b82d14a727d354f852a86361ea0ab58"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a2eeb5952343a96d95f00962a13b147b1d35cf04c3f6bcabafca511365a40092"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-78AC9C00EB126E2ECF33-9F9797D6C9"],"verification":["TEST-78AC9C00EB126E2ECF33-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-78AC9C00EB126E2ECF33-R154-01","test":"TEST-78AC9C00EB126E2ECF33-R154-01","status":"NotRun"},{"requirement":"REQ-78AC9C00EB126E2ECF33-R154-02","test":"TEST-78AC9C00EB126E2ECF33-R154-02","status":"NotRun"}]
---

# Contract: tests/integration/distributed_faults.rs

**Proposed test source, design only.** Owner: testkit. [P026](../../docs/implementation/273-p026-distributed-read-only.md) · [P027](../../docs/implementation/274-p027-multi-region-elections.md) · [P028](../../docs/implementation/275-p028-shard-split-merge.md) · [P029](../../docs/implementation/276-p029-geo-placement-enforcement.md) · [P030](../../docs/implementation/277-p030-partial-network-partitions.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Deterministically replay the same duplicated and reordered synthetic trace twice, and compare terminal proof identity, participant effect count and admission status. Drop a required apply witness while leaving coordinator proof intact: decision resolution remains separate, but exact coordinated visibility cannot be marked proven.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M43-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m43-001).

Each test run records exact synthetic topology epoch, complete scheduled message delivery/cut sequence, and separate decision/application/read barriers. Given prepared participants with decision available but one missing application witness, preserve decision resolution while refusing ordinary coordinated visibility. The run is incomplete rather than pass if its claimed read guarantee or fault trace cannot be reconstructed.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Schedule duplicate and reordered terminal evidence for distinct prepared transactions A and B using separate operation digests. At most one application per exact terminal identity; crossing A's proof into B's context stops affected application without fabricating an abort. Emit per-identity independent decision and local effect counts, scope-redacted trace and proof validity.

## Paired interface R092 · V04

[Integration rule V04](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v04) · [Counterpart](../../examples/distributed/src/main.contract.md).

V04 decision half paired with distributed example: synthetic A applied and B not yet applied under same verified debit/credit decision, with requested authorized exact cut. Terminal decision may resolve, coordinated visibility refuses. Fast positive clone gets B's matched apply and verifies read closure; B's old-incarnation proof is negative. Record decision, applied extents and authorized read outcome separately.

## Implementation acceptance R096-TESTS-08

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C08 fixture: DT1 proof for transaction U has two named enrolled participant digests; delay B's receipt, replay A's exact matching proof twice. Count A effect once and no complete distributed read yet. Replacing B witness with A's proof under another label must not satisfy closure. Positive exact B outcome permits governed complete read; report receipt, application and read authority independently.

## End-to-end schedule R101-V04-3

[Implementation schedule V04](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v04) · [Step 1](../../examples/distributed/src/main.contract.md#end-to-end-schedule-r101-v04-1) · [Step 2](../../tests/fault/network_partition.contract.md#end-to-end-schedule-r101-v04-2). Documentary acceptance only; not executed.

V04 independent observable: separately match final decision identity, apply effect counts and read snapshots. Half-apply (6,1) cannot serve strong completeness; old exact cut may still be proven and distinct. New complete read yields (6,4) only after current matching closure. Verify duplicate delayed messages do not add effects and transfer evidence is not inferred from liveness. NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R101-V04-3 sign-off pins exact authorized current membership/configuration, delayed-message schedule and independent original decision/application counters. Compare (9,1) old, (6,4) verified new, and rejected half (6,1); replayed stale messages cannot lower proof requirements or increment effect count. A missed scheduled hook or missing receiver trace leaves Incomplete, not a validated no-op.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-distributed/src/consensus.rs and samueldb-distributed/src/recovery.rs under one separately validated DT1 simulator tuple. Bind independent incarnation/decision ledger, arm deterministic message/application hooks, then drive replay. Distributed-consistency evidence consumes decision/apply/read witnesses separately; missing reached-hook or quorum proof blocks the scenario, and orchestration must not send unscoped aborts or use ambient network.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R101-V04-3: refusing complete strong output on half-apply (6,1) is expected; observed complete output there, duplicate subtraction or acceptance of old B incarnation is Fail. Missing partition/apply witness is Incomplete, not a proven runtime denial. Preserve original decision/event ordering and clone IDs with unresolved participants intact; rerun the same qualified topology using fresh cloned state, no local timed abort.

## Master clause reconciliation R118 M43-011

[Pinned master clause M43-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2867-L2867) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m43-011). Reviewed-partial; design only, runtime NotRun.

Drive a synthetic reordered delivery where a qualified participant receives verified Abort before delayed Prepare of the same enrolled identity. Durable abort tombstone must refuse late prepare without new intents; matching repeated Abort returns same disposition. Repeat permutation with new incarnation proof intentionally absent to retain refusal rather than treat coordinates as portable. Compare original decision, participant application and released scopes separately.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later simulated or measured provider-specific DT1 fault lane. Recovery/consensus owners bind reached node failure and current incarnation to independent exact apply and read-cut evidence; missing reached fault is Incomplete. Keep unresolved obligations, no heuristic abort or duplicate effects. Requalify proof/state-machine and simulator-versus-real-provider evidence separately after topology, barrier or persistence change.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Test simulator drives ordered safe messages against samueldb-distributed/src/transaction.rs and samueldb-distributed/src/recovery.rs under qualified topology; simulated previous-leader messages are ordinary fixture events, never authority tokens for new term. Missing named partition or participant-apply observation leaves Incomplete. Count exact decision/apply/release independently rather than directly rewriting local participant status.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ14 application worksheet: exact committed transfer +2 at A and −2 at B. Drop B response after local barrier, recover matching proof and redeliver twice; count each participant's effect once and keep read closure independent of coordinator disposition. Negative delayed prior-incarnation proof must not satisfy B. Retain synthetic schedule seed, current config and durable applied coordinates, not real deployment claims. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R128 | Review section |
| Does not own | L72: Dependency and authority boundary R128 | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L34: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L28: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R087 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/distributed_faults.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L58: literal candidate | Review context |
| Determinism | L52: literal candidate | Review context |
| Resource safety | L56: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R115 | Review section |
| Recovery | L54: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/distributed_faults.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-78AC9C00EB126E2ECF33-440AC05233 | 5 | evidence_group |
| TEST-78AC9C00EB126E2ECF33-CA0B7888D9 | 42 | evidence_group |
| TEST-78AC9C00EB126E2ECF33-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: Schedule duplicate and reordered terminal evidence for distinct prepared transactions A and B using separate operation digests. At most one application per exact terminal identity; crossing A's proof into B's context stops affected application without fabricating an abort. Emit per-identity independent decision and local effect counts, scope-redacted trace and proof validity. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R128; L77: Test simulator drives ordered safe messages against samueldb-distributed/src/transaction.rs and samueldb-distributed/src/recovery.rs under qualified topology; simulated previous-leader messages are ordinary fixture events, never authority tokens for new term. Missing named partition or participant-apply observation leaves Incomplete. Count exact decision/apply/release independently rather than directly rewriting local participant status.; existing IDs TEST-78AC9C00EB126E2ECF33-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R115; L59: R101-V04-3: refusing complete strong output on half-apply (6,1) is expected; observed complete output there, duplicate subtraction or acceptance of old B incarnation is Fail. Missing partition/apply witness is Incomplete, not a proven runtime denial. Preserve original decision/event ordering and clone IDs with unresolved participants intact; rerun the same qualified topology using fresh cloned state, no local timed abort. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: VQ14 application worksheet: exact committed transfer +2 at A and −2 at B. Drop B response after local barrier, recover matching proof and redeliver twice; count each participant's effect once and keep read closure independent of coordinator disposition. Negative delayed prior-incarnation proof must not satisfy B. Retain synthetic schedule seed, current config and durable applied coordinates, not real deployment claims. NotRun.; existing IDs TEST-78AC9C00EB126E2ECF33-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Independent P026–P030 candidate fixture cells with labeled qualification and recorded schedule.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [273-p026-distributed-read-only.md](../../docs/implementation/273-p026-distributed-read-only.md) · [276-p029-geo-placement-enforcement.md](../../docs/implementation/276-p029-geo-placement-enforcement.md) · [277-p030-partial-network-partitions.md](../../docs/implementation/277-p030-partial-network-partitions.md).

### Normative behaviour and paired acceptance

**REQ-78AC9C00EB126E2ECF33-R154-01.** Harness MUST prevent silent downgrade when strong read prerequisite fails.

**TEST-78AC9C00EB126E2ECF33-R154-01 (NotRun; verifies REQ-78AC9C00EB126E2ECF33-R154-01).** NotRun — Receive metadata majority proof but lose one required shard read witness; report unavailable/incomplete rather than stale as strong.

**REQ-78AC9C00EB126E2ECF33-R154-02.** Harness MUST separately test geo placement refusal and no partial routing publication under partition.

**TEST-78AC9C00EB126E2ECF33-R154-02 (NotRun; verifies REQ-78AC9C00EB126E2ECF33-R154-02).** NotRun — Only reachable node is forbidden region, stage migration and isolate allowed source quorum; no new owner writer.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
