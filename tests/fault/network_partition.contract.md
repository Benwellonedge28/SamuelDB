---
document_id: "SDB-DOC-947A64C75401E5F47FBF"
title: "Rust contract: tests/fault/network_partition.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/fault/network_partition.rs"
contract_level: 5
design_path: "tests/fault/network_partition.contract.md"
implementation_path: "tests/fault/network_partition.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-947A64C75401E5F47FBF-813FFB0E44","REQ-947A64C75401E5F47FBF-6D2BA34116","REQ-947A64C75401E5F47FBF-R154-01","REQ-947A64C75401E5F47FBF-R154-02","REQ-947A64C75401E5F47FBF-R193-01","REQ-947A64C75401E5F47FBF-R196-01","REQ-947A64C75401E5F47FBF-R197-01"]
test_ids: ["TEST-947A64C75401E5F47FBF-A2E94225D0","TEST-947A64C75401E5F47FBF-FAA3E4B4D5","TEST-947A64C75401E5F47FBF-26A923AB66","TEST-947A64C75401E5F47FBF-R154-01","TEST-947A64C75401E5F47FBF-R154-02","TEST-947A64C75401E5F47FBF-R193-01","TEST-947A64C75401E5F47FBF-R196-01","TEST-947A64C75401E5F47FBF-R197-01"]
referenced_requirement_ids: ["F29","F30","F31","F33","P099"]
prior_document_sha256: "f7a622a52b0f49dc042a44ffec21c6e118b93fe68c0193d3991ae74cf2a58bc4"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dc0d942d25512cd1a79e6fa41959806884e00a45ae6c9640dea078216b1ccca0"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-947A64C75401E5F47FBF-813FFB0E44","REQ-947A64C75401E5F47FBF-6D2BA34116"],"dependency":["TEST-947A64C75401E5F47FBF-26A923AB66"],"verification":["TEST-947A64C75401E5F47FBF-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-947A64C75401E5F47FBF-R154-01","test":"TEST-947A64C75401E5F47FBF-R154-01","status":"NotRun"},{"requirement":"REQ-947A64C75401E5F47FBF-R154-02","test":"TEST-947A64C75401E5F47FBF-R154-02","status":"NotRun"},{"requirement":"REQ-947A64C75401E5F47FBF-R193-01","test":"TEST-947A64C75401E5F47FBF-R193-01","status":"NotRun"},{"requirement":"REQ-947A64C75401E5F47FBF-R196-01","test":"TEST-947A64C75401E5F47FBF-R196-01","status":"NotRun"},{"requirement":"REQ-947A64C75401E5F47FBF-R197-01","test":"TEST-947A64C75401E5F47FBF-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified consensus membership/election and strong read/write provider."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual network partition fault and writable membership remain held."}
approved_design_scopes: ["VERIFY-NETWORK_PARTITION: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/fault/network_partition.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/fault/network_partition.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../docs/implementation/features/F29.md), [F30](../../docs/implementation/features/F30.md), [F31](../../docs/implementation/features/F31.md), [F33](../../docs/implementation/features/F33.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Injected network scheduler partition and majority-fence test: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Isolate former leader; new minority rejects strong reads/writes and does not decide prepared outcomes.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Per-source shard copy convergence (R077)

Merge from A at fence 13 and B at 200, with B durable 200 but applied 199; refuse map cutover. B's ordered authenticated no-effect at 200 can complete only after durable apply. Move key 49→50 across split; omit tombstone or its coverage and refuse. Crash after staged apply before ACK, replay once, keep target non-serving until map publish.

## Executable examples and independent proof boundaries (R081)

After enrollment and prepare, isolate the current decision path and expire local wait. Preserve in-doubt or unavailable, never synthesize abort. A stale leader's message cannot override a verified terminal disposition from current authority.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M43-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m43-001).

Before inducing a synthetic loss of quorum, pin an admitted strong read reference and a prepared operation. After the cut, score strong-resume and decision-resolution evidence separately; do not permit local monotonic clocks or merely reachable minority to manufacture stale-mode or terminal abort. Require independent proof for any explicitly qualified stale read path and never use it as strong-path success.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Drive a three-member synthetic authority into isolated subsets {A} and {B,C}, recording current admitted configuration and previously valid role of A. Read/commit candidate through A after fencing must not gain a fresh strong cut or successful decision. Healthy B,C control tests only exact proof under valid current authority; freeze membership until the fixture ends and compare recorded traffic to schedule, not sleep duration.

## Paired interface R091 · L03

[Integration rule L03](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l03) · [Counterpart](../../tests/fault/distributed_prepared_recovery.contract.md).

L03 fencing half: isolated B with prepare and no usable proof cannot abort or release locks from timeout. During partition strong coordinated visibility waits/refuses. Reconnect under exact current participant authority to apply committed proof once; same offsets under stale incarnation refuse. Record transport, authority and effect sequence.

## Implementation acceptance R094-TESTS-14

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A14 condition: admitted distributed fixture partitions minority peer during a strong coordinated read. Interrupt after peer reports locally readable stale row B but before verified global read cut. Return Unavailable/in-doubt visibility rather than exact completed data; release private row staging, preserve prepared obligations as required. Positive independent majority proof only when matching cut and apply can qualify. Emit network schedule and authority membership separately.

## End-to-end schedule R101-V04-2

[Implementation schedule V04](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v04) · [Step 1](../../examples/distributed/src/main.contract.md#end-to-end-schedule-r101-v04-1) · [Step 3](../../tests/integration/distributed_faults.contract.md#end-to-end-schedule-r101-v04-3). Documentary acceptance only; not executed.

V04 controlled fault: after coordinator terminal known, isolate previous B incarnation before local apply, then allow new B reachability without exact qualified transfer evidence. No local elapsed timeout abort or fabricated application. Restore independently valid current participant apply path in control; preserve prepared/transfer obligations, release only transient transport work. NotRun.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V04-2 record same deterministic provider/scheduler build, injected connectivity cut and exact B-incarnation handoff evidence relative to verified decision. Independent observer must find no pre-transfer B application or timer-driven Abort; positive current matching proof allows progress. Missing isolation or old/new incarnation barrier observation is Incomplete, not proof that failover succeeded.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require qualified deterministic topology plus samueldb-distributed/src/consensus.rs and samueldb-distributed/src/transaction.rs to expose scoped decision/participant observations before scheduling the synthetic partition. Order current enrollment, prepare, named reachability cut, new authority proof and read barrier. Distributed consistency consumes distinct committed/application witnesses; missing partition delivery or incarnation evidence blocks signal, never fabricates a local abort.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R101-V04-2: B connectivity without qualified incarnation transfer may remain in-doubt or unavailable, not fabricate terminal effects. Observed stale or timeout-induced local Abort/Commit is Fail; missed partition gate/decision proof observation is Incomplete, and unsupported topology remains unrun. Preserve ordered synthetic transport and authoritative proof trace; clean only ephemeral connections and rerun isolated replica set with same exact schedule.

## Master clause reconciliation R118 M43-002

[Pinned master clause M43-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2858-L2858) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m43-002). Reviewed-partial; design only, runtime NotRun.

For a verified current membership majority mutation case, construct explicit synthetic partition where old leader remains reachable by one client but lacks quorum. A strong write or exact read requiring current authority through that peer cannot be completed; previous verified cut may be read only under explicitly requested qualified stale profile. Log admitted configuration/quorum and effective read mode separately from transport reachability.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later deterministic distributed quorum and chosen read/transaction profile. Require admitted membership/term, named reachability cut and independent current authoritative decision/input closure before any claimed strong outcome. Missing proof produces unavailable/in-doubt without local abort or silent stale mode. Requalify topology, provider and current role under same evidence contract after changes; no production resilience from test trace.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The scripted synthetic transport reports reachability only; samueldb-distributed/src/consensus.rs and samueldb-cluster/src/topology.rs own qualifying current role/incarnation. Partition fixture may withhold admitted messages, not fabricate quorum votes or select a new leader by display label. Missing term/configuration and apply trace makes strong result unavailable or case Incomplete rather than stale fallback.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ10 reachability worksheet: scripted node group {A,B,C}; after current role A becomes isolated from {B,C}, cease strong completion owned by A and never decide prepared outcomes from its local timer. Separate positive qualified current majority proof, minority unavailable and an independently requested stale profile where admitted. Preserve exact synthetic message schedule and authority/cut evidence independent of transport health labels. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L69: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L65: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Rust contract: tests/fault/network_partition.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-947A64C75401E5F47FBF-813FFB0E44 | 12 | requirement_group |
| REQ-947A64C75401E5F47FBF-6D2BA34116 | 17 | requirement_group |
| TEST-947A64C75401E5F47FBF-A2E94225D0 | 22 | evidence_group |
| TEST-947A64C75401E5F47FBF-FAA3E4B4D5 | 65 | evidence_group |
| TEST-947A64C75401E5F47FBF-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Drive a three-member synthetic authority into isolated subsets {A} and {B,C}, recording current admitted configuration and previously valid role of A. Read/commit candidate through A after fencing must not gain a fresh strong cut or successful decision. Healthy B,C control tests only exact proof under valid current authority; freeze membership until the fixture ends and compare recorded traffic to schedule, not sleep duration. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-947A64C75401E5F47FBF-813FFB0E44, REQ-947A64C75401E5F47FBF-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R128; L100: The scripted synthetic transport reports reachability only; samueldb-distributed/src/consensus.rs and samueldb-cluster/src/topology.rs own qualifying current role/incarnation. Partition fixture may withhold admitted messages, not fabricate quorum votes or select a new leader by display label. Missing term/configuration and apply trace makes strong result unavailable or case Incomplete rather than stale fallback.; existing IDs TEST-947A64C75401E5F47FBF-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R114; L82: R101-V04-2: B connectivity without qualified incarnation transfer may remain in-doubt or unavailable, not fabricate terminal effects. Observed stale or timeout-induced local Abort/Commit is Fail; missed partition gate/decision proof observation is Incomplete, and unsupported topology remains unrun. Preserve ordered synthetic transport and authoritative proof trace; clean only ephemeral connections and rerun isolated replica set with same exact schedule. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R132; L106: VQ10 reachability worksheet: scripted node group {A,B,C}; after current role A becomes isolated from {B,C}, cease strong completion owned by A and never decide prepared outcomes from its local timer. Separate positive qualified current majority proof, minority unavailable and an independently requested stale profile where admitted. Preserve exact synthetic message schedule and authority/cut evidence independent of transport health labels. NotRun.; existing IDs TEST-947A64C75401E5F47FBF-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-947A64C75401E5F47FBF-813FFB0E44, REQ-947A64C75401E5F47FBF-6D2BA34116 and existing verification identifiers TEST-947A64C75401E5F47FBF-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded synthetic network scheduler with majority-fence and map cutover witnesses.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [partition.contract.md](../../crates/samueldb-distributed/src/partition.contract.md) · [membership.contract.md](../../crates/samueldb-cluster/src/membership.contract.md).

### Normative behaviour and paired acceptance

**REQ-947A64C75401E5F47FBF-R154-01.** Harness MUST distinguish stale isolated leader from qualified owner after network partition.

**TEST-947A64C75401E5F47FBF-R154-01 (NotRun; verifies REQ-947A64C75401E5F47FBF-R154-01).** NotRun — Partition leader A from B,C at term 12; require A strong writes denied even with locally durable log.

**REQ-947A64C75401E5F47FBF-R154-02.** Harness MUST check target non-serving before source apply/fence proof completes.

**TEST-947A64C75401E5F47FBF-R154-02 (NotRun; verifies REQ-947A64C75401E5F47FBF-R154-02).** NotRun — Move range [10,20) while source durable through index 51 but applied 50; refuse map activation.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use independently specified voter membership and messages delivered across cuts, no simulated wall-clock success criterion. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F29.md](../../docs/implementation/features/F29.md) · [F30.md](../../docs/implementation/features/F30.md) · [F31.md](../../docs/implementation/features/F31.md) · [F33.md](../../docs/implementation/features/F33.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md).

**REQ-947A64C75401E5F47FBF-R193-01.** A minority and a fenced previous leader MUST not publish a fresh strong decision.

**TEST-947A64C75401E5F47FBF-R193-01 (NotRun; verifies REQ-947A64C75401E5F47FBF-R193-01).** Three voters abc; cut a from bc after election by bc at new generation; attempt strong mutation at a and observe zero decided writes. Prepare state remains unresolved without authoritative quorum-backed decision. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified consensus membership/election and strong read/write provider..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

JOINT-COUNT0 synthetic partition evidence count only, no actual network election. New independently proposed verification-only attachment: existing source tests/fault/network_partition.rs as one private child module of crates/samueldb-cluster/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector joint-count0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/fault/network_partition.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-cluster/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-cluster/src/lib.contract.md) · [216-p023-prepared-membership-takeover.md](../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-947A64C75401E5F47FBF-R196-01.** Old and new fixture majority counts MUST both pass and stale incarnation never counts.

**TEST-947A64C75401E5F47FBF-R196-01 (NotRun; verifies REQ-947A64C75401E5F47FBF-R196-01).** NotRun: JC-01 old A,B,C/new C,D,E, affirmative A,B,D gives (2/3,1/3) false; A,C,D gives (2/3,2/3) true. Substitute C old incarnation and recompute, not accepted current C. Independent count and fixed topology epoch; no true quorum proof or election. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual network partition fault and writable membership remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/fault/network_partition.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-NETWORK_PARTITION. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-947A64C75401E5F47FBF-R197-01.** Preserve exact approved role tests/fault/network_partition.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-947A64C75401E5F47FBF-R197-01 (NotRun; verifies REQ-947A64C75401E5F47FBF-R197-01).** RV197-APPROVAL: compare exact tests/fault/network_partition.contract.md membership and scope VERIFY-NETWORK_PARTITION with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected local implementation evidence

Implemented exact private attachment. Actual both_majorities_and_incarnation_are_independent fixture verified exact independent (2/3,1/3), (2/3,2/3), stale C (1/3,1/3), release. Selected local tests passed; no actual partition or election.
