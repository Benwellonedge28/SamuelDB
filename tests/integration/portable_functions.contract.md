---
document_id: "SDB-DOC-271B7A7F9AA92DE5E97C"
title: "Rust contract: tests/integration/portable_functions.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "tests/integration/portable_functions.rs"
contract_level: 5
design_path: "tests/integration/portable_functions.contract.md"
implementation_path: "tests/integration/portable_functions.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-271B7A7F9AA92DE5E97C-813FFB0E44","REQ-271B7A7F9AA92DE5E97C-6D2BA34116","REQ-271B7A7F9AA92DE5E97C-R154-01","REQ-271B7A7F9AA92DE5E97C-R154-02","REQ-271B7A7F9AA92DE5E97C-R193-01","REQ-271B7A7F9AA92DE5E97C-R196-01","REQ-271B7A7F9AA92DE5E97C-R197-01","REQ-271B7A7F9AA92DE5E97C-R233-01"]
test_ids: ["TEST-271B7A7F9AA92DE5E97C-A2E94225D0","TEST-271B7A7F9AA92DE5E97C-BD8C88C062","TEST-271B7A7F9AA92DE5E97C-83E15902D6","TEST-271B7A7F9AA92DE5E97C-R154-01","TEST-271B7A7F9AA92DE5E97C-R154-02","TEST-271B7A7F9AA92DE5E97C-R193-01","TEST-271B7A7F9AA92DE5E97C-R196-01","TEST-271B7A7F9AA92DE5E97C-R197-01","TEST-271B7A7F9AA92DE5E97C-R233-01"]
referenced_requirement_ids: ["F53","F63"]
prior_document_sha256: "9eb78f865c4f3e94a003e3c7876dc5280ddd6d4379322ca68befa4e6f7e6d201"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e0aa48542b1f5f2fb6adaa686c0aa1bdf1362b40b837bf3f42271bb7934492c0"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-271B7A7F9AA92DE5E97C-813FFB0E44","REQ-271B7A7F9AA92DE5E97C-6D2BA34116"],"dependency":["TEST-271B7A7F9AA92DE5E97C-83E15902D6"],"verification":["TEST-271B7A7F9AA92DE5E97C-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-271B7A7F9AA92DE5E97C-R154-01","test":"TEST-271B7A7F9AA92DE5E97C-R154-01","status":"NotRun"},{"requirement":"REQ-271B7A7F9AA92DE5E97C-R154-02","test":"TEST-271B7A7F9AA92DE5E97C-R154-02","status":"NotRun"},{"requirement":"REQ-271B7A7F9AA92DE5E97C-R193-01","test":"TEST-271B7A7F9AA92DE5E97C-R193-01","status":"NotRun"},{"requirement":"REQ-271B7A7F9AA92DE5E97C-R196-01","test":"TEST-271B7A7F9AA92DE5E97C-R196-01","status":"NotRun"},{"requirement":"REQ-271B7A7F9AA92DE5E97C-R197-01","test":"TEST-271B7A7F9AA92DE5E97C-R197-01","status":"NotRun"},{"requirement":"REQ-271B7A7F9AA92DE5E97C-R233-01","test":"TEST-271B7A7F9AA92DE5E97C-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified pure function artifact/host and declared execution capability."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"PEX1, actual artifact/signer/trust provider and external calls held."}
approved_design_scopes: ["VERIFY-PORTABLE_FUNCTIONS: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/portable_functions.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/portable_functions.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** [26-universality-work-packages](../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F53](../../docs/implementation/features/F53.md), [F63](../../docs/implementation/features/F63.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned pure scoped transformation and deterministic comparison: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Bounded reference input matches qualified output, wrong signer/effect/trap refuses and recovery does not invoke plug-in.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Independent integration oracles (R082)

Invoke a pinned portable pure function twice on identical scoped typed input and grant, requiring exact equal output. Change dependency digest without changing name/signature and require no implicit rebind. A narrower grant may refuse, but cannot cause rounded result or an external side effect.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Evaluate admitted pure f(x)=x+x on typed 1/3 in two permitted target profiles and compare canonical rational 2/3 with pinned dependency identity. Under exact function grant, rerun with insufficient charged work and require typed refusal rather than approximate 0.67 or substitution. Record bounds, dependency digest, result evidence and absence of ambient calls.

## Paired interface R089 · V12

[Integration rule V12](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v12) · [Counterpart](../../tests/compatibility/extension_versions.contract.md).

V12 execution half paired with extension_versions: F@1(x)=2x and F@2(x)=3x in exact rational fixture, x=1/3. Explicitly admitted references yield 2/3 and 1 respectively; a prepared F@1 operation cannot produce 1 merely by looking up latest version. Revoke e1 before release of 2/3 and emit no public result; report dependency identity and side-effect counter independently from mathematical result.

## Implementation acceptance R095-TESTS-20

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B20 setup: exact admitted function f(x)=x÷3, typed x=1 gives Rational 1/3. Interrupt after arithmetic but before current grant output publish; revoke Execute. Result remains private and discard staged limbs/no ambient calls, control still returns exact under matching dependency digest. Emit function definition identity, effect/return counters and verified refusal or rational wire/value.

## End-to-end schedule R100-V05-3

[Implementation schedule V05](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v05) · [Step 1](../../tests/compatibility/extension_versions.contract.md#end-to-end-schedule-r100-v05-1) · [Step 2](../../tests/integration/policy_extension_profiles.contract.md#end-to-end-schedule-r100-v05-2). Documentary acceptance only; not executed.

V05 independent observable: eligible exact F@1 only returns Rational 2/3; separate eligible F@2 gives 1. Hard revoke while staged yields no successful value and no ambient effects in blocked run. Verify pinned digest, actual invoked function version and publication count independently of displayed return. No independently qualified runtime shown by reference arithmetic. Scenario NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R100-V05-3 sign-off names exact interpreter build and dependency digest pinned at preparation, with independent 2/3 for F@1, 1 for F@2. Revoked F@1 at output boundary returns no value and does not invoke replacement; separate irreversible ambient effect count remains zero. Missing invocation identity or publication fence observer gives Incomplete even when expected value is known.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wait for samueldb-extension-api/src/portable_function.rs and samueldb-extension-api/src/pure_eval.rs to admit exact artifact, dependency and fuel policy in selected host/target. Freeze independent F@1/F@2 exact test vectors before dispatch, then validate output against pinned allowed scope. Portability proof consumer receives invoked digest, context and released typed result separately; missing instruction compatibility or dependency grant blocks the mode rather than substituting a mutable latest function.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R100-V05-3: eligible pinned F@1 yields exact 2/3, qualified F@2 yields 1 only for separately admitted invocation. After hard revoke no output; observed wrong binding, revoked output or ambient effect is Fail. Missing digest, invocation or release observation is Incomplete. Retain typed arguments, scoped dependency and event evidence; drain owned fuel/staging and rerun same protected profile with explicit current rights.

## Master clause reconciliation R120 M40-006

[Pinned master clause M40-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2807-L2807) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m40-006). Reviewed-partial; design only, runtime NotRun.

Where exact admitted pure callable supports Rational division, independently check (−7/3)÷(2/5)=−35/6, with expected sign outside a positive canonical denominator. A zero divisor yields distinct typed refusal, not rounded infinity or successful empty result. Record function version, qualified arithmetic domain/input bytes and observed publication separately; changed dependency proof does not change expected math or authorize ambient execution.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later admitted exact portable function profile. Artifact/digest, type semantics, host feature and deterministic work limits require independent evaluator/reference and scoped permission evidence. Unqualified host or changed dependency stays disabled; no latest-version fallback or primal-only publication. Requalify host/target and dependency closure whenever load policy or number semantics changes, not via registry registration alone.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind callable digest and shape via samueldb-extension-api/src/portable_function.rs and qualified bounded execution through samueldb-extension-api/src/pure_eval.rs. Test interpreter arithmetic expectations cannot construct direct host callbacks, mint rights or substitute latest function for stale prepared proof. Missing exact dependency grant or final output recheck yields Unsupported/Incomplete or refusal, not partially evaluated success.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR17 fixture: exact portable helper computes x+x on canonical Rational 1/3 at admitted targets A and B. Independent oracle returns reduced 2/3 and no external effects; changed dependency digest with same signature refuses, narrower fuel grant cannot yield rounded 0.67. Preserve exact artifact/context identities, terminal value or typed refusal and invocation/environment observations separately. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: tests/integration/portable_functions.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/portable_functions.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Rust contract: tests/integration/portable_functions.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-271B7A7F9AA92DE5E97C-813FFB0E44 | 12 | requirement_group |
| REQ-271B7A7F9AA92DE5E97C-6D2BA34116 | 17 | requirement_group |
| TEST-271B7A7F9AA92DE5E97C-A2E94225D0 | 22 | evidence_group |
| TEST-271B7A7F9AA92DE5E97C-BD8C88C062 | 55 | evidence_group |
| TEST-271B7A7F9AA92DE5E97C-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Evaluate admitted pure f(x)=x+x on typed 1/3 in two permitted target profiles and compare canonical rational 2/3 with pinned dependency identity. Under exact function grant, rerun with insufficient charged work and require typed refusal rather than approximate 0.67 or substitution. Record bounds, dependency digest, result evidence and absence of ambient calls. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-271B7A7F9AA92DE5E97C-813FFB0E44, REQ-271B7A7F9AA92DE5E97C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Bind callable digest and shape via samueldb-extension-api/src/portable_function.rs and qualified bounded execution through samueldb-extension-api/src/pure_eval.rs. Test interpreter arithmetic expectations cannot construct direct host callbacks, mint rights or substitute latest function for stale prepared proof. Missing exact dependency grant or final output recheck yields Unsupported/Incomplete or refusal, not partially evaluated success.; existing IDs TEST-271B7A7F9AA92DE5E97C-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: R100-V05-3: eligible pinned F@1 yields exact 2/3, qualified F@2 yields 1 only for separately admitted invocation. After hard revoke no output; observed wrong binding, revoked output or ambient effect is Fail. Missing digest, invocation or release observation is Incomplete. Retain typed arguments, scoped dependency and event evidence; drain owned fuel/staging and rerun same protected profile with explicit current rights. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: WR17 fixture: exact portable helper computes x+x on canonical Rational 1/3 at admitted targets A and B. Independent oracle returns reduced 2/3 and no external effects; changed dependency digest with same signature refuses, narrower fuel grant cannot yield rounded 0.67. Preserve exact artifact/context identities, terminal value or typed refusal and invocation/environment observations separately. NotRun.; existing IDs TEST-271B7A7F9AA92DE5E97C-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-271B7A7F9AA92DE5E97C-813FFB0E44, REQ-271B7A7F9AA92DE5E97C-6D2BA34116 and existing verification identifiers TEST-271B7A7F9AA92DE5E97C-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Portable function fixture checks pinned pure transformation, bounded metering and recovery using independent exact oracle.

Controlling and related design paths: [portable_function.contract.md](../../crates/samueldb-extension-api/src/portable_function.contract.md) · [pure_eval.contract.md](../../crates/samueldb-extension-api/src/pure_eval.contract.md).

### Normative behaviour and paired acceptance

**REQ-271B7A7F9AA92DE5E97C-R154-01.** Identical typed input, frozen numeric context and grant MUST produce equal exact private results for same pinned pure function.

**TEST-271B7A7F9AA92DE5E97C-R154-01 (NotRun; verifies REQ-271B7A7F9AA92DE5E97C-R154-01).** NotRun: Invoke exact function x/3 on x=2 twice under same context and grant; assert both 2/3 rational and no host events.

**REQ-271B7A7F9AA92DE5E97C-R154-02.** Changed dependency digest MUST NOT silently substitute by name/signature, and recovery MUST NOT rerun recorded materialization.

**TEST-271B7A7F9AA92DE5E97C-R154-02 (NotRun; verifies REQ-271B7A7F9AA92DE5E97C-R154-02).** NotRun: Change helper digest while retaining its signature, replay original invocation after recorded result reply loss; assert no changed-program execution and original result identity only.

### Applicability and remaining decisions

Pure profile and actual provider qualification remain separate; no production invocation.

**Open before D4:** Executor and recovery implementation remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use admission-scoped pure function fixture, pinned version and independent mathematical expected output. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [26-universality-work-packages.md](../../docs/implementation/26-universality-work-packages.md) · [F53.md](../../docs/implementation/features/F53.md) · [F63.md](../../docs/implementation/features/F63.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [extension_versions.contract.md](../compatibility/extension_versions.contract.md).

**REQ-271B7A7F9AA92DE5E97C-R193-01.** A trap or absent execution entitlement MUST not lead to fallback function with a different semantic identity.

**TEST-271B7A7F9AA92DE5E97C-R193-01 (NotRun; verifies REQ-271B7A7F9AA92DE5E97C-R193-01).** Qualified pure integer x+1 at x=7 yields 8 independently; substitute wrong artifact version or trap response, require no result and no side effect. Recovery reads previous owner evidence; count zero plug-in redispatch. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified pure function artifact/host and declared execution capability..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

EXT0-BOOL-DESC local pure function graph evaluation, no artifact signature/runtime activation. New independently proposed verification-only attachment: existing source tests/integration/portable_functions.rs as one private child module of crates/samueldb-extension-api/src/portable_function.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector ext0-bool-desc (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/portable_functions.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-extension-api/Cargo.toml.contract.md) · [portable_function.contract.md](../../crates/samueldb-extension-api/src/portable_function.contract.md).

**REQ-271B7A7F9AA92DE5E97C-R196-01.** A fully admitted pure local Boolean graph MUST evaluate with exact bounded deterministic semantics, invalid graph cannot fall back to another function.

**TEST-271B7A7F9AA92DE5E97C-R196-01 (NotRun; verifies REQ-271B7A7F9AA92DE5E97C-R196-01).** NotRun: R195 validated function expects one Bool input, graph root Arg(0): true→true, false→false; empty args refuses, exact arity with fuel1 succeeds only as scalar; effectful descriptor refuses. Independent truth table, zero foreign or recovery calls. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** PEX1, actual artifact/signer/trust provider and external calls held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/portable_functions.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-PORTABLE_FUNCTIONS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-271B7A7F9AA92DE5E97C-R197-01.** Preserve exact approved role tests/integration/portable_functions.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-271B7A7F9AA92DE5E97C-R197-01 (NotRun; verifies REQ-271B7A7F9AA92DE5E97C-R197-01).** RV197-APPROVAL: compare exact tests/integration/portable_functions.contract.md membership and scope VERIFY-PORTABLE_FUNCTIONS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Approved private EXT0 portable function attachment

**REQ-271B7A7F9AA92DE5E97C-R233-01.** Exact existing test path is a private portable_function child only in selected EXT0 unit; exercise actual local adapter with exact arity and fuel, never artifact loading.

**TEST-271B7A7F9AA92DE5E97C-R233-01 (NotRun; verifies REQ-271B7A7F9AA92DE5E97C-R233-01).** Argument(0) false and true with fuel1; empty args refuses before budget. Verify compiler path appears in selected test graph only.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
