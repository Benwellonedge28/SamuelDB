---
document_id: "SDB-DOC-270549099392CEDA42F6"
title: "Rust contract: tests/integration/distributed_consistency.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/distributed_consistency.rs"
contract_level: 5
design_path: "tests/integration/distributed_consistency.contract.md"
implementation_path: "tests/integration/distributed_consistency.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-270549099392CEDA42F6-813FFB0E44","REQ-270549099392CEDA42F6-6D2BA34116","REQ-270549099392CEDA42F6-R154-01","REQ-270549099392CEDA42F6-R154-02","REQ-270549099392CEDA42F6-R193-01","REQ-270549099392CEDA42F6-R196-01","REQ-270549099392CEDA42F6-R197-01"]
test_ids: ["TEST-270549099392CEDA42F6-A2E94225D0","TEST-270549099392CEDA42F6-A7E75369AE","TEST-270549099392CEDA42F6-D1764D4AC7","TEST-270549099392CEDA42F6-R154-01","TEST-270549099392CEDA42F6-R154-02","TEST-270549099392CEDA42F6-R193-01","TEST-270549099392CEDA42F6-R196-01","TEST-270549099392CEDA42F6-R197-01"]
referenced_requirement_ids: ["F29","F31","F33","F77","P099"]
prior_document_sha256: "043eab2e1d389ac30a434107d438c24ef4fb4fde5812bd0475c1719c10336685"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "219bddc94c54ff12e958bc5b27e02d86b8a595e5b3e738af4a8321480fc498b8"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-270549099392CEDA42F6-813FFB0E44","REQ-270549099392CEDA42F6-6D2BA34116"],"dependency":["TEST-270549099392CEDA42F6-D1764D4AC7"],"verification":["TEST-270549099392CEDA42F6-D1764D4AC7"]}}
paired_requirement_tests: [{"requirement":"REQ-270549099392CEDA42F6-R154-01","test":"TEST-270549099392CEDA42F6-R154-01","status":"NotRun"},{"requirement":"REQ-270549099392CEDA42F6-R154-02","test":"TEST-270549099392CEDA42F6-R154-02","status":"NotRun"},{"requirement":"REQ-270549099392CEDA42F6-R193-01","test":"TEST-270549099392CEDA42F6-R193-01","status":"NotRun"},{"requirement":"REQ-270549099392CEDA42F6-R196-01","test":"TEST-270549099392CEDA42F6-R196-01","status":"NotRun"},{"requirement":"REQ-270549099392CEDA42F6-R197-01","test":"TEST-270549099392CEDA42F6-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified distributed read profile, cross-group frontier and membership proof."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"full distributed consistency/Strong read held."}
approved_design_scopes: ["VERIFY-DISTRIBUTED_CONSISTENCY: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/distributed_consistency.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/distributed_consistency.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../docs/implementation/features/F29.md), [F31](../../docs/implementation/features/F31.md), [F33](../../docs/implementation/features/F33.md), [F77](../../docs/implementation/features/F77.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Replicated schedules and single/coherent-cut histories: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Fenced majority and labeled stale mode hold across partition; incomparable cross-group cut cannot look current.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Independent integration oracles (R082)

Commit a transfer A:7→5 and B:3→5. Read at complete old or new cut and require total 10. When only A applied, strong coordinated read must not return total 8. Locally available frontier alone does not certify distributed completeness.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M43-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m43-001), [M50-005](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-005).

Replay one cross-range transfer with both valid end states and then exclude one range from coordinated read evidence without changing the coordinator terminal record. Compare against a list of independently authorized complete decision cuts: no partial state may match. Do not claim serializability from passing visibility-only fixtures.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-016](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-016).

Tag expected result by the explicit read guarantee from adopted consistency record. At decision D with one shard not applied, deny a completed strong cut even when local reads are individually valid. An explicitly qualified stale-control result has its own different envelope and cannot fill the strong row of the evidence matrix.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Independent oracle tracks one multi-range set (p=3,q=8), then new (p=4,q=7). Simulate verified complete historic cut and a later strong cut, plus half-applied (4,8) control. Admitted successful results preserve sum 11 and exact decided pair; partial may wait or refuse, never return sum 12 as exact.

## Paired interface R090 · E07

[Integration rule E07](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e07) · [Counterpart](../../tests/integration/frontier_and_membership.contract.md).

E07 visibility half paired with frontier_and_membership: independent expected logical pairs k2=2,k12=8 before D and k2=4,k12=6 after D. Require all entitled observations at admitted qualified cut to be one exact pair, not merely sum 10. The replaced-incarnation witness cannot yield successful D read even if it serves those same rows; evidence failure distinct from wrong value. Emit requested vs admitted cut and ordered typed result.

