---
document_id: "SDB-DOC-1C6F20C23E0F8A3692A5"
title: "Rust contract: tests/security/defensive_assurance.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "tests/security/defensive_assurance.rs"
contract_level: 5
design_path: "tests/security/defensive_assurance.contract.md"
implementation_path: "tests/security/defensive_assurance.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1C6F20C23E0F8A3692A5-813FFB0E44","REQ-1C6F20C23E0F8A3692A5-6D2BA34116","REQ-1C6F20C23E0F8A3692A5-R154-01","REQ-1C6F20C23E0F8A3692A5-R154-02","REQ-1C6F20C23E0F8A3692A5-R163-01","REQ-1C6F20C23E0F8A3692A5-R193-01","REQ-1C6F20C23E0F8A3692A5-R196-01","REQ-1C6F20C23E0F8A3692A5-R197-01","REQ-1C6F20C23E0F8A3692A5-R233-01"]
test_ids: ["TEST-1C6F20C23E0F8A3692A5-A2E94225D0","TEST-1C6F20C23E0F8A3692A5-E2DCB101A1","TEST-1C6F20C23E0F8A3692A5-73CFC5ACB1","TEST-1C6F20C23E0F8A3692A5-R154-01","TEST-1C6F20C23E0F8A3692A5-R154-02","TEST-1C6F20C23E0F8A3692A5-R163-01","TEST-1C6F20C23E0F8A3692A5-R193-01","TEST-1C6F20C23E0F8A3692A5-R196-01","TEST-1C6F20C23E0F8A3692A5-R197-01","TEST-1C6F20C23E0F8A3692A5-R233-01"]
referenced_requirement_ids: ["F02","F21","F53","F56","F82","P099"]
prior_document_sha256: "81946bc8563cf34ff6f95af3de4605606cc12d55b0ed504d76fd3d80f589544d"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f90effa1a6871adb3e495aa151267ee878ddc13f1d5aec1d1f91c953c97167cf"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1C6F20C23E0F8A3692A5-813FFB0E44","REQ-1C6F20C23E0F8A3692A5-6D2BA34116"],"dependency":["TEST-1C6F20C23E0F8A3692A5-73CFC5ACB1"],"verification":["TEST-1C6F20C23E0F8A3692A5-73CFC5ACB1"]}}
paired_requirement_tests: [{"requirement":"REQ-1C6F20C23E0F8A3692A5-R154-01","test":"TEST-1C6F20C23E0F8A3692A5-R154-01","status":"NotRun"},{"requirement":"REQ-1C6F20C23E0F8A3692A5-R154-02","test":"TEST-1C6F20C23E0F8A3692A5-R154-02","status":"NotRun"},{"requirement":"REQ-1C6F20C23E0F8A3692A5-R163-01","test":"TEST-1C6F20C23E0F8A3692A5-R163-01","status":"NotRun"},{"requirement":"REQ-1C6F20C23E0F8A3692A5-R193-01","test":"TEST-1C6F20C23E0F8A3692A5-R193-01","status":"NotRun"},{"requirement":"REQ-1C6F20C23E0F8A3692A5-R196-01","test":"TEST-1C6F20C23E0F8A3692A5-R196-01","status":"NotRun"},{"requirement":"REQ-1C6F20C23E0F8A3692A5-R197-01","test":"TEST-1C6F20C23E0F8A3692A5-R197-01","status":"NotRun"},{"requirement":"REQ-1C6F20C23E0F8A3692A5-R233-01","test":"TEST-1C6F20C23E0F8A3692A5-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified artifact/dependency attestation and isolated assurance harness."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"cryptographic attestation, actual locked graph and provider assurance remain held."}
approved_design_scopes: ["VERIFY-DEFENSIVE_ASSURANCE: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/security/defensive_assurance.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/security/defensive_assurance.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** [49-audit-work-packages](../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F21](../../docs/implementation/features/F21.md), [F53](../../docs/implementation/features/F53.md), [F56](../../docs/implementation/features/F56.md), [F82](../../docs/implementation/features/F82.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Defensive attestation gate fixtures, no runtime exploitation: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsigned gates, missing exec profile, unverified dependency, oversized/fail-closed input and masked cross-tenant errors.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Run fixed allow/refuse scope cases in memory under synthetic evidence, record exact security-policy version and owned effect counters, and prove refusal causes neither unauthorized release nor new durable effect. Preserve a positive control with valid evidence so harness cannot pass by rejecting all paths.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M44-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m44-001), [M50-009](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-009).

Record release candidate digest, enabled capability matrix, explicit trust roots and reviewer evidence separately from synthetic review cases. One positive and mirrored denied scope case per reviewed boundary prevents an always-deny pass. Incomplete dependency review or missing findings disposition blocks security-review readiness for that release tuple; passing test fixtures do not sign off the review.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-006](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-006), [M39-015](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-015), [M39-252](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-252).

For exact release tuple bind each approved security design principle to an independently observed control and review disposition. Signed review evidence is separate from fixtures. Remove either provider qualification or reviewer disposition for an enabled boundary and require blocked readiness; a benchmark, sample or artifact digest is not security signoff.

## Implementation handoff R088

[Build order and qualification evidence](../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Build two in-memory assurance verdicts with identical passing operational fixtures; remove only independent reviewer disposition for one required release boundary. Keep implementation fixture outcomes and release qualification evidence separately; candidate with omitted review cannot be marked qualified even when trace looks identical. Bind verdict to exact feature/profile/dependency tuple, and record missing evidence class rather than secret or participant details.

## Paired interface R091 · L12

[Integration rule L12](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l12) · [Counterpart](../../crates/samueldb-testkit/src/contract_lint.contract.md).

L12 review half paired with contract_lint: fixture release tuple has a valid companion inventory but missing independent required security disposition. No scoped readiness from inventory alone. Positive exact tuple separately supplies reviewed security evidence. Emit two evidence classes and blockers without credential data.

## Implementation acceptance R094-TESTS-25

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A25 condition: candidate review bundle has passing synthetic control but missing release-scoped reviewed security disposition. Interrupt immediately before aggregation admitting readiness. Output incomplete qualification for exact tuple, with no capability activation; discard transient evaluation lease but keep non-sensitive missing-gate evidence. Positive approved control proves records compose without mistaking simulation for production evidence.

## End-to-end schedule R099-V08-3

[Implementation schedule V08](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v08) · [Step 1](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#end-to-end-schedule-r099-v08-1) · [Step 2](../../tests/integration/composition_profiles.contract.md#end-to-end-schedule-r099-v08-2). Documentary acceptance only; not executed.

V08 independent observable: audit exact tuple, gating state and side-effect counters: positive minimal healthy/readiness only for the qualified local fixture, optional profile remains unqualified despite report similarity or successful minimal run. Record missing closure versus failed security disposition as distinct blockers; fixture/report does not supply real release attestation.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R099-V08-3 bind exact synthetic build, locked closure and profile to independent capability and provider-start counters; qualified minimal remains local, optional same-labelled request stays unqualified without separate closure/security disposition. Missing target or provider/dispatch observation makes Incomplete, not a successful no-start assertion. Keep security review disposition distinct from fixture evidence; neither can stand in for production sign-off.

## Build prerequisites and handoff R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Require exact build/target and resolved closure from samueldb-testkit/src/safe_rust_gate.rs; protected fixture invokes samueldb-security/src/authorization.rs only via admitted synthetic scope. Freeze independently approved control/review evidence before qualification aggregation, and hand distinct proof types to release readiness. Missing review or dependency provenance blocks qualification; simulations, source lints and valid companion inventory cannot be used as signed runtime readiness.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R099-V08-3: matching minimal approved profile evidence may permit its precise assembly, but unavailable optional dependency/review means blocked qualification. Reached optional provider activation absent exact proof is Fail; missing startup or evidence-validation observer is Incomplete, not permission via silence. Retain source/target tuples and review records by class, drain only owned synthetic attempt, rerun approved closure not a renamed report.

## Master clause reconciliation R120 M48-004

[Pinned master clause M48-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2954-L2954) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m48-004). Reviewed-partial; design only, runtime NotRun.

Security evidence must preserve exact security check identities, tool versions/digests, configuration, audit data snapshot and selected dependency/target scope. A structurally valid report from different tool version or unproved advisory snapshot leaves candidate unreviewed; do not infer approved absence of findings. Fixture positive matches all pinned inputs plus independently retained disposition evidence; signed review is distinct from synthetic report processing.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Required proof-kind separation for any claimed candidate; G1-V safe closure and scope controls cannot substitute independently approved security review for later runtime/provider profiles. Missing observed control or review blocks only its named profile/claim with optional capability disabled. Requalify exact source/toolchain/profile/provider/reviewer tuple after security-sensitive changes; a fixture verdict is never global readiness or deployment sign-off.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Approved test may read scoped synthetic verdicts from samueldb-security/src/authorization.rs and reviewed per-target proof in samueldb-testkit/src/safe_rust_gate.rs, never sign for policy/security reviewer or treat synthetic state as target deployment. Without verified provenance or reviewer disposition mark that readiness row blocked; don't widen capabilities because independent testcases happened to pass.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP25 release disposition worksheet: same passing synthetic operation/control corpus under two reviewed target tuples, one missing required reviewer/closure evidence. Independent readiness rule approves only matching signed/evidenced scope; when missing, no activation even if operation checks look green. Retain approved review scope and synthetic observation IDs in distinct origin kinds; this documentary fixture has no runtime or security signoff claim. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: tests/security/defensive_assurance.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R126 | Review section |
| Observability | L67: Implementation sign-off evidence R107 | Review section |
| Testing | L1: Rust contract: tests/security/defensive_assurance.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1C6F20C23E0F8A3692A5-813FFB0E44 | 12 | requirement_group |
| REQ-1C6F20C23E0F8A3692A5-6D2BA34116 | 17 | requirement_group |
| TEST-1C6F20C23E0F8A3692A5-A2E94225D0 | 22 | evidence_group |
| TEST-1C6F20C23E0F8A3692A5-E2DCB101A1 | 67 | evidence_group |
| TEST-1C6F20C23E0F8A3692A5-73CFC5ACB1 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R088; L48: Build two in-memory assurance verdicts with identical passing operational fixtures; remove only independent reviewer disposition for one required release boundary. Keep implementation fixture outcomes and release qualification evidence separately; candidate with omitted review cannot be marked qualified even when trace looks identical. Bind verdict to exact feature/profile/dependency tuple, and record missing evidence class rather than secret or participant details. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-1C6F20C23E0F8A3692A5-813FFB0E44, REQ-1C6F20C23E0F8A3692A5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R130; L102: Approved test may read scoped synthetic verdicts from samueldb-security/src/authorization.rs and reviewed per-target proof in samueldb-testkit/src/safe_rust_gate.rs, never sign for policy/security reviewer or treat synthetic state as target deployment. Without verified provenance or reviewer disposition mark that readiness row blocked; don't widen capabilities because independent testcases happened to pass.; existing IDs TEST-1C6F20C23E0F8A3692A5-73CFC5ACB1 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R116; L84: R099-V08-3: matching minimal approved profile evidence may permit its precise assembly, but unavailable optional dependency/review means blocked qualification. Reached optional provider activation absent exact proof is Fail; missing startup or evidence-validation observer is Incomplete, not permission via silence. Retain source/target tuples and review records by class, drain only owned synthetic attempt, rerun approved closure not a renamed report. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R133; L108: VP25 release disposition worksheet: same passing synthetic operation/control corpus under two reviewed target tuples, one missing required reviewer/closure evidence. Independent readiness rule approves only matching signed/evidenced scope; when missing, no activation even if operation checks look green. Retain approved review scope and synthetic observation IDs in distinct origin kinds; this documentary fixture has no runtime or security signoff claim. NotRun.; existing IDs TEST-1C6F20C23E0F8A3692A5-73CFC5ACB1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1C6F20C23E0F8A3692A5-813FFB0E44, REQ-1C6F20C23E0F8A3692A5-6D2BA34116 and existing verification identifiers TEST-1C6F20C23E0F8A3692A5-73CFC5ACB1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Defensive assurance harness checks documented fail-closed qualification gates using synthetic attestation and scope evidence, no runtime exploitation.

Controlling and related design paths: [49-audit-work-packages.md](../../docs/implementation/49-audit-work-packages.md) · [F56.md](../../docs/implementation/features/F56.md) · [F82.md](../../docs/implementation/features/F82.md).

### Normative behaviour and paired acceptance

**REQ-1C6F20C23E0F8A3692A5-R154-01.** Unsigned or missing qualification gate evidence MUST refuse readiness even if metadata claims healthy profile.

**TEST-1C6F20C23E0F8A3692A5-R154-01 (NotRun; verifies REQ-1C6F20C23E0F8A3692A5-R154-01).** NotRun: Supply unsigned synthetic readiness attestation and omit selected execution profile evidence; assert no profile enabled or runtime work dispatched.

**REQ-1C6F20C23E0F8A3692A5-R154-02.** Unverified dependency closure MUST NOT be accepted due to successful metadata parsing, and outward error MUST mask cross-tenant specifics.

**TEST-1C6F20C23E0F8A3692A5-R154-02 (NotRun; verifies REQ-1C6F20C23E0F8A3692A5-R154-02).** NotRun: Mark one required dependency provenance unknown in synthetic closure; assert qualification refused, no build activation, error excludes protected identity.

### Applicability and remaining decisions

Negative gate evidence is not actual defensive audit or production authorization.

**Open before D4:** Runtime assurance, dependency provenance and independent profile test execution remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Record positive/negative abstract qualification evidence packets bound to exact candidate build, provider/root/custody scope and independent expected allocation proof. No exploitation, actual provider calls, credential processing or real cryptographic operations. Compare missing current authority and missing authenticated allocation coverage separately; passing metadata/legacy evidence does not qualify the candidate.

Controlling design references: [171-p1r1-conformance-and-paths.md](../../docs/implementation/171-p1r1-conformance-and-paths.md) · [354-r052-protected-custody-evidence.md](../../docs/implementation/354-r052-protected-custody-evidence.md) · [media_profile.contract.md](../../crates/samueldb-storage-api/src/media_profile.contract.md).

**REQ-1C6F20C23E0F8A3692A5-R163-01.** MUST preserve evidence classes and block on missing required protected strong-ID authority or allocation witness.

**TEST-1C6F20C23E0F8A3692A5-R163-01 (NotRun; verifies REQ-1C6F20C23E0F8A3692A5-R163-01).** Proposed NotRun: one inert packet has matching structural checksum only, another has authenticated-range label but stale authority; both remain unqualified with different internal reasons.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Use inert trust fixtures and declared capability evidence; this is defensive qualification, no production exploitation. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [49-audit-work-packages.md](../../docs/implementation/49-audit-work-packages.md) · [F02.md](../../docs/implementation/features/F02.md) · [F21.md](../../docs/implementation/features/F21.md) · [F53.md](../../docs/implementation/features/F53.md) · [F56.md](../../docs/implementation/features/F56.md) · [F82.md](../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-1C6F20C23E0F8A3692A5-R193-01.** Missing required artifact qualification MUST prevent capability invocation, not be patched by local ad-hoc trust.

**TEST-1C6F20C23E0F8A3692A5-R193-01 (NotRun; verifies REQ-1C6F20C23E0F8A3692A5-R193-01).** Supply a synthetic profile requiring verified dependency evidence, omit evidence and observe zero extension/provider calls. Add approved exact evidence as positive control only where selected qualification permits; diagnostic omits private tokens. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified artifact/dependency attestation and isolated assurance harness..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

EXT0-BOOL-DESC defensive inert descriptor and capability-boundary verification, no production host test. New independently proposed verification-only attachment: existing source tests/security/defensive_assurance.rs as one private child module of crates/samueldb-extension-api/src/manifest.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector ext0-bool-desc (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/security/defensive_assurance.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-extension-api/Cargo.toml.contract.md) · [manifest.contract.md](../../crates/samueldb-extension-api/src/manifest.contract.md).

**REQ-1C6F20C23E0F8A3692A5-R196-01.** Complete matching effect-free descriptor MUST pass structural admission only; unsupported effects or count mismatch refuse without execution.

**TEST-1C6F20C23E0F8A3692A5-R196-01 (NotRun; verifies REQ-1C6F20C23E0F8A3692A5-R196-01).** NotRun: Declared node_count1 graph Const(false) structural match positive, node_count4 with actual3 InvalidShape, nonempty effects UnsupportedEffect. Independent exact descriptor and actual node count; no registry installation, external provider or evaluation on invalid descriptor. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** cryptographic attestation, actual locked graph and provider assurance remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/security/defensive_assurance.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-DEFENSIVE_ASSURANCE. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1C6F20C23E0F8A3692A5-R197-01.** Preserve exact approved role tests/security/defensive_assurance.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1C6F20C23E0F8A3692A5-R197-01 (NotRun; verifies REQ-1C6F20C23E0F8A3692A5-R197-01).** RV197-APPROVAL: compare exact tests/security/defensive_assurance.contract.md membership and scope VERIFY-DEFENSIVE_ASSURANCE with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Approved private EXT0 defensive descriptor attachment

**REQ-1C6F20C23E0F8A3692A5-R233-01.** Exact existing test path is a private manifest child only in selected EXT0 unit. Test positive matching inert descriptor, lengths and effect/version boundary; not production defense/security claim.

**TEST-1C6F20C23E0F8A3692A5-R233-01 (NotRun; verifies REQ-1C6F20C23E0F8A3692A5-R233-01).** Matching 1/1 shape accepted; declared4/actual3 invalid; effectful and version mismatch before budgets/graph. Exact selected test-only path; no external provider.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
