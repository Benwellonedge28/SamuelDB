---
document_id: "SDB-DOC-31CB1D9DCB3AF8E62146"
title: "Rust contract: tests/fault/replica_failure.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/fault/replica_failure.rs"
contract_level: 5
design_path: "tests/fault/replica_failure.contract.md"
implementation_path: "tests/fault/replica_failure.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-31CB1D9DCB3AF8E62146-813FFB0E44","REQ-31CB1D9DCB3AF8E62146-6D2BA34116","REQ-31CB1D9DCB3AF8E62146-R154-01","REQ-31CB1D9DCB3AF8E62146-R154-02","REQ-31CB1D9DCB3AF8E62146-R193-01","REQ-31CB1D9DCB3AF8E62146-R196-01","REQ-31CB1D9DCB3AF8E62146-R197-01"]
test_ids: ["TEST-31CB1D9DCB3AF8E62146-A2E94225D0","TEST-31CB1D9DCB3AF8E62146-5C3208C2F6","TEST-31CB1D9DCB3AF8E62146-28E4535CA7","TEST-31CB1D9DCB3AF8E62146-R154-01","TEST-31CB1D9DCB3AF8E62146-R154-02","TEST-31CB1D9DCB3AF8E62146-R193-01","TEST-31CB1D9DCB3AF8E62146-R196-01","TEST-31CB1D9DCB3AF8E62146-R197-01"]
referenced_requirement_ids: ["F29","F30","F75"]
prior_document_sha256: "73e88db46e182fc7db206cef8fd591b7a45253b94fcf8ac66c51a3085bbd8dfd"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef183c3146f570d27bd3139d198992011dbcfdb838a0912e8e78e2f8f46e987b"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-31CB1D9DCB3AF8E62146-813FFB0E44","REQ-31CB1D9DCB3AF8E62146-6D2BA34116"],"dependency":["TEST-31CB1D9DCB3AF8E62146-28E4535CA7"],"verification":["TEST-31CB1D9DCB3AF8E62146-28E4535CA7"]}}
paired_requirement_tests: [{"requirement":"REQ-31CB1D9DCB3AF8E62146-R154-01","test":"TEST-31CB1D9DCB3AF8E62146-R154-01","status":"NotRun"},{"requirement":"REQ-31CB1D9DCB3AF8E62146-R154-02","test":"TEST-31CB1D9DCB3AF8E62146-R154-02","status":"NotRun"},{"requirement":"REQ-31CB1D9DCB3AF8E62146-R193-01","test":"TEST-31CB1D9DCB3AF8E62146-R193-01","status":"NotRun"},{"requirement":"REQ-31CB1D9DCB3AF8E62146-R196-01","test":"TEST-31CB1D9DCB3AF8E62146-R196-01","status":"NotRun"},{"requirement":"REQ-31CB1D9DCB3AF8E62146-R197-01","test":"TEST-31CB1D9DCB3AF8E62146-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified replica transport, trusted scoped frontier and repair owner."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"real damage detection and repair provider held."}
approved_design_scopes: ["VERIFY-REPLICA_FAILURE: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/fault/replica_failure.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/fault/replica_failure.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../docs/implementation/features/F29.md), [F30](../../docs/implementation/features/F30.md), [F75](../../docs/implementation/features/F75.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Replica death/corruption and qualified repair validation: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Break one proven redundant copy and accept repair only with matching scoped verified frontier; reject contradictory source.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact stale reads across topology changes (R071)

A epoch 7 releases page 1 at cut 97 then buffers page 2. Advance map to epoch 8 and B with numeric applied 97 but another incarnation. Suppress buffered page and success footer. New stale query at 97 needs current-map approved retained lineage even if old A still holds the exact bytes.

## Scoped compatibility and fault schedules (R082)

Create matching candidate copy for incarnation I and retire I in favor of I+1 on separate qualified path. Reuse the old local position under I+1 without a verified mapping; reject it as repair evidence even when payload digests coincide. Record source verification and authoritative install barrier as distinct phase observations.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Verify replacement source for scope S at anchor cut 8, then race root adoption and competing cut 9 before installation. Cut 8's verified bytes do not authorize install into the new root. Reacquire qualified evidence independently and prove recovery of the named cut, preserving nonreclaimed original object for failed install. Emit checked authority/fence/evidence identities, never a raw storage path.

## Paired interface R092 · V03

[Integration rule V03](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v03) · [Counterpart](../../tests/integration/repartitioning_maintenance_and_signals.contract.md).

V03 exact repair half paired with repartitioning_maintenance_and_signals: prepare replica R from old route generation M7 at applied source ordinal 10. New approved topology M8 moves key 49 by exact route proof. Without rebind of replica evidence and required tombstone/application coverage, reject target Ready despite matched latest payloads on read back. Emit source, route, object and applied-certificate identity independently.

## Implementation acceptance R095-TESTS-11

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B11 setup: qualified source S with root generation 8, repair candidate exact byte copy, target install expecting G8. Interrupt before install by advancing target to G9. Candidate refuses stale install without touching G9 or relabelling candidate as repair success. Preserve evidence and unlink private stage only if exact authorized cleanup. Record source verification and install CAS independently.

## End-to-end schedule R101-V07-2

[Implementation schedule V07](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v07) · [Step 1](../../examples/backup_restore/src/main.contract.md#end-to-end-schedule-r101-v07-1) · [Step 3](../../tests/integration/hardware_recovery.contract.md#end-to-end-schedule-r101-v07-3). Documentary acceptance only; not executed.

V07 controlled fault: proposed repair of missing C evidence uses older replica R with equivalent visible k=8 but lacks exact F lineage. Interrupt install after byte comparison, before trusted target publication. Refuse substitution and keep failed candidate/private original evidence until exact cleanup; do not use row equality to permit restore readiness. Positive separately verified exact C coverage and current target authority required. NotRun.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V07-2 attach matching replica/recovery build, exact original cut C and independently known authorized F expected lineage plus selected candidate identity. Matching k=8 alone cannot clear missing F or install target. Keep positive exact-C repair and rejected staging cleanup separately measured; missing candidate fence or current-authority evidence gives Incomplete, not successful recovery.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-distributed/src/recovery.rs and samueldb-distributed/src/routing.rs to match current proved shard identity under separately authorized synthetic topology before mounting target/repair clone. Verify source cut and membership before conditional adoption and separately track read readiness. Distributed recovery consumes exact source and applied/install evidence; missing generation, qualified source copy or adoption hook blocks same-cut repair without switching to older data.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R101-V07-2: old replica R with comparable k=8 but no original F evidence cannot install as exact C; successful Ready after reached wrong lineage is Fail. Unknown actual target-adopt check or missing exact source/expected F observer is Incomplete. Retain intact source evidence and private failed image, rerun controlled clone recovery with exact custody history, never alter original witness to make comparison pass.

## Master clause reconciliation R118 M43-004

[Pinned master clause M43-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2860-L2860) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m43-004). Reviewed-partial; design only, runtime NotRun.

Three independent comparison fixtures under admitted verifier: cut 40 versus 41 is NotComparable even if digests differ; same cut/scope, equal logical root, different valid physical envelopes is logical match; independently comparable complete authenticated mismatch is divergence requiring quarantine. No arbitrary bytes vote picks repair source. Signoff records exact cuts, verification evidence and no repair absent current same-cut authorized source.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified same-cut replica repair and current membership, not local G1-V runtime. Independent authoritative source cut, exact target incarnation/placement and required complete coverage must match at install. Missing source or ambiguous target authority blocks repair readiness and preserves candidate evidence instead of silently serving older readable replica. Requalify new topology/ownership through typed install and certified activation.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use separately admitted exact scoped repair in samueldb-replication/src/repair.rs and verification from samueldb-replication/src/verification.rs. Fault target cannot overwrite live replica directly, choose truth by replica count, or substitute a byte-equal wrong-incarnation source. Missing trusted membership/cut or named install barrier observer blocks readiness, preserving original object evidence and no direct promotion.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ09 candidate repair worksheet: independent committed source cut 40, copy R1 and target generation E7, then replacement E8 before install. Candidate bytes/digest may still be valid but stale install must refuse unless fresh qualified proof binds E8. Log source/candidate verification, latest target fence and install effects/receipt separately; clean only unreferenced staging under verified identity. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: tests/fault/replica_failure.rs | Review section |
| Recovery | L71: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L31: Scoped compatibility and fault schedules (R082) | Review section |
| Observability | L59: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Rust contract: tests/fault/replica_failure.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-31CB1D9DCB3AF8E62146-813FFB0E44 | 12 | requirement_group |
| REQ-31CB1D9DCB3AF8E62146-6D2BA34116 | 17 | requirement_group |
| TEST-31CB1D9DCB3AF8E62146-A2E94225D0 | 22 | evidence_group |
| TEST-31CB1D9DCB3AF8E62146-5C3208C2F6 | 59 | evidence_group |
| TEST-31CB1D9DCB3AF8E62146-28E4535CA7 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: Verify replacement source for scope S at anchor cut 8, then race root adoption and competing cut 9 before installation. Cut 8's verified bytes do not authorize install into the new root. Reacquire qualified evidence independently and prove recovery of the named cut, preserving nonreclaimed original object for failed install. Emit checked authority/fence/evidence identities, never a raw storage path. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-31CB1D9DCB3AF8E62146-813FFB0E44, REQ-31CB1D9DCB3AF8E62146-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R127; L94: Use separately admitted exact scoped repair in samueldb-replication/src/repair.rs and verification from samueldb-replication/src/verification.rs. Fault target cannot overwrite live replica directly, choose truth by replica count, or substitute a byte-equal wrong-incarnation source. Missing trusted membership/cut or named install barrier observer blocks readiness, preserving original object evidence and no direct promotion.; existing IDs TEST-31CB1D9DCB3AF8E62146-28E4535CA7 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R113; L76: R101-V07-2: old replica R with comparable k=8 but no original F evidence cannot install as exact C; successful Ready after reached wrong lineage is Fail. Unknown actual target-adopt check or missing exact source/expected F observer is Incomplete. Retain intact source evidence and private failed image, rerun controlled clone recovery with exact custody history, never alter original witness to make comparison pass. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R132; L100: VQ09 candidate repair worksheet: independent committed source cut 40, copy R1 and target generation E7, then replacement E8 before install. Candidate bytes/digest may still be valid but stale install must refuse unless fresh qualified proof binds E8. Log source/candidate verification, latest target fence and install effects/receipt separately; clean only unreferenced staging under verified identity. NotRun.; existing IDs TEST-31CB1D9DCB3AF8E62146-28E4535CA7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-31CB1D9DCB3AF8E62146-813FFB0E44, REQ-31CB1D9DCB3AF8E62146-6D2BA34116 and existing verification identifiers TEST-31CB1D9DCB3AF8E62146-28E4535CA7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Injected replica corruption/crash and independent same-frontier source verification.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [repair.contract.md](../../crates/samueldb-replication/src/repair.contract.md) · [verification.contract.md](../../crates/samueldb-replication/src/verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-31CB1D9DCB3AF8E62146-R154-01.** Harness MUST test repair only from qualified comparable source with complete required history.

**TEST-31CB1D9DCB3AF8E62146-R154-01 (NotRun; verifies REQ-31CB1D9DCB3AF8E62146-R154-01).** NotRun — Replica A damages extent at frontier 57; donor B valid at 56 but lacking required final record, repair denied.

**REQ-31CB1D9DCB3AF8E62146-R154-02.** Harness MUST record independent generation and logical verification before claiming repair completion.

**TEST-31CB1D9DCB3AF8E62146-R154-02 (NotRun; verifies REQ-31CB1D9DCB3AF8E62146-R154-02).** NotRun — Replace damaged encrypted extent with differently encrypted verified equivalent at exact frontier; verify logical root and owner proof, not ciphertext equality.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Model expected content/root and applied frontier from independently sealed replication evidence rather than repaired copy. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F29.md](../../docs/implementation/features/F29.md) · [F30.md](../../docs/implementation/features/F30.md) · [F75.md](../../docs/implementation/features/F75.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [repartitioning_maintenance_and_signals.contract.md](../integration/repartitioning_maintenance_and_signals.contract.md).

**REQ-31CB1D9DCB3AF8E62146-R193-01.** Repair MUST not select a contradictory or out-of-scope source merely because it is readable.

**TEST-31CB1D9DCB3AF8E62146-R193-01 (NotRun; verifies REQ-31CB1D9DCB3AF8E62146-R193-01).** Corrupt replica a's object in synthetic fixture, supply matching healthy b with required root evidence and stale c under a different frontier; compare recovered bytes only to independent expected object, c alone yields refusal. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified replica transport, trusted scoped frontier and repair owner..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

REPL-MODEL0 fixed scalar repair proof comparison, no actual replica repair. New independently proposed verification-only attachment: existing source tests/fault/replica_failure.rs as one private child module of crates/samueldb-replication/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector repl-model0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/fault/replica_failure.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-replication/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-replication/src/lib.contract.md) · [376-r056-follower-depth-contract.md](../../docs/implementation/376-r056-follower-depth-contract.md).

**REQ-31CB1D9DCB3AF8E62146-R196-01.** Exact attempt and expected evidence generation MUST finish only synthetic CatchUpVerified; stale attempt or changed evidence stays held.

**TEST-31CB1D9DCB3AF8E62146-R196-01 (NotRun; verifies REQ-31CB1D9DCB3AF8E62146-R196-01).** NotRun: RM-03 same incarnation/cut40 roots A/B mismatch, cut41 not comparable, same logical A different physical envelope matches; RM-05 expected attempt7/E, completion attempt6 or E+1 held, exact attempt7/E complete candidate CatchUpVerified not voter. Compare identity table and no repair write. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** real damage detection and repair provider held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/fault/replica_failure.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-REPLICA_FAILURE. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-31CB1D9DCB3AF8E62146-R197-01.** Preserve exact approved role tests/fault/replica_failure.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-31CB1D9DCB3AF8E62146-R197-01 (NotRun; verifies REQ-31CB1D9DCB3AF8E62146-R197-01).** RV197-APPROVAL: compare exact tests/fault/replica_failure.contract.md membership and scope VERIFY-REPLICA_FAILURE with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-31CB1D9DCB3AF8E62146-R235-01.** Exact original registered private selected unit attachment, independent positive and negative synthetic reference fixtures, no real replication or distributed authority. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-31CB1D9DCB3AF8E62146-R235-01 (NotRun in design; verifies REQ-31CB1D9DCB3AF8E62146-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