## Implementation acceptance R095-TESTS-16

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B16 setup: qualified transfer changes A=7,B=3→A=6,B=4 under one DT1 decision. Interrupt after durable decision with only B applied, test resolve and exact coordinated read independently: resolve can report decision, read cannot report corrupt mixed A=7,B=4 or complete new view. Preserve prepared A until verified apply; emit position and decision closure before the stable positive read (6,4).

## End-to-end schedule R098-V04-3

[Implementation schedule V04](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v04) · [Step 1](../../tests/integration/frontier_and_membership.contract.md#end-to-end-schedule-r098-v04-1) · [Step 2](../../tests/fault/distributed_prepared_recovery.contract.md#end-to-end-schedule-r098-v04-2). Documentary acceptance only; not executed.

V04 independent observable: decision resolve D is separate from strong read. Old admitted cut returns (7,3); verified complete post-D returns (6,4); half-application (6,3) or stale-incarnation read cannot succeed as complete. Measure expected pair, exact range coverage and proof of closure independently, and release only resolved read resources and applicable intent charges.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R098-V04-3 sign-off compares independent exact pairs (7,3) at old cut and (6,4) only after proved complete D in the same admitted DT1/provider tuple. Attempted half-apply (6,3) or stale incarnation cannot yield strong completion; decision resolution can remain known independently. Without full applied-participant and read-publication observation classify Incomplete, not atomic visibility from aggregate sum.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require verified topology and owner cut proof from samueldb-distributed/src/query.rs with same transaction authority from samueldb-distributed/src/transaction.rs. Define independent old/new cross-range pairs before participant actions, then record decision, application, membership and qualified read cut in order. Coordinator/release review consumes each evidence separately; missing closed range or application witness blocks strong visibility, not claim by local quorum label.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R098-V04-3: known D without current application closure must not yield complete strong read. Reached mixed pair (6,3) or stale-incarnation proof accepted as complete is Fail; missing per-source cut/decision witness is Incomplete. Preserve independent prior (7,3) and complete (6,4) scope fixtures, cleanup read staging but retain unresolved intents; rerun same qualified synthetic topology with current term evidence.

## Master clause reconciliation R119 M43-008

[Pinned master clause M43-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2864-L2864) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m43-008). Reviewed-partial; design only, runtime NotRun.

Failover fixture owner preserves original decision and exact matching apply evidence from old leader, then reopens serving under separately authorized current term. Old leader's authenticated prior decision may remain resolvable without allowing that leader to issue new write or read authority. Strong read at new serving scope requires current full cut proof, not proximity or retained old receipt; verify versioned decision continuity and no duplicated effect independently.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later DT1 named coordinated read cut. Distributed transaction and query owners must jointly prove matching unknown/terminal/apply/read states; R098-V04-3's half-apply cannot be admitted as exact. With missing source closure, refuse/wait only under declared profile, not local same-total fallback. Requalify current membership, routed ranges, term/config and actual provider tuple; one DT1 proof does not qualify general serializability.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Consume independently authenticated result of samueldb-distributed/src/transaction.rs and read completeness via samueldb-distributed/src/query.rs, not invented local peer counters or test-driven root writes. If one verified apply missing while D terminal exists, observe strong-read refusal or wait without rewriting D. A positive complete fixture makes exactly one coherent new pair, with separate decision and visibility reports.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK22 later DT1 packet: independent pair (7,3) at old cut, exact (6,4) after both applications; known decision with partial (6,3) remains insufficient for strong complete read. Preserve enrolled participant identity/incarnation, scope and closure witness separately from local offsets. No half-apply output or transport-only verified conclusion, no dependency on this for first local G1-V proof. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/distributed_consistency.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R125 | Review section |
| Observability | L67: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Rust contract: tests/integration/distributed_consistency.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-270549099392CEDA42F6-813FFB0E44 | 12 | requirement_group |
| REQ-270549099392CEDA42F6-6D2BA34116 | 17 | requirement_group |
| TEST-270549099392CEDA42F6-A2E94225D0 | 22 | evidence_group |
| TEST-270549099392CEDA42F6-A7E75369AE | 67 | evidence_group |
| TEST-270549099392CEDA42F6-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R087; L48: Independent oracle tracks one multi-range set (p=3,q=8), then new (p=4,q=7). Simulate verified complete historic cut and a later strong cut, plus half-applied (4,8) control. Admitted successful results preserve sum 11 and exact decided pair; partial may wait or refuse, never return sum 12 as exact. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-270549099392CEDA42F6-813FFB0E44, REQ-270549099392CEDA42F6-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R126; L102: Consume independently authenticated result of samueldb-distributed/src/transaction.rs and read completeness via samueldb-distributed/src/query.rs, not invented local peer counters or test-driven root writes. If one verified apply missing while D terminal exists, observe strong-read refusal or wait without rewriting D. A positive complete fixture makes exactly one coherent new pair, with separate decision and visibility reports.; existing IDs TEST-270549099392CEDA42F6-D1764D4AC7 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: R098-V04-3: known D without current application closure must not yield complete strong read. Reached mixed pair (6,3) or stale-incarnation proof accepted as complete is Fail; missing per-source cut/decision witness is Incomplete. Preserve independent prior (7,3) and complete (6,4) scope fixtures, cleanup read staging but retain unresolved intents; rerun same qualified synthetic topology with current term evidence. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R131; L108: VPK22 later DT1 packet: independent pair (7,3) at old cut, exact (6,4) after both applications; known decision with partial (6,3) remains insufficient for strong complete read. Preserve enrolled participant identity/incarnation, scope and closure witness separately from local offsets. No half-apply output or transport-only verified conclusion, no dependency on this for first local G1-V proof. NotRun.; existing IDs TEST-270549099392CEDA42F6-D1764D4AC7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-270549099392CEDA42F6-813FFB0E44, REQ-270549099392CEDA42F6-6D2BA34116 and existing verification identifiers TEST-270549099392CEDA42F6-D1764D4AC7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic coherent-cut histories and distributed decision/application split.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [query.contract.md](../../crates/samueldb-distributed/src/query.contract.md) · [transaction.contract.md](../../crates/samueldb-distributed/src/transaction.contract.md).

