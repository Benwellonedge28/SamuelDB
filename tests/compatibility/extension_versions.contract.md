---
document_id: "SDB-DOC-DA915A4D8845CE95F8E2"
title: "Rust contract: tests/compatibility/extension_versions.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "tests/compatibility/extension_versions.rs"
contract_level: 5
design_path: "tests/compatibility/extension_versions.contract.md"
implementation_path: "tests/compatibility/extension_versions.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DA915A4D8845CE95F8E2-813FFB0E44","REQ-DA915A4D8845CE95F8E2-6D2BA34116","REQ-DA915A4D8845CE95F8E2-R154-01","REQ-DA915A4D8845CE95F8E2-R154-02","REQ-DA915A4D8845CE95F8E2-R193-01","REQ-DA915A4D8845CE95F8E2-R196-01","REQ-DA915A4D8845CE95F8E2-R197-01","REQ-DA915A4D8845CE95F8E2-R233-01"]
test_ids: ["TEST-DA915A4D8845CE95F8E2-A2E94225D0","TEST-DA915A4D8845CE95F8E2-045C4D0ACB","TEST-DA915A4D8845CE95F8E2-65BCA1FC25","TEST-DA915A4D8845CE95F8E2-R154-01","TEST-DA915A4D8845CE95F8E2-R154-02","TEST-DA915A4D8845CE95F8E2-R193-01","TEST-DA915A4D8845CE95F8E2-R196-01","TEST-DA915A4D8845CE95F8E2-R197-01","TEST-DA915A4D8845CE95F8E2-R233-01"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "bad6988c279932ffcd099e6346c54b250f239208ae327e3e05863d1579f08382"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "90cabd0f6c51fc52299204a2dc1716f460ed866bc45d56def00491a944878f3f"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DA915A4D8845CE95F8E2-813FFB0E44","REQ-DA915A4D8845CE95F8E2-6D2BA34116"],"dependency":["TEST-DA915A4D8845CE95F8E2-65BCA1FC25"],"verification":["TEST-DA915A4D8845CE95F8E2-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-DA915A4D8845CE95F8E2-R154-01","test":"TEST-DA915A4D8845CE95F8E2-R154-01","status":"NotRun"},{"requirement":"REQ-DA915A4D8845CE95F8E2-R154-02","test":"TEST-DA915A4D8845CE95F8E2-R154-02","status":"NotRun"},{"requirement":"REQ-DA915A4D8845CE95F8E2-R193-01","test":"TEST-DA915A4D8845CE95F8E2-R193-01","status":"NotRun"},{"requirement":"REQ-DA915A4D8845CE95F8E2-R196-01","test":"TEST-DA915A4D8845CE95F8E2-R196-01","status":"NotRun"},{"requirement":"REQ-DA915A4D8845CE95F8E2-R197-01","test":"TEST-DA915A4D8845CE95F8E2-R197-01","status":"NotRun"},{"requirement":"REQ-DA915A4D8845CE95F8E2-R233-01","test":"TEST-DA915A4D8845CE95F8E2-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified artifact registry, extension host/provider and generation leases."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"broader artifact version activation remains unapproved."}
approved_design_scopes: ["VERIFY-EXTENSION_VERSIONS: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/compatibility/extension_versions.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/compatibility/extension_versions.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../docs/implementation/features/F53.md), [F63](../../docs/implementation/features/F63.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Manifest and scoped registry activation harness: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Upgrade digest while pinned query runs; unsupported host capability refuses staging with prior profile untouched.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Bind an admitted query to artifact A. Elective publication of compatible B may affect new bindings but must not mutate the old binding. Hard revoke A separately before publication and require no output. Rejected dependency closure for B leaves the active binding unchanged.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-245](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-245), [M39-253](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-253).

For one extension SDK ABI/protocol profile compare registered digest, host policy and target version across compatible and incompatible cases. A valid artifact with unapproved capability refuses before activation; SDK documentation or a matching function signature is no substitute for verified boundary evidence.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

With V1 active and an admitted leased invocation paused before publish, prepare same-signature V2 but do not adopt it. Verify existing lease never dispatches V2. Qualify elective switch separately from hard V1 revoke: admitted publish is only possible under the former if all preserved rights still hold; revoke at final fence stops it. Emit old/new generation, proof and release count without extension-provided error strings.

## Paired interface R089 · V12

[Integration rule V12](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v12) · [Counterpart](../../tests/integration/portable_functions.contract.md).

V12 registry half paired with tests/integration/portable_functions: admit F@1 digest e1 and eligible same-signature F@2 digest e2. Hold prepared invocation capturing e1, and record elective activation of e2 separately from hard revoke of e1. Under elective transition any preserved permitted old lease never invokes e2; after revoke no old execution/result is authorized. Emit registry generations, retained dependency and final authority version.

## Implementation acceptance R096-TESTS-05

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C05 fixture: type-compatible e1/e2 differ in exact comparison semantics. Pause e1-bound result before release, elective registry update pins e2 for new eligible users only. Never run e2 under e1's lease; hard revoke variant blocks e1 release despite computed result. Observe evaluator digest invocation, current policy and zero effect from revoked output.

## End-to-end schedule R100-V05-1

[Implementation schedule V05](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v05) · [Step 2](../../tests/integration/policy_extension_profiles.contract.md#end-to-end-schedule-r100-v05-2) · [Step 3](../../tests/integration/portable_functions.contract.md#end-to-end-schedule-r100-v05-3). Documentary acceptance only; not executed.

V05 setup: approved pure extension F@1 computes x+x with x=1/3 and F@2 computes x+x+x. Both have same signature but distinct digest. Prepare exact F@1 invocation; freeze independent result 2/3 and required hard-revocation/applicability evidence; separate admission and elective upgrade from revocation. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V05 retain exact locked host/extension targets, registry generation transitions, immutable digest actually invoked, and final output fence event. The independent x=1/3 oracle expects 2/3 under F@1 and 1 under explicitly admitted F@2; hard revoke after staging emits no output and cannot dispatch replacement. Missing authoritative revoke/publication observation is Incomplete, irrespective of elapsed time.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wire only when samueldb-extension-api/src/compatibility.rs and samueldb-extension-api/src/lifecycle.rs can preserve exact old/new artifact identity and hard revocation evidence. Stage separate pinned leased F@1 and proposed F@2 before activating the registry comparison, then hand matched invocation provenance to portable function tests. Missing approved version tuple or observed publication fence blocks signoff; no extension execution is assumed by compilation or descriptor presence.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R100-V05-1: old prepared lease may not execute F@2 silently and hard-revoked F@1 output must refuse. Reached replacement invocation or revoked release is Fail; a missing matched invocation digest or effective hard-revoke fence is Incomplete. Retain artifact identities and test policy sequence; rerun qualified exact tuple under separately labelled elective and hard-revoke controls.

## Master clause reconciliation R121 M26-009

[Pinned master clause M26-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1189-L1189) · [Reconciliation register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m26-009). Reviewed-partial; design only, runtime NotRun.

Add a compatibility matrix of extension binary/manifest acceptance, typed callable signature and currently effective execute scope. Equal signatures across F@1/F@2 do not establish substitute result semantics, and activation of version 2 does not override prepared version-1 binding. Host-side negative shows revoked dependency refusing publication even when relevant bytes remain valid; preserve exact verdict rather than grouping ABI, permission and runtime parity into compatible.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified extension host profile, not an entitlement inferred from registry compatibility. Extension owner separately checks artifact/config digest, capability/closure and actual lease/revocation proof. Unsupported version or missing binding leaves activation/invocation disabled under that tuple, preserving prior admitted generation only as rights allow. Requalify changed dependency digest, grants or ABI before new activation, never rebind prepared result to latest.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use scoped registry/lifecycle evidence through samueldb-extension-api/src/lifecycle.rs and samueldb-extension-api/src/compatibility.rs; effective execution grant and final policy fence remain outside test report authority. Version fixture cannot activate extension, rebind pinned callable to equal signature or bypass hard revoke. If host profile/actual invoked digest unavailable report Unsupported/Incomplete and leave prospective invocation off.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ08 extension worksheet: exact F@1(x)=2x and F@2(x)=3x with x=1/3, same signature but different digest. Elective switch must not change admitted existing F@1 binding; hard revoke blocks its staged result before release. Retain approved host tuple, digest actually invoked and independent expected outputs 2/3 or 1 plus zero revoked result count. No callable signature alone serves as executable authority. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L1: Rust contract: tests/compatibility/extension_versions.rs | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Rust contract: tests/compatibility/extension_versions.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DA915A4D8845CE95F8E2-813FFB0E44 | 12 | requirement_group |
| REQ-DA915A4D8845CE95F8E2-6D2BA34116 | 17 | requirement_group |
| TEST-DA915A4D8845CE95F8E2-A2E94225D0 | 22 | evidence_group |
| TEST-DA915A4D8845CE95F8E2-045C4D0ACB | 61 | evidence_group |
| TEST-DA915A4D8845CE95F8E2-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: With V1 active and an admitted leased invocation paused before publish, prepare same-signature V2 but do not adopt it. Verify existing lease never dispatches V2. Qualify elective switch separately from hard V1 revoke: admitted publish is only possible under the former if all preserved rights still hold; revoke at final fence stops it. Emit old/new generation, proof and release count without extension-provided error strings. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-DA915A4D8845CE95F8E2-813FFB0E44, REQ-DA915A4D8845CE95F8E2-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: Use scoped registry/lifecycle evidence through samueldb-extension-api/src/lifecycle.rs and samueldb-extension-api/src/compatibility.rs; effective execution grant and final policy fence remain outside test report authority. Version fixture cannot activate extension, rebind pinned callable to equal signature or bypass hard revoke. If host profile/actual invoked digest unavailable report Unsupported/Incomplete and leave prospective invocation off.; existing IDs TEST-DA915A4D8845CE95F8E2-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: R100-V05-1: old prepared lease may not execute F@2 silently and hard-revoked F@1 output must refuse. Reached replacement invocation or revoked release is Fail; a missing matched invocation digest or effective hard-revoke fence is Incomplete. Retain artifact identities and test policy sequence; rerun qualified exact tuple under separately labelled elective and hard-revoke controls. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: VQ08 extension worksheet: exact F@1(x)=2x and F@2(x)=3x with x=1/3, same signature but different digest. Elective switch must not change admitted existing F@1 binding; hard revoke blocks its staged result before release. Retain approved host tuple, digest actually invoked and independent expected outputs 2/3 or 1 plus zero revoked result count. No callable signature alone serves as executable authority. NotRun.; existing IDs TEST-DA915A4D8845CE95F8E2-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DA915A4D8845CE95F8E2-813FFB0E44, REQ-DA915A4D8845CE95F8E2-6D2BA34116 and existing verification identifiers TEST-DA915A4D8845CE95F8E2-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic manifest/provider version fixtures use official registry and extension admission interfaces; report exact fixture outcome without granting activation.

Controlling and related design paths: [lifecycle.contract.md](../../crates/samueldb-extension-api/src/lifecycle.contract.md) · [compatibility.contract.md](../../crates/samueldb-extension-api/src/compatibility.contract.md) · [capability.contract.md](../../crates/samueldb-extension-api/src/capability.contract.md).

### Normative behaviour and paired acceptance

**REQ-DA915A4D8845CE95F8E2-R154-01.** Compatibility harness MUST preserve pinned query artifact identity during candidate upgrade.

**TEST-DA915A4D8845CE95F8E2-R154-01 (NotRun; verifies REQ-DA915A4D8845CE95F8E2-R154-01).** NotRun: Pin query to V1 digest D1, stage V2 D2, then check pinned operation observes D1 until lease exit and no silent rebind.

**REQ-DA915A4D8845CE95F8E2-R154-02.** Unsupported host capability MUST refuse candidate staging without affecting current qualified registration.

**TEST-DA915A4D8845CE95F8E2-R154-02 (NotRun; verifies REQ-DA915A4D8845CE95F8E2-R154-02).** NotRun: Register inert signed candidate requiring unsupported effect; assert staged callable handle count zero, prior registry generation unchanged.

### Applicability and remaining decisions

Compatibility test compares version/capability evidence rather than claiming executable production support.

**Open before D4:** Actual activation unit, pinned read behavior and provider certification remain untested.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Freeze old artifact digest, registry generation and acquired lease independently of extension output. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F53.md](../../docs/implementation/features/F53.md) · [F63.md](../../docs/implementation/features/F63.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md).

**REQ-DA915A4D8845CE95F8E2-R193-01.** A replacement activation MUST leave an existing old-generation invocation bound to its pinned generation until release.

**TEST-DA915A4D8845CE95F8E2-R193-01 (NotRun; verifies REQ-DA915A4D8845CE95F8E2-R193-01).** Pin revision 1 digest A; submit revision 2 digest B with unqualified capability. Assert registry remains A, old invocation records A, zero B calls. In qualified accepted replacement branch new invocations must identify B without rebinding existing lease. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified artifact registry, extension host/provider and generation leases..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

EXT0 descriptor compatibility, not old/new artifact activation or pinned runtime query. New independently proposed verification-only attachment: existing source tests/compatibility/extension_versions.rs as one private child module of crates/samueldb-extension-api/src/compatibility.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector ext0-bool-desc (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/compatibility/extension_versions.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-extension-api/Cargo.toml.contract.md) · [compatibility.contract.md](../../crates/samueldb-extension-api/src/compatibility.contract.md).

**REQ-DA915A4D8845CE95F8E2-R196-01.** Equal descriptor scope with two valid distinct Boolean programs MUST be SameScope, not program identity or activated version.

**TEST-DA915A4D8845CE95F8E2-R196-01 (NotRun; verifies REQ-DA915A4D8845CE95F8E2-R196-01).** NotRun: Supply same version/interface/argument count and one-node graph Const(true) then Const(false); compare SameScope and two independent expected values; change argument count -> incompatible, nonempty effects -> unsupported. No actual registry activation. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** broader artifact version activation remains unapproved..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/compatibility/extension_versions.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-EXTENSION_VERSIONS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DA915A4D8845CE95F8E2-R197-01.** Preserve exact approved role tests/compatibility/extension_versions.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-DA915A4D8845CE95F8E2-R197-01 (NotRun; verifies REQ-DA915A4D8845CE95F8E2-R197-01).** RV197-APPROVAL: compare exact tests/compatibility/extension_versions.contract.md membership and scope VERIFY-EXTENSION_VERSIONS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Approved private EXT0 compatibility attachment

**REQ-DA915A4D8845CE95F8E2-R233-01.** Exact existing test path is a private compatibility child only in selected EXT0 unit. Compare descriptor scope and actual differing scalar outputs independently; no program/registry identity claim.

**TEST-DA915A4D8845CE95F8E2-R233-01 (NotRun; verifies REQ-DA915A4D8845CE95F8E2-R233-01).** SameScope for false/true graph; arity mismatch incompatible; effect and version mismatches refuse. Confirm compiler-selected test path absent in ordinary graph.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
