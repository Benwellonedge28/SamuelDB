---
document_id: "SDB-DOC-0BC8CCB4B54C3E1232AB"
title: "Contract: tests/integration/policy_extension_profiles.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "tests/integration/policy_extension_profiles.rs"
contract_level: 5
design_path: "tests/integration/policy_extension_profiles.contract.md"
implementation_path: "tests/integration/policy_extension_profiles.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0BC8CCB4B54C3E1232AB-R154-01","REQ-0BC8CCB4B54C3E1232AB-R154-02","REQ-0BC8CCB4B54C3E1232AB-R193-01","REQ-0BC8CCB4B54C3E1232AB-R196-01","REQ-0BC8CCB4B54C3E1232AB-R197-01","REQ-0BC8CCB4B54C3E1232AB-R233-01"]
test_ids: ["TEST-0BC8CCB4B54C3E1232AB-F7A86C685F","TEST-0BC8CCB4B54C3E1232AB-60D661E9E1","TEST-0BC8CCB4B54C3E1232AB-6E05B205D0","TEST-0BC8CCB4B54C3E1232AB-R154-01","TEST-0BC8CCB4B54C3E1232AB-R154-02","TEST-0BC8CCB4B54C3E1232AB-R193-01","TEST-0BC8CCB4B54C3E1232AB-R196-01","TEST-0BC8CCB4B54C3E1232AB-R197-01","TEST-0BC8CCB4B54C3E1232AB-R233-01"]
referenced_requirement_ids: []
prior_document_sha256: "5a2b8b8b7d61df7b6c0e7eaae032c95a97258f3e1477deebd2e7e200684d361d"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "490882a54ca210be48c81741d1f3e27c5e17d1601ab9e2a98c17121a46bda7f2"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-0BC8CCB4B54C3E1232AB-6E05B205D0"],"verification":["TEST-0BC8CCB4B54C3E1232AB-6E05B205D0"]}}
paired_requirement_tests: [{"requirement":"REQ-0BC8CCB4B54C3E1232AB-R154-01","test":"TEST-0BC8CCB4B54C3E1232AB-R154-01","status":"NotRun"},{"requirement":"REQ-0BC8CCB4B54C3E1232AB-R154-02","test":"TEST-0BC8CCB4B54C3E1232AB-R154-02","status":"NotRun"},{"requirement":"REQ-0BC8CCB4B54C3E1232AB-R193-01","test":"TEST-0BC8CCB4B54C3E1232AB-R193-01","status":"NotRun"},{"requirement":"REQ-0BC8CCB4B54C3E1232AB-R196-01","test":"TEST-0BC8CCB4B54C3E1232AB-R196-01","status":"NotRun"},{"requirement":"REQ-0BC8CCB4B54C3E1232AB-R197-01","test":"TEST-0BC8CCB4B54C3E1232AB-R197-01","status":"NotRun"},{"requirement":"REQ-0BC8CCB4B54C3E1232AB-R233-01","test":"TEST-0BC8CCB4B54C3E1232AB-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"AUTH1, policy lowering and extension profile qualification; inert fixture only."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"genuine SDL→AUTH1 lowering and policy invocation held."}
approved_design_scopes: ["VERIFY-POLICY_EXTENSION_PROFILES: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/policy_extension_profiles.rs

**Proposed Safe Rust source, not implemented.** Owner: testkit. [Design](../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Qualification](../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Exercise SDL-to-AUTH1 equivalence and evaluation/custody gates with inert policy artifacts and pure fixtures.

## Acceptance
L01–L08 and X01–X08; no self-grant or callable policy extensions.

## Hard extension revocation with persistent dependents (R073)

Revoke V1 after generating a staged value but before commit; no mutation publishes. Read prior canonical fact without executing V1; new write requiring V1 refuses. Register same-signature V2 with different comparator; cannot use V1 index or grants. Crash before verified dependency graph CAS: no consumer partially rebound.

## Independent integration oracles (R082)

Use same signature with different extension digest and compare exact policy artifact dependencies. Existing canonical fact can be read independently of executing retired extension where admitted, but a staged output dependent on newly revoked execution cannot publish. Registration and invocation permissions remain separate evidence.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Register pure function f with digest F and a declared one-call grant; stage an already computed result. Withdraw invocation before the final output check and require zero release, then keep authority stable as positive control with exact same calculation. Confirm previously committed canonical facts remain separately readable when allowed, with no invocation during read. Emit registration, grant, fuel and publication verdict per case.

## Paired interface R092 · V07

[Integration rule V07](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v07) · [Counterpart](../../tests/security/authorization.contract.md).

V07 authorization half paired with security/authorization: register an inert extension digest and approve read/filter use but deny executing a same-named compiled consumer function. Permit remains only for bound authorized action. Positive separately grants exact execute, then live revoke blocks staged output before release. Emit signature/digest validation, action decision and no effect on refused path.

## Implementation acceptance R096-TESTS-18

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C18 fixture: approved pure function digest e1 has one counted local call. After private successful return, change policy to deny result publication while preserving read of established canonical fact. No e1 buffered result, no re-execution on historical read; release stage after drain. Positive unchanged current permission emits exact result once. Emit independently tracked attempted calls, publication checks and returned data count.

## End-to-end schedule R100-V05-2

[Implementation schedule V05](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v05) · [Step 1](../../tests/compatibility/extension_versions.contract.md#end-to-end-schedule-r100-v05-1) · [Step 3](../../tests/integration/portable_functions.contract.md#end-to-end-schedule-r100-v05-3). Documentary acceptance only; not executed.

V05 controlled fault: change registry to F@2 while F@1 output staged. In elective path keep F@1 binding under properly preserved rights; in hard revoke path check current authority before release and prevent staged output. No rebinding to F@2 on F@1 context, and no automatic reevaluation; discard private result and release owned execution grant after drain. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V05 store immutable F@1/F@2 digests, current authority-generation transitions and same-target interpreter endpoint witness. Independent 2/3-vs-1 oracle tests elective update without silent rebind, and hard revoke without any emitted staged value. If the actual invocation or pre-release authorization witness is unavailable, classify Incomplete even when output buffer is empty.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-extension-api/src/permission.rs and samueldb-security/src/policy_fence.rs to expose compatible scoped validation plus proven output recheck. Bind independently qualified digest/capability and denied ambient controls before invocation. Security review consumes registration, invocation and release facts with host/evaluator identities; unavailable current generation observer blocks qualification, and registered extension cannot bootstrap execution permission.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R100-V05-2: elective activation of F@2 does not erase preserved qualified F@1 binding; hard revoke must suppress staged F@1 release. Reached silent F@2 rebinding or revoked egress is Fail. Missing actual invoke/version or final authority observation means Incomplete. Retain scoped extension digest and observation sequence; drain private computation before release; rerun matched policy variant, not a reclassified elective/hard verdict.

## Master clause reconciliation R118 M44-007

[Pinned master clause M44-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2879-L2879) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m44-007). Reviewed-partial; design only, runtime NotRun.

Add a two-profile host admission control using identical declared function signature and verified syntax but different effective grants. Only the approved pure invocation can compute and buffer its exact value; a missing declared capability or current hard revoke before release produces no dispatcher/output effect. Track owned fuel and safe host call counters. Extension registration and protected existing-value reads cannot themselves grant execution privileges.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later AUTH1 and PEX1/extension policies each separate. Current policy and extension lifecycle owners must verify exact executable capability, pinned digest and final release authority; artifacts cannot mint grants. Missing dependency/budget/current policy refuses invocation/output and does not rewrite canonical facts. Requalify changed registry, callable version or policy authority, distinguishing elective replacement from immediate hard revoke.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Test-only pure calls use qualified permission evidence from samueldb-extension-api/src/permission.rs and final live checks in samueldb-security/src/policy_fence.rs. Registry simulator cannot add runtime grants, execute unscoped evaluator or waive current revoke after result staging. Missing digest/owner or final release observation blocks test proof; reached deny emits no private staged value and releases only owned compute.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR15 fixture: approved pure extension f@1 computes 2/3 from x=1/3; f@2 same signature computes 1. Stage f@1 and hard revoke before release; observe zero returned data while independently authorized canonical historical read requires no invoke. Preserve artifact digest, effective grant/fuel and final publication proof. Elective update and revoke must be labelled separate runs. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R129 | Review section |
| Requirements | L59: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L49: Build prerequisites and handoff R111 | Review section |
| Data model | L13: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R086 | Review section |
| Behaviour | L23: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/policy_extension_profiles.rs | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L57: literal candidate | Review context |
| Security | L1: Contract: tests/integration/policy_extension_profiles.rs | Review section |
| Errors | L55: Failure decisions R115 | Review section |
| Recovery | L55: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R125 | Review section |
| Observability | L43: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Contract: tests/integration/policy_extension_profiles.rs | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-0BC8CCB4B54C3E1232AB-F7A86C685F | 8 | evidence_group |
| TEST-0BC8CCB4B54C3E1232AB-60D661E9E1 | 43 | evidence_group |
| TEST-0BC8CCB4B54C3E1232AB-6E05B205D0 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R086; L24: Register pure function f with digest F and a declared one-call grant; stage an already computed result. Withdraw invocation before the final output check and require zero release, then keep authority stable as positive control with exact same calculation. Confirm previously committed canonical facts remain separately readable when allowed, with no invocation during read. Emit registration, grant, fuel and publication verdict per case. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R129; L78: Test-only pure calls use qualified permission evidence from samueldb-extension-api/src/permission.rs and final live checks in samueldb-security/src/policy_fence.rs. Registry simulator cannot add runtime grants, execute unscoped evaluator or waive current revoke after result staging. Missing digest/owner or final release observation blocks test proof; reached deny emits no private staged value and releases only owned compute.; existing IDs TEST-0BC8CCB4B54C3E1232AB-6E05B205D0 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R115; L60: R100-V05-2: elective activation of F@2 does not erase preserved qualified F@1 binding; hard revoke must suppress staged F@1 release. Reached silent F@2 rebinding or revoked egress is Fail. Missing actual invoke/version or final authority observation means Incomplete. Retain scoped extension digest and observation sequence; drain private computation before release; rerun matched policy variant, not a reclassified elective/hard verdict. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R134; L84: WR15 fixture: approved pure extension f@1 computes 2/3 from x=1/3; f@2 same signature computes 1. Stage f@1 and hard revoke before release; observe zero returned data while independently authorized canonical historical read requires no invoke. Preserve artifact digest, effective grant/fuel and final publication proof. Elective update and revoke must be labelled separate runs. NotRun.; existing IDs TEST-0BC8CCB4B54C3E1232AB-6E05B205D0 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Policy/extension qualification harness uses exact pinned dependency, current execution permission, independent publication and profile gates.

Controlling and related design paths: [189-parallel-profile-qualification-matrix.md](../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [permission.contract.md](../../crates/samueldb-extension-api/src/permission.contract.md).

### Normative behaviour and paired acceptance

**REQ-0BC8CCB4B54C3E1232AB-R154-01.** Registered extension signature MUST NOT substitute for exact policy artifact dependency digest.

**TEST-0BC8CCB4B54C3E1232AB-R154-01 (NotRun; verifies REQ-0BC8CCB4B54C3E1232AB-R154-01).** NotRun: Create candidate B with same signer/interface but changed bytes versus policy-bound digest A; assert no reuse of A qualification for B.

**REQ-0BC8CCB4B54C3E1232AB-R154-02.** Staged result dependent on revoked extension execution MUST NOT publish even when registration is retained.

**TEST-0BC8CCB4B54C3E1232AB-R154-02 (NotRun; verifies REQ-0BC8CCB4B54C3E1232AB-R154-02).** NotRun: Stage private value under admitted extension, revoke execution before release; assert zero published bytes and prior canonical fact remains separately readable when allowed.

### Applicability and remaining decisions

Optional profile matrix is not blanket authorization. Registration, invocation and release remain distinct.

**Open before D4:** Actual policy and extension activation, revocation synchronization and profile qualification remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Distinguish SDL lowering semantics from owning AUTH1 evaluation, extension qualification and actual callability. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [189-parallel-profile-qualification-matrix.md](../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [authorization.contract.md](../security/authorization.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../docs/implementation/427-r096-negative-controls-and-acceptance.md) · [431-r100-end-to-end-schedules-round-three.md](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md) · [extension_versions.contract.md](../compatibility/extension_versions.contract.md).

**REQ-0BC8CCB4B54C3E1232AB-R193-01.** No policy artifact MUST self-grant authority or override the current owner revocation.

**TEST-0BC8CCB4B54C3E1232AB-R193-01 (NotRun; verifies REQ-0BC8CCB4B54C3E1232AB-R193-01).** Inert artifact proposes allow principal A for resource R; owner denies same tuple, policy remains Deny and no extension invocation. Separate equivalent SDL and direct typed policy evaluate same authorized decision only when exact lineage bound. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** AUTH1, policy lowering and extension profile qualification; inert fixture only..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

EXT0-BOOL-DESC inert typed pure Boolean evaluator only; no AUTH1 policy equivalence or policy publication. New independently proposed verification-only attachment: existing source tests/integration/policy_extension_profiles.rs as one private child module of crates/samueldb-extension-api/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector ext0-bool-desc (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/policy_extension_profiles.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-extension-api/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-extension-api/src/lib.contract.md) · [extension.contract.md](../../crates/samueldb-extension-api/src/extension.contract.md).

**REQ-0BC8CCB4B54C3E1232AB-R196-01.** Valid effect-free graph evaluation MUST return exact Boolean fact without authorizing its own invocation or policy action.

**TEST-0BC8CCB4B54C3E1232AB-R196-01 (NotRun; verifies REQ-0BC8CCB4B54C3E1232AB-R196-01).** NotRun: Admitted descriptor single Const(false) with fuel1 yields false; same valid shape Const(true) yields true in separate fixture, descriptor nonempty effect is refused before eval. Independent constants/effect count; no policy grant or callable extension registration. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** genuine SDL→AUTH1 lowering and policy invocation held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/policy_extension_profiles.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-POLICY_EXTENSION_PROFILES. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0BC8CCB4B54C3E1232AB-R197-01.** Preserve exact approved role tests/integration/policy_extension_profiles.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0BC8CCB4B54C3E1232AB-R197-01 (NotRun; verifies REQ-0BC8CCB4B54C3E1232AB-R197-01).** RV197-APPROVAL: compare exact tests/integration/policy_extension_profiles.contract.md membership and scope VERIFY-POLICY_EXTENSION_PROFILES with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Approved private EXT0 policy-boundary attachment

**REQ-0BC8CCB4B54C3E1232AB-R233-01.** Exact existing test path is a private library child only in selected EXT0 unit. Scalar Boolean facts cannot mint policy grant or activate registration.

**TEST-0BC8CCB4B54C3E1232AB-R233-01 (NotRun; verifies REQ-0BC8CCB4B54C3E1232AB-R233-01).** Evaluate true/false independently with one visit each; unsupported effects refuse before budgets change. Exact selected unit path, no independent integration target or AUTH1 result.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
