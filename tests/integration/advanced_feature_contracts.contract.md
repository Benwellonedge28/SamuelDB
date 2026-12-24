---
document_id: "SDB-DOC-632F826B173B0EFA7F05"
title: "Rust contract: tests/integration/advanced_feature_contracts.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "tests/integration/advanced_feature_contracts.rs"
contract_level: 5
design_path: "tests/integration/advanced_feature_contracts.contract.md"
implementation_path: "tests/integration/advanced_feature_contracts.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-632F826B173B0EFA7F05-813FFB0E44","REQ-632F826B173B0EFA7F05-6D2BA34116","REQ-632F826B173B0EFA7F05-R154-01","REQ-632F826B173B0EFA7F05-R154-02","REQ-632F826B173B0EFA7F05-R193-01","REQ-632F826B173B0EFA7F05-R196-01","REQ-632F826B173B0EFA7F05-R197-01"]
test_ids: ["TEST-632F826B173B0EFA7F05-A2E94225D0","TEST-632F826B173B0EFA7F05-A7E75369AE","TEST-632F826B173B0EFA7F05-73CFC5ACB1","TEST-632F826B173B0EFA7F05-R154-01","TEST-632F826B173B0EFA7F05-R154-02","TEST-632F826B173B0EFA7F05-R193-01","TEST-632F826B173B0EFA7F05-R196-01","TEST-632F826B173B0EFA7F05-R197-01"]
referenced_requirement_ids: ["F65","F66","F67","F68","F69","F70","F71","P099"]
prior_document_sha256: "6f91da3b74425dd24d63c50ea04f3aeae7c752ce6323925c3971b4977b54ce73"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1fe696b1f4a14f0deb42d58d988b9e76d7acda62df5bddbc8cf37b72eba3c248"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-632F826B173B0EFA7F05-813FFB0E44","REQ-632F826B173B0EFA7F05-6D2BA34116"],"dependency":["TEST-632F826B173B0EFA7F05-73CFC5ACB1"],"verification":["TEST-632F826B173B0EFA7F05-73CFC5ACB1"]}}
paired_requirement_tests: [{"requirement":"REQ-632F826B173B0EFA7F05-R154-01","test":"TEST-632F826B173B0EFA7F05-R154-01","status":"NotRun"},{"requirement":"REQ-632F826B173B0EFA7F05-R154-02","test":"TEST-632F826B173B0EFA7F05-R154-02","status":"NotRun"},{"requirement":"REQ-632F826B173B0EFA7F05-R193-01","test":"TEST-632F826B173B0EFA7F05-R193-01","status":"NotRun"},{"requirement":"REQ-632F826B173B0EFA7F05-R196-01","test":"TEST-632F826B173B0EFA7F05-R196-01","status":"NotRun"},{"requirement":"REQ-632F826B173B0EFA7F05-R197-01","test":"TEST-632F826B173B0EFA7F05-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified branching, incremental view and privacy accounting profiles independently."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual branch publication, materialized view and privacy accounting held."}
approved_design_scopes: ["VERIFY-ADVANCED_FEATURE_CONTRACTS: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/advanced_feature_contracts.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/advanced_feature_contracts.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** [35-advanced-features-work-packages](../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F65](../../docs/implementation/features/F65.md), [F66](../../docs/implementation/features/F66.md), [F67](../../docs/implementation/features/F67.md), [F68](../../docs/implementation/features/F68.md), [F69](../../docs/implementation/features/F69.md), [F70](../../docs/implementation/features/F70.md), [F71](../../docs/implementation/features/F71.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Synthetic advanced profiles and cross-feature receipt fixture: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Branch mutation cannot become parent, exact view retraction matches full recompute, repeated privacy identity does not recharge.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Independent integration oracles (R082)

Compose two declared optional capabilities with shared prerequisites, then remove an essential prerequisite for only one. The admitted capability must retain exact reference behavior, the missing capability must explicitly refuse before effects, and negotiation cannot silently activate an analogous weaker operation. Record per-feature outcomes separately.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M46-002](../../docs/implementation/414-r083-master-clause-contract-audit.md#m46-002).

Require a benchmark preflight fixture describing PostgreSQL relational, SQLite embedded, DuckDB analytics, RocksDB key-value and Neo4j graph as candidate workload pairings, not verified winners. Each exact pair admits only an independently specified query/output oracle, configuration and equivalent requested guarantees. Reject a durable SamuelDB graph write compared with a different engine's volatile analytics scan and report no comparative result.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M33-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m33-001), [M34-004](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m34-004), [M39-007](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-007).

A named bounded reference case records requirement ID, invariant, assumptions, qualified profile and positive/negative vectors. Bootstrap manifest cannot appear complete if it covers the positive case only. Inject unsupported requirement/profile and require explicitly unqualified verdict; do not count a design index or a prose example as automatic enablement.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Assemble minimal profile evidence manifest containing descriptor versions, required capabilities and proof kind. Remove only one optional prerequisite from a candidate and assert unqualified status for that profile while already qualified independent operations preserve behavior. No passing dissimilar feature can fill named missing gate.

## Paired interface R092 · V06

[Integration rule V06](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v06) · [Counterpart](../../crates/samueldb-testkit/src/lib.contract.md).

V06 gate half paired with testkit/lib: propose a capability matrix with separately typed documentary reference, simulated and admissible runtime evidence. Individual math or deterministic fixture proof cannot satisfy missing target/provider gate. Negative case uses a real-looking report of same test under different profile tuple; positive control qualifies only exact matching proof type/version. Emit matrix and missing gate.

## Implementation acceptance R097-TESTS-08

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D08 positive: separately qualified exact search and local typed read share a tested exact numeric carrier but retain distinct capability tuples. Negative remove only search completion proof; regular authorized typed read control continues, search cannot claim a partial list. Cleanup releases only the search's private staging, retaining unrelated handle. Emit verdict by scope/profile and proof kind, not aggregate sample success.

## End-to-end schedule R101-V02-3

[Implementation schedule V02](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v02) · [Step 1](../../crates/samueldb-testkit/src/lib.contract.md#end-to-end-schedule-r101-v02-1) · [Step 2](../../crates/samueldb-testkit/src/contract_lint.contract.md#end-to-end-schedule-r101-v02-2). Documentary acceptance only; not executed.

V02 independent observable: exact inventory control satisfies only the inventory row; cloned candidate with correct count but missing build companion never qualifies its target, and successful synthetic verdict remains synthetic even when all labels match. Compare tuple IDs, type of proof and actual activation count zero without missing predicate; report incomplete prerequisites instead of broad readiness. NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R101-V02-3 sign-off aligns exact build, target, features and expected file map, including independently checked absent build companion in the negative control. Separate positive exact inventory from synthetic fixture observation and runtime evidence: none may replace another. Missing eligibility/activation observation is Incomplete rather than scope qualified from counts alone.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Wire the composite acceptance target only after samueldb-core/src/capability.rs and samueldb-testkit/src/fixtures.rs evidence can identify each exact advertised requirement independently. Freeze fixture record and positive/missing-prerequisite matrix, then qualify or skip every capability without promoting synthetic evidence. Release readiness consumes per-feature results; unknown feature or missing negative hook blocks that feature row rather than forcing unrelated module enablement.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R101-V02-3: independently verified inventory-only evidence is expected to leave runtime not qualified, and equal file counts with missing companion must not satisfy build inventory. Reached capability promotion on such evidence is Fail; missing profile tuple or activation observation is Incomplete, unimplemented runtime NotRun. Preserve independent evidence-kind records; rerun exact approved target with legitimate proof, never promote a documentary run.

## Master clause reconciliation R118 M49-005

[Pinned master clause M49-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2963-L2963) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m49-005). Reviewed-partial; design only, runtime NotRun.

For integration CI, require evidence of actual test target discovery against exact feature matrix plus one permitted and one required-refusal path for a qualified optional capability. Detect a zero-discovered-test or skipped mandatory fixture result despite command exit zero; it supplies no integration coverage. Report locked build/test target, expected cases and observed egress/effects separately, without promoting a passing unrelated profile.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release evidence here is matrix-scoped, not one cumulative readiness stamp. Build/release owner needs exact per-profile dependencies and required authority/fixture observations before aggregating actual supported capabilities. One missing feature witness remains NotRun/Incomplete or explicitly unsupported while qualified independent controls remain unchanged. Requalify affected row after revision or provider change; no synthetic control implies all features.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Read declared feature scope through samueldb-core/src/capability.rs and proof type/fixture identity through samueldb-testkit/src/fixtures.rs; integration runner may compose approved paths but cannot stand in for profile provider, mark synthetic network/disk oracle as execution, or grant feature by a local dependency stub. Missing provider or scoped output witness blocks only corresponding advertised capability and reports exact incomplete evidence.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP15 release fork worksheet: exact local embedded target and optional profile have same apparent success text; remove one optional dependency proof only. Independent capability matrix expects local control preserved and optional feature unsupported/unqualified before provider calls. Retain target tuples, case discovery/outcomes and reason for incomplete evidence, never fill a missing lane using a pass at unrelated profile. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/advanced_feature_contracts.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L77: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Rust contract: tests/integration/advanced_feature_contracts.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: tests/integration/advanced_feature_contracts.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-632F826B173B0EFA7F05-813FFB0E44 | 12 | requirement_group |
| REQ-632F826B173B0EFA7F05-6D2BA34116 | 17 | requirement_group |
| TEST-632F826B173B0EFA7F05-A2E94225D0 | 22 | evidence_group |
| TEST-632F826B173B0EFA7F05-A7E75369AE | 67 | evidence_group |
| TEST-632F826B173B0EFA7F05-73CFC5ACB1 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R087; L48: Assemble minimal profile evidence manifest containing descriptor versions, required capabilities and proof kind. Remove only one optional prerequisite from a candidate and assert unqualified status for that profile while already qualified independent operations preserve behavior. No passing dissimilar feature can fill named missing gate. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-632F826B173B0EFA7F05-813FFB0E44, REQ-632F826B173B0EFA7F05-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R128; L102: Read declared feature scope through samueldb-core/src/capability.rs and proof type/fixture identity through samueldb-testkit/src/fixtures.rs; integration runner may compose approved paths but cannot stand in for profile provider, mark synthetic network/disk oracle as execution, or grant feature by a local dependency stub. Missing provider or scoped output witness blocks only corresponding advertised capability and reports exact incomplete evidence.; existing IDs TEST-632F826B173B0EFA7F05-73CFC5ACB1 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: R101-V02-3: independently verified inventory-only evidence is expected to leave runtime not qualified, and equal file counts with missing companion must not satisfy build inventory. Reached capability promotion on such evidence is Fail; missing profile tuple or activation observation is Incomplete, unimplemented runtime NotRun. Preserve independent evidence-kind records; rerun exact approved target with legitimate proof, never promote a documentary run. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R133; L108: VP15 release fork worksheet: exact local embedded target and optional profile have same apparent success text; remove one optional dependency proof only. Independent capability matrix expects local control preserved and optional feature unsupported/unqualified before provider calls. Retain target tuples, case discovery/outcomes and reason for incomplete evidence, never fill a missing lane using a pass at unrelated profile. NotRun.; existing IDs TEST-632F826B173B0EFA7F05-73CFC5ACB1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-632F826B173B0EFA7F05-813FFB0E44, REQ-632F826B173B0EFA7F05-6D2BA34116 and existing verification identifiers TEST-632F826B173B0EFA7F05-73CFC5ACB1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Advanced profile cross-feature harness records independently qualified branch, exact view and privacy release outcomes; synthetic input only.

Controlling and related design paths: [35-advanced-features-work-packages.md](../../docs/implementation/35-advanced-features-work-packages.md) · [F65.md](../../docs/implementation/features/F65.md) · [F66.md](../../docs/implementation/features/F66.md) · [F70.md](../../docs/implementation/features/F70.md).

### Normative behaviour and paired acceptance

**REQ-632F826B173B0EFA7F05-R154-01.** Feature harness MUST verify a branch mutation cannot implicitly alter its parent.

**TEST-632F826B173B0EFA7F05-R154-01 (NotRun; verifies REQ-632F826B173B0EFA7F05-R154-01).** NotRun: Fork parent cut P with value 3, write branch value 8, read parent separately; assert parent still 3 and branch 8, no parent commit.

**REQ-632F826B173B0EFA7F05-R154-02.** Removing one declared optional prerequisite MUST NOT silently weaken profile or disable an independently eligible capability.

**TEST-632F826B173B0EFA7F05-R154-02 (NotRun; verifies REQ-632F826B173B0EFA7F05-R154-02).** NotRun: Use two enabled synthetic advanced capabilities sharing core prerequisites, remove required view-profile evidence only; assert view refuses before effects and separately qualified branch still gives expected result.

### Applicability and remaining decisions

Per-feature receipts and negative controls remain separate; no shared Pass.

**Open before D4:** Specific production profile implementations and evidence are not yet verified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Distinct branch, incremental view, and privacy identity owners require separate acceptance; one passing feature cannot qualify others. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [35-advanced-features-work-packages.md](../../docs/implementation/35-advanced-features-work-packages.md) · [F65.md](../../docs/implementation/features/F65.md) · [F66.md](../../docs/implementation/features/F66.md) · [F67.md](../../docs/implementation/features/F67.md) · [F68.md](../../docs/implementation/features/F68.md) · [F69.md](../../docs/implementation/features/F69.md) · [F70.md](../../docs/implementation/features/F70.md) · [F71.md](../../docs/implementation/features/F71.md).

**REQ-632F826B173B0EFA7F05-R193-01.** A change on isolated branch MUST NOT be projected as a parent mutation.

**TEST-632F826B173B0EFA7F05-R193-01 (NotRun; verifies REQ-632F826B173B0EFA7F05-R193-01).** From parent x=5, branch x=8, compare parent 5 and branch 8 before explicit authorized merge. Separate view fixture contributions +3,+5 then retract +3 gives 5, verify full recompute independent of incremental logic; repeated one authorized privacy accounting ID must not recharge. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified branching, incremental view and privacy accounting profiles independently..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Pure exact migration/branch candidate mapping or merge proposal only. New independently proposed verification-only attachment: existing source tests/integration/advanced_feature_contracts.rs as one private child module of crates/samueldb-migration/src/branch_merge.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector mig-plan-v1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/advanced_feature_contracts.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-migration/Cargo.toml.contract.md) · [branch_merge.contract.md](../../crates/samueldb-migration/src/branch_merge.contract.md).

**REQ-632F826B173B0EFA7F05-R196-01.** A complete matching fixture branch proposal MUST remain distinct from parent publication, conflict never becomes accepted merge.

**TEST-632F826B173B0EFA7F05-R196-01 (NotRun; verifies REQ-632F826B173B0EFA7F05-R196-01).** NotRun: MP-08 base1 branch2 parent1→2; base1 branch1 parent3→3; both Deleted→Deleted; base1 branch2 parent3→Conflict; missing required parent state prevents plan. Independent literal field-by-field outcome and no target writable state. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual branch publication, materialized view and privacy accounting held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/advanced_feature_contracts.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-ADVANCED_FEATURE_CONTRACTS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-632F826B173B0EFA7F05-R197-01.** Preserve exact approved role tests/integration/advanced_feature_contracts.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-632F826B173B0EFA7F05-R197-01 (NotRun; verifies REQ-632F826B173B0EFA7F05-R197-01).** RV197-APPROVAL: compare exact tests/integration/advanced_feature_contracts.contract.md membership and scope VERIFY-ADVANCED_FEATURE_CONTRACTS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact private branch-merge fixture

The implemented child uses the registered MIG-PLAN-V1 branch-merge interface and five literal independent expected row proposals (branch change, parent change, mutual deletion, conflict, null-vs-zero); missing parent row refuses. Included only as private cfg(test) child of branch_merge.rs, not a separate Cargo target. Actual selected unit graph and runtime evidence recorded separately. No branch publication.