### Normative behaviour and paired acceptance

**REQ-270549099392CEDA42F6-R154-01.** Harness MUST assert coordinated reads never report a mixed visible cut after a committed decision.

**TEST-270549099392CEDA42F6-R154-01 (NotRun; verifies REQ-270549099392CEDA42F6-R154-01).** NotRun — Transfer 4 from left 9 to right 1; apply only left (5,1); complete strong view may show (9,1) or (5,5), never (5,1).

**REQ-270549099392CEDA42F6-R154-02.** Harness MUST separately report decision evidence and read evidence.

**TEST-270549099392CEDA42F6-R154-02 (NotRun; verifies REQ-270549099392CEDA42F6-R154-02).** NotRun — Decision T proves commit while required participant apply witness is absent; resolve reports decision, strong read remains incomplete.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Independent cut oracle holds a vector of group position and membership generation. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F29.md](../../docs/implementation/features/F29.md) · [F31.md](../../docs/implementation/features/F31.md) · [F33.md](../../docs/implementation/features/F33.md) · [F77.md](../../docs/implementation/features/F77.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md).

**REQ-270549099392CEDA42F6-R193-01.** An incomparable multi-group frontier MUST not be silently advertised as one Strong/current scalar snapshot.

**TEST-270549099392CEDA42F6-R193-01 (NotRun; verifies REQ-270549099392CEDA42F6-R193-01).** Given cut A=(g1:5,g2:1) and B=(g1:4,g2:2), neither dominates; query requiring common verified frontier cannot use max positions assembled from unrelated cuts. Minority Strong refuses; authorized stale output labeled with actual cut. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified distributed read profile, cross-group frontier and membership proof..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

DIST-CUT0 complete per-source coverage and pinned query-cut candidate. New independently proposed verification-only attachment: existing source tests/integration/distributed_consistency.rs as one private child module of crates/samueldb-distributed/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector dist-cut0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/distributed_consistency.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-distributed/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-distributed/src/lib.contract.md) · [275-p028-shard-split-merge.md](../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-270549099392CEDA42F6-R196-01.** Exact all-source vector MUST qualify only complete fixture candidate; partial source or unrelated cut cannot yield complete result.

**TEST-270549099392CEDA42F6-R196-01 (NotRun; verifies REQ-270549099392CEDA42F6-R196-01).** NotRun: DC0-02 A expected40/B60, evidence A40/B59 cannot Fenced/Published; exact A40/B60 plus independent fixture markers gives candidate phase only. DC0-03 use complete matching source cut and terminal/drain markers to complete candidate, missing source cannot. Independent vector and phase oracle, no result rows/read authority. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** full distributed consistency/Strong read held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/distributed_consistency.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-DISTRIBUTED_CONSISTENCY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-270549099392CEDA42F6-R197-01.** Preserve exact approved role tests/integration/distributed_consistency.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-270549099392CEDA42F6-R197-01 (NotRun; verifies REQ-270549099392CEDA42F6-R197-01).** RV197-APPROVAL: compare exact tests/integration/distributed_consistency.contract.md membership and scope VERIFY-DISTRIBUTED_CONSISTENCY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-270549099392CEDA42F6-R235-01.** Exact original registered private selected unit attachment, independent positive and negative synthetic reference fixtures, no real replication or distributed authority. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-270549099392CEDA42F6-R235-01 (NotRun in design; verifies REQ-270549099392CEDA42F6-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
