---
document_id: "SDB-DOC-300C1F05B7754CE3ADC2"
title: "Contract: tests/integration/frontier_and_membership.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/frontier_and_membership.rs"
contract_level: 5
design_path: "tests/integration/frontier_and_membership.contract.md"
implementation_path: "tests/integration/frontier_and_membership.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-300C1F05B7754CE3ADC2-R154-01","REQ-300C1F05B7754CE3ADC2-R154-02","REQ-300C1F05B7754CE3ADC2-R193-01","REQ-300C1F05B7754CE3ADC2-R196-01","REQ-300C1F05B7754CE3ADC2-R197-01"]
test_ids: ["TEST-300C1F05B7754CE3ADC2-440AC05233","TEST-300C1F05B7754CE3ADC2-57066B8AE1","TEST-300C1F05B7754CE3ADC2-E92D4DB7BD","TEST-300C1F05B7754CE3ADC2-R154-01","TEST-300C1F05B7754CE3ADC2-R154-02","TEST-300C1F05B7754CE3ADC2-R193-01","TEST-300C1F05B7754CE3ADC2-R196-01","TEST-300C1F05B7754CE3ADC2-R197-01"]
referenced_requirement_ids: ["P012","P022","P023"]
prior_document_sha256: "d6d5177a478b3006d995c5805ea857ca1285706fe87f4ce344297114c2fc78f5"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c522756a1c70b425c1d0a2051763c0dd8bd9388209510fef444748a0ee1b1533"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-300C1F05B7754CE3ADC2-E92D4DB7BD"],"verification":["TEST-300C1F05B7754CE3ADC2-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-300C1F05B7754CE3ADC2-R154-01","test":"TEST-300C1F05B7754CE3ADC2-R154-01","status":"NotRun"},{"requirement":"REQ-300C1F05B7754CE3ADC2-R154-02","test":"TEST-300C1F05B7754CE3ADC2-R154-02","status":"NotRun"},{"requirement":"REQ-300C1F05B7754CE3ADC2-R193-01","test":"TEST-300C1F05B7754CE3ADC2-R193-01","status":"NotRun"},{"requirement":"REQ-300C1F05B7754CE3ADC2-R196-01","test":"TEST-300C1F05B7754CE3ADC2-R196-01","status":"NotRun"},{"requirement":"REQ-300C1F05B7754CE3ADC2-R197-01","test":"TEST-300C1F05B7754CE3ADC2-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified protected WAL proof plus distributed snapshot and takeover profiles."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"protected WAL frontier, live group snapshot/membership authority held."}
approved_design_scopes: ["VERIFY-FRONTIER_AND_MEMBERSHIP: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/frontier_and_membership.rs

**Proposed test source, design only.** Owner: testkit. [P012](../../docs/implementation/214-p012-protected-wal-frontier.md) · [P022](../../docs/implementation/215-p022-distributed-snapshot-frontier.md) · [P023](../../docs/implementation/216-p023-prepared-membership-takeover.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Two local positions appear adequate but one omits a required participant application for the named committed cross-group decision. No complete frontier until proof closes the decision set. Swap incarnation preserving integer offsets and require fresh evidence; offset equality alone does not satisfy cut proof.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use exact coverage ranges [0,10) and [10,20) and enrolled participant proof. Report a complete cut only when both ranges match named topology and one decision closure. Twin negative substitutes overlapping [9,20) with identical result rows, then swaps one membership incarnation while leaving local index unchanged; neither proves complete. Record structural coverage, closure, authorization, and final admission separately.

## Paired interface R090 · E07

[Integration rule E07](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e07) · [Counterpart](../../tests/integration/distributed_consistency.contract.md).

E07 witness half paired with tests/integration/distributed_consistency: exact cut over ranges [0,10),[10,20) includes enrolled participants A/F4 and B/F9 and closed decision D. Replace only B incarnation but retain local index value in duplicate witness; qualified cut must refuse without qualified rebind. Positive independently covered range map and applied evidence must match exact cut. Emit membership, range completeness and decision-closure verdict.

## Implementation acceptance R095-TESTS-17

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B17 setup: three disjoint declared ranges [0,4),[4,8),[8,12), topology E7 and exact cut witness. Withhold [4,8) completion at final proof even though fixture has no rows there. Refuse complete snapshot, release buffered rows and preserve admitted pins until drain. Positive authenticated empty range proof completes; report range proof count separate from row count and egress status.

## End-to-end schedule R098-V04-1

[Implementation schedule V04](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v04) · [Step 2](../../tests/fault/distributed_prepared_recovery.contract.md#end-to-end-schedule-r098-v04-2) · [Step 3](../../tests/integration/distributed_consistency.contract.md#end-to-end-schedule-r098-v04-3). Documentary acceptance only; not executed.

V04 fixture/setup: synthetic DT1 fixture ranges [0,10),[10,20), A and B exact current incarnations, balances (7,3), admitted intended transfer one. Durable decision D implies (6,4) only at closed proved application/read cut. Fixed control includes both participant proofs; alternate replaces B current-incarnation apply proof with stale identical ordinal.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R098-V04 collect exact A/B incarnation map, [0,10) and [10,20) coverage, D and same-target applied-cut certificates. Independent logical oracle expects (7,3) at old cut and (6,4) only with complete current proof; stale incarnation preserving local ordinal cannot authorize the latter. No applied-witness observation on B yields Incomplete, not assumed absence or failure to apply.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-cluster/src/topology.rs provides exact current membership and samueldb-distributed/src/query.rs consumes a complete proof for a named cut. Freeze independent range/config/incarnation fixture before admitting candidate vector and closure check. Federated/distributed readiness receives range certificate and authoritative decision closure as separate artifacts; missing participant-applied evidence blocks snapshot qualification, not inferred adequacy from offsets.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R098-V04-1: stale B incarnation with same applied offset must not prove cut D; reached acceptance or issuance of a complete strong cut is Fail. Missing authoritative membership or per-source applied observer is Incomplete, not fallback to liveness. Hold exact range and term evidence while releasing only failed candidate proof allocations; rerun verified current membership fixture without mutating predecessor snapshot or intent evidence.

## Master clause reconciliation R117 M43-006

[Pinned master clause M43-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2862-L2862) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m43-006). Reviewed-partial; design only, runtime NotRun.

Membership fixture owner stages A and B under old group configuration and holds valid B proof with an old incarnation while B replacement takes over. Matching logical member label and applied integer ordinal do not permit counting the old proof in new closure. Require independently registered membership transition/carryover evidence, preserved unresolved prepares and complete range coverage before issuing new current read frontier.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later DT1/replicated evidence. Current cluster membership and read-cut owner must prove complete nonoverlapping ranges, enrolled current incarnations and decision closure, not compare local offsets as global authority. Missing topology/dependency certificate keeps strong read refused or pending. Requalify after map/term/config changes even where displayed coordinate unchanged; authenticated stale proof never upgrades to latest.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Fixture defines intended ranges/incarnations; actual current membership and coordinated query closure must come via samueldb-cluster/src/topology.rs and samueldb-distributed/src/query.rs. Tests cannot manually grant current membership, force peer readiness or choose newer source cut when old proof is unavailable. Missing exact group/application witness blocks qualified cut and visible completeness even when local coordinate numbers happen to agree.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR08 fixture: exact [0,10),[10,20) ranges, decision D and current A/B application certificates. In negative replace B current incarnation while retaining equal ordinal, then independently revoke coverage of an empty named range. Either challenger refuses complete frontier even if rows match. Retain authoritative membership/map/cut certificates, source compare verdict and admission count separately. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L66: Dependency and authority boundary R129 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L52: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R111 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R086 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/frontier_and_membership.rs | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L50: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R115 | Review section |
| Recovery | L48: Failure decisions R115 | Review section |
| Serialization | L46: literal candidate | Review context |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/frontier_and_membership.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-300C1F05B7754CE3ADC2-440AC05233 | 5 | evidence_group |
| TEST-300C1F05B7754CE3ADC2-57066B8AE1 | 36 | evidence_group |
| TEST-300C1F05B7754CE3ADC2-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R086; L17: Use exact coverage ranges [0,10) and [10,20) and enrolled participant proof. Report a complete cut only when both ranges match named topology and one decision closure. Twin negative substitutes overlapping [9,20) with identical result rows, then swaps one membership incarnation while leaving local index unchanged; neither proves complete. Record structural coverage, closure, authorization, and final admission separately. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: Fixture defines intended ranges/incarnations; actual current membership and coordinated query closure must come via samueldb-cluster/src/topology.rs and samueldb-distributed/src/query.rs. Tests cannot manually grant current membership, force peer readiness or choose newer source cut when old proof is unavailable. Missing exact group/application witness blocks qualified cut and visible completeness even when local coordinate numbers happen to agree.; existing IDs TEST-300C1F05B7754CE3ADC2-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R115; L53: R098-V04-1: stale B incarnation with same applied offset must not prove cut D; reached acceptance or issuance of a complete strong cut is Fail. Missing authoritative membership or per-source applied observer is Incomplete, not fallback to liveness. Hold exact range and term evidence while releasing only failed candidate proof allocations; rerun verified current membership fixture without mutating predecessor snapshot or intent evidence. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R134; L77: WR08 fixture: exact [0,10),[10,20) ranges, decision D and current A/B application certificates. In negative replace B current incarnation while retaining equal ordinal, then independently revoke coverage of an empty named range. Either challenger refuses complete frontier even if rows match. Retain authoritative membership/map/cut certificates, source compare verdict and admission count separately. NotRun.; existing IDs TEST-300C1F05B7754CE3ADC2-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Named WAL/frontier, exact range and incarnation evidence under independently injected authority changes.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [214-p012-protected-wal-frontier.md](../../docs/implementation/214-p012-protected-wal-frontier.md) · [215-p022-distributed-snapshot-frontier.md](../../docs/implementation/215-p022-distributed-snapshot-frontier.md) · [216-p023-prepared-membership-takeover.md](../../docs/implementation/216-p023-prepared-membership-takeover.md).

### Normative behaviour and paired acceptance

**REQ-300C1F05B7754CE3ADC2-R154-01.** Harness MUST reject matching numeric offsets with missing decision closure or incorrect incarnation.

**TEST-300C1F05B7754CE3ADC2-R154-01 (NotRun; verifies REQ-300C1F05B7754CE3ADC2-R154-01).** NotRun — Both groups return offset 72 but one swaps incarnation with no proof; no complete frontier.

**REQ-300C1F05B7754CE3ADC2-R154-02.** Harness MUST require exact nonoverlapping range coverage and prepared identity preservation.

**TEST-300C1F05B7754CE3ADC2-R154-02 (NotRun; verifies REQ-300C1F05B7754CE3ADC2-R154-02).** NotRun — Cut ranges expected [0,15),[15,25); submit [0,15),[14,25) and identical row payload; reject overlap.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Track protected WAL frontier, each distributed group position and membership generation separately. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [214-p012-protected-wal-frontier.md](../../docs/implementation/214-p012-protected-wal-frontier.md) · [215-p022-distributed-snapshot-frontier.md](../../docs/implementation/215-p022-distributed-snapshot-frontier.md) · [216-p023-prepared-membership-takeover.md](../../docs/implementation/216-p023-prepared-membership-takeover.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [distributed_consistency.contract.md](distributed_consistency.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md).

**REQ-300C1F05B7754CE3ADC2-R193-01.** A membership takeover MUST not make an old prepare decision authoritative without the required durable witness.

**TEST-300C1F05B7754CE3ADC2-R193-01 (NotRun; verifies REQ-300C1F05B7754CE3ADC2-R193-01).** Old membership g=3 has prepare K and no decision proof, g=4 replacement observes it. No terminal effect; if independently supplied verified decision binds same K, resolve exactly once. Protected frontier cannot use unrelated cut or damage source. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified protected WAL proof plus distributed snapshot and takeover profiles..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

JOINT-COUNT0 exact fixture incarnation/topology comparison and both-majority count. New independently proposed verification-only attachment: existing source tests/integration/frontier_and_membership.rs as one private child module of crates/samueldb-cluster/src/membership.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector joint-count0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/frontier_and_membership.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-cluster/Cargo.toml.contract.md) · [membership.contract.md](../../crates/samueldb-cluster/src/membership.contract.md) · [216-p023-prepared-membership-takeover.md](../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-300C1F05B7754CE3ADC2-R196-01.** A complete current old/new voter occurrence MUST count only once and must not confer actual membership takeover.

**TEST-300C1F05B7754CE3ADC2-R196-01 (NotRun; verifies REQ-300C1F05B7754CE3ADC2-R196-01).** NotRun: JC-01 old A,B,C/new C,D,E affirmative A,C,D gives both 2/3. JC-02 delayed C/inc0 while known C/inc1 never counts, duplicate A invalid. JC-04 E8/E9 mixed not same complete topology; independent set/epoch oracle no provider. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** protected WAL frontier, live group snapshot/membership authority held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/frontier_and_membership.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-FRONTIER_AND_MEMBERSHIP. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-300C1F05B7754CE3ADC2-R197-01.** Preserve exact approved role tests/integration/frontier_and_membership.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-300C1F05B7754CE3ADC2-R197-01 (NotRun; verifies REQ-300C1F05B7754CE3ADC2-R197-01).** RV197-APPROVAL: compare exact tests/integration/frontier_and_membership.contract.md membership and scope VERIFY-FRONTIER_AND_MEMBERSHIP with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected local implementation evidence

Implemented exact private attachment. actual exact_membership_is_not_takeover validated complete E8 equal vs E9 mismatch, incomplete evidence, distinct voter set and stale incarnation/duplicates, scoped custody. Local verification passed only for JOINT-COUNT0.
