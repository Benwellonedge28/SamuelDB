---
document_id: "SDB-DOC-18F3573275ACCE52568B"
title: "Contract: tests/fault/distributed_prepared_recovery.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/fault/distributed_prepared_recovery.rs"
contract_level: 5
design_path: "tests/fault/distributed_prepared_recovery.contract.md"
implementation_path: "tests/fault/distributed_prepared_recovery.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-18F3573275ACCE52568B-R154-01","REQ-18F3573275ACCE52568B-R154-02","REQ-18F3573275ACCE52568B-R193-01","REQ-18F3573275ACCE52568B-R196-01","REQ-18F3573275ACCE52568B-R197-01"]
test_ids: ["TEST-18F3573275ACCE52568B-C0E03918EF","TEST-18F3573275ACCE52568B-9A4EC0A2BE","TEST-18F3573275ACCE52568B-88B49A6CAB","TEST-18F3573275ACCE52568B-R154-01","TEST-18F3573275ACCE52568B-R154-02","TEST-18F3573275ACCE52568B-R193-01","TEST-18F3573275ACCE52568B-R196-01","TEST-18F3573275ACCE52568B-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "9799ef096e0131b2dc8f0442adaa49334271b9e24dab68171ac759569bc40fac"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "aaebaecec97531de00e70803ccff6889efd3a8cdbbac3298ab5819f9e392f1da"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-18F3573275ACCE52568B-88B49A6CAB"],"verification":["TEST-18F3573275ACCE52568B-88B49A6CAB"]}}
paired_requirement_tests: [{"requirement":"REQ-18F3573275ACCE52568B-R154-01","test":"TEST-18F3573275ACCE52568B-R154-01","status":"NotRun"},{"requirement":"REQ-18F3573275ACCE52568B-R154-02","test":"TEST-18F3573275ACCE52568B-R154-02","status":"NotRun"},{"requirement":"REQ-18F3573275ACCE52568B-R193-01","test":"TEST-18F3573275ACCE52568B-R193-01","status":"NotRun"},{"requirement":"REQ-18F3573275ACCE52568B-R196-01","test":"TEST-18F3573275ACCE52568B-R196-01","status":"NotRun"},{"requirement":"REQ-18F3573275ACCE52568B-R197-01","test":"TEST-18F3573275ACCE52568B-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified coordinator log/quorum, durable participant identity, recovery and membership fences."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"live coordinator/provider quorum and crash recovery remain held."}
approved_design_scopes: ["VERIFY-DISTRIBUTED_PREPARED_RECOVERY: D4 scoped; runtime NotRun"]
---

# Contract: tests/fault/distributed_prepared_recovery.rs

**Proposed Safe Rust test source; not implemented.** Owner: testkit. [Design one](../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Design two](../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required independent fixtures
Verify quorum-backed durable terminal decision, idempotent participant application, and safe in-doubt refusal across restart and ownership transfer. Preserve explicit differences between modeled golden outcomes, fault evidence and provider qualification. No production traffic, credentials or implementation assumed.

## Scoped compatibility and fault schedules (R082)

With two prepared participants crash after proof receive before apply barrier, then after barrier before reply. Matching replays return the existing receipt with one exact effect. Deliver verified Abort ahead of delayed Prepare separately; the durable tombstone refuses the late intent. Authenticated Commit without matching local prepare never synthesizes writes.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Fixture A and B both prepared; commit proof binds effects +2 at A and −2 at B. ACK A only; cut B after receipt persistence but before returning apply response. Resolve the original terminal independently, then repeat B's matching proof: durable application ledger must show +2 and −2 once, not two −2 events. Negative control supplies an otherwise qualified proof with different enrolled effect digest; no local publication and no synthetic success. Emit decision identity, each application coordinate and separately proved read cut.

## Paired interface R091 · L03

[Integration rule L03](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l03) · [Counterpart](../../tests/fault/network_partition.contract.md).

L03 application half paired with network_partition: authorized two-participant commit applies +3 at A and −3 at B. A applies while B disconnected and B updates only after restoring matching prepare and valid proof. Duplicate proof returns original B outcome without new change; missing exact local prepare is refused. Track decision, per-participant effects and read-cut proof separately.

## Implementation acceptance R094-TESTS-13

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A13 condition: DT1 synthetic participants A/B have durable prepared intents and known committed proof. Interrupt B after receiving proof and before local apply barrier. Recovery reopens intent, verifies current authority and applies once; replay exact proof yields original outcome without second effect. No local timed abort; release original lock only after durable apply evidence. Emit decision/apply identities and readiness refusal where one witness absent.

## End-to-end schedule R098-V04-2

[Implementation schedule V04](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v04) · [Step 1](../../tests/integration/frontier_and_membership.contract.md#end-to-end-schedule-r098-v04-1) · [Step 3](../../tests/integration/distributed_consistency.contract.md#end-to-end-schedule-r098-v04-3). Documentary acceptance only; not executed.

V04 controlled interruption: after exact D terminal publication and A's complete apply, cut B before local apply barrier. Under partition neither timeout nor read result authorizes abort/release. Reopen matching current B, verify exact prepared intent and apply once including original receipt. Replayed proof repeats disposition, not effect. Stale-incarnation proof fails admission, retaining unresolved obligations.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

R098-V04-2 sign-off needs qualified DT1 provider/build, immutable D and A/B current incarnation, exact named cut before B apply barrier, and independent prepared/effect ledger. With stale B incarnation there is no new terminal apply or release of unresolved obligations; matching proof replays same disposition once. Missing gate/recovery observer yields Incomplete instead of a forged unknown/durable outcome comparison.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-distributed/src/transaction.rs and samueldb-distributed/src/recovery.rs equipped with the qualified synthetic topology, exact enroll/prepare/application schemas and durable proof capabilities before enabling replay fixtures. Sequence decision, partition, re-admission, exact replay, then verify independent read-cut consumer. Missing quorum/ownership/application hook blocks distributed fault evidence; harness cannot mint a decision or release prepared locks.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R098-V04-2: B's pre-apply interruption and stale-incarnation replay must not apply or locally abort; valid original terminal may apply once on admitted recoverer. Reached duplicate, fabricated prepare or premature release is Fail; missing named B barrier or terminal identity observation means Incomplete. Preserve immutable prepared/decision witnesses, release only unproved transient attempts, rerun matching current ownership on fixture clone.

## Master clause reconciliation R117 M43-010

[Pinned master clause M43-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2866-L2866) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m43-010). Reviewed-partial; design only, runtime NotRun.

Distributed test owner duplicates the exact authenticated terminal proof after participant commit application but before original acknowledgement. Resent proof returns the same existing scoped application evidence, with one effect and no new application position. Separately deliver same TxID with changed digest or incarnation and require typed refusal/quarantine as specified, not duplicate acceptance. Count transport attempts, terminal decisions and durable apply effects independently.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later DT1/provider/membership profile, outside initial G1-V. Need exact coordinator proof, per-participant durable prepare/application and current incarnation/term, plus independent read-cut witness where requested. Missing proof leaves in-doubt/unavailable without simulated abort or intent release. A branch's successful local atomicity and transport delivery never establish distributed recovery readiness.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Named synthetic pause may exercise samueldb-distributed/src/recovery.rs resolving exact proof through samueldb-distributed/src/transaction.rs, with verified enrolled/staged participant gates. Test runner cannot mark apply complete by writing visible shard rows or clearing prepared locks. Missing exact term, decision or application observation leaves affected progress in doubt/Incomplete, not auto-abort on elapsed time.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP09 participant worksheet: two admitted participants prepare +3 at A and −3 at B. Known verified Commit then crash B before local apply barrier. Recover exact B intent and apply once; duplicate matching proof receives prior outcome, missing prepare cannot synthesize write. Keep independent per-participant effect/apply ledger and complete read cut separate from terminal decision proof, no real host tests claimed. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: Scoped compatibility and fault schedules (R082) | Review section |
| Ownership | L66: Dependency and authority boundary R128 | Review section |
| Does not own | L66: Dependency and authority boundary R128 | Review section |
| Requirements | L16: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R108 | Review section |
| Data model | L58: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R086 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L12: Implementation handoff R086 | Review section |
| Concurrency | L28: literal candidate | Review context |
| Scalability | L34: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L50: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R114 | Review section |
| Recovery | L1: Contract: tests/fault/distributed_prepared_recovery.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L8: Scoped compatibility and fault schedules (R082) | Review section |
| Observability | L36: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Contract: tests/fault/distributed_prepared_recovery.rs | Review section |
| Acceptance criteria | L24: Implementation acceptance R094-TESTS-13 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-18F3573275ACCE52568B-C0E03918EF | 5 | evidence_group |
| TEST-18F3573275ACCE52568B-9A4EC0A2BE | 36 | evidence_group |
| TEST-18F3573275ACCE52568B-88B49A6CAB | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R086; L17: Fixture A and B both prepared; commit proof binds effects +2 at A and −2 at B. ACK A only; cut B after receipt persistence but before returning apply response. Resolve the original terminal independently, then repeat B's matching proof: durable application ledger must show +2 and −2 once, not two −2 events. Negative control supplies an otherwise qualified proof with different enrolled effect digest; no local publication and no synthetic success. Emit decision identity, each application coordinat […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R128; L71: Named synthetic pause may exercise samueldb-distributed/src/recovery.rs resolving exact proof through samueldb-distributed/src/transaction.rs, with verified enrolled/staged participant gates. Test runner cannot mark apply complete by writing visible shard rows or clearing prepared locks. Missing exact term, decision or application observation leaves affected progress in doubt/Incomplete, not auto-abort on elapsed time.; existing IDs TEST-18F3573275ACCE52568B-88B49A6CAB | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R114; L53: R098-V04-2: B's pre-apply interruption and stale-incarnation replay must not apply or locally abort; valid original terminal may apply once on admitted recoverer. Reached duplicate, fabricated prepare or premature release is Fail; missing named B barrier or terminal identity observation means Incomplete. Preserve immutable prepared/decision witnesses, release only unproved transient attempts, rerun matching current ownership on fixture clone. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R133; L77: VP09 participant worksheet: two admitted participants prepare +3 at A and −3 at B. Known verified Commit then crash B before local apply barrier. Recover exact B intent and apply once; duplicate matching proof receives prior outcome, missing prepare cannot synthesize write. Keep independent per-participant effect/apply ledger and complete read cut separate from terminal decision proof, no real host tests claimed. NotRun.; existing IDs TEST-18F3573275ACCE52568B-88B49A6CAB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic crash schedule over prepared transaction, decision receipt and durable application ledger.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [192-distributed-durable-decision-fencing.md](../../docs/implementation/192-distributed-durable-decision-fencing.md) · [193-distributed-participant-outcome-recovery.md](../../docs/implementation/193-distributed-participant-outcome-recovery.md).

### Normative behaviour and paired acceptance

**REQ-18F3573275ACCE52568B-R154-01.** Harness MUST independently inspect durable participant effects and decision identity after crash rather than trust retry status.

**TEST-18F3573275ACCE52568B-R154-01 (NotRun; verifies REQ-18F3573275ACCE52568B-R154-01).** NotRun — Prepare A +3 and B -3, commit, crash B after durable application but before ACK; replay proof and count exactly one +3 and one -3.

**REQ-18F3573275ACCE52568B-R154-02.** Harness MUST exercise verified terminal Abort preceding delayed Prepare without synthesizing effects.

**TEST-18F3573275ACCE52568B-R154-02 (NotRun; verifies REQ-18F3573275ACCE52568B-R154-02).** NotRun — Terminal abort of T precedes late prepare T; check durable tombstone and zero effects.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Independently model prepare, authoritative terminal decision, participant apply and observed acknowledgement. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [192-distributed-durable-decision-fencing.md](../../docs/implementation/192-distributed-durable-decision-fencing.md) · [193-distributed-participant-outcome-recovery.md](../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [network_partition.contract.md](network_partition.contract.md) · [425-r094-implementation-acceptance-cards.md](../../docs/implementation/425-r094-implementation-acceptance-cards.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [frontier_and_membership.contract.md](../integration/frontier_and_membership.contract.md).

**REQ-18F3573275ACCE52568B-R193-01.** A new participant owner MUST resolve the original quorum-backed decision, not infer one from a prepared marker.

**TEST-18F3573275ACCE52568B-R193-01 (NotRun; verifies REQ-18F3573275ACCE52568B-R193-01).** Prepare on A and B, lose B before decision observed; restart B and replay same ID. In no-decision history remain InDoubt/no apply; in committed history apply once despite repeated recovery and compare exact one logical effect. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified coordinator log/quorum, durable participant identity, recovery and membership fences..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

DT1-LEDGER0 candidate ledger and replay disposition over sealed fixture records, no real quorum/commit. New independently proposed verification-only attachment: existing source tests/fault/distributed_prepared_recovery.rs as one private child module of crates/samueldb-distributed/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector dt1-ledger0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/fault/distributed_prepared_recovery.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-distributed/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-distributed/src/lib.contract.md) · [192-distributed-durable-decision-fencing.md](../../docs/implementation/192-distributed-durable-decision-fencing.md).

**REQ-18F3573275ACCE52568B-R196-01.** CommitCandidate requires exact complete prepared participant set; repeated exact terminal marker must not become new decision.

**TEST-18F3573275ACCE52568B-R196-01 (NotRun; verifies REQ-18F3573275ACCE52568B-R196-01).** NotRun: DTM-01 expected P,Q,R; observed P,Q only => incomplete; P,Q,P duplicate rejects; complete P,Q,R exact digest and marker yields CommitCandidate only. DTM-02 original K same terminal event Existing, conflicting Abort integrity fault. Compare literal set and marker table, no actual owner receipt. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** live coordinator/provider quorum and crash recovery remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/fault/distributed_prepared_recovery.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-DISTRIBUTED_PREPARED_RECOVERY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-18F3573275ACCE52568B-R197-01.** Preserve exact approved role tests/fault/distributed_prepared_recovery.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-18F3573275ACCE52568B-R197-01 (NotRun; verifies REQ-18F3573275ACCE52568B-R197-01).** RV197-APPROVAL: compare exact tests/fault/distributed_prepared_recovery.contract.md membership and scope VERIFY-DISTRIBUTED_PREPARED_RECOVERY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-18F3573275ACCE52568B-R235-01.** Exact original registered private selected unit attachment, independent positive and negative synthetic reference fixtures, no real replication or distributed authority. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-18F3573275ACCE52568B-R235-01 (NotRun in design; verifies REQ-18F3573275ACCE52568B-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
