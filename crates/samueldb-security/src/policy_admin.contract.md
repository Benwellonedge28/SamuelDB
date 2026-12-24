---
document_id: "SDB-DOC-43A20C15CD93F7A065F9"
title: "Contract: crates/samueldb-security/src/policy_admin.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/policy_admin.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/policy_admin.contract.md"
implementation_path: "crates/samueldb-security/src/policy_admin.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-43A20C15CD93F7A065F9-R153-01","REQ-43A20C15CD93F7A065F9-R153-02","REQ-43A20C15CD93F7A065F9-R193-01","REQ-43A20C15CD93F7A065F9-R196-01","REQ-43A20C15CD93F7A065F9-R197-01","REQ-43A20C15CD93F7A065F9-R234-01"]
test_ids: ["TEST-43A20C15CD93F7A065F9-F7A86C685F","TEST-43A20C15CD93F7A065F9-5396811B67","TEST-43A20C15CD93F7A065F9-0DE88809FB","TEST-43A20C15CD93F7A065F9-R153-01","TEST-43A20C15CD93F7A065F9-R153-02","TEST-43A20C15CD93F7A065F9-R193-01","TEST-43A20C15CD93F7A065F9-R196-01","TEST-43A20C15CD93F7A065F9-R197-01","TEST-43A20C15CD93F7A065F9-R234-01"]
referenced_requirement_ids: []
prior_document_sha256: "5212774097fbd8e52e16b0ccbaec4657900fedaffae00d045699a945f107383b"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef4e0e31a83f8c1a9d8937c735eae5a258274dca27fb8927a5f793f8e9d1d108"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-43A20C15CD93F7A065F9-0DE88809FB"],"verification":["TEST-43A20C15CD93F7A065F9-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-43A20C15CD93F7A065F9-R153-01","test":"TEST-43A20C15CD93F7A065F9-R153-01","status":"NotRun"},{"requirement":"REQ-43A20C15CD93F7A065F9-R153-02","test":"TEST-43A20C15CD93F7A065F9-R153-02","status":"NotRun"},{"requirement":"REQ-43A20C15CD93F7A065F9-R193-01","test":"TEST-43A20C15CD93F7A065F9-R193-01","status":"NotRun"},{"requirement":"REQ-43A20C15CD93F7A065F9-R196-01","test":"TEST-43A20C15CD93F7A065F9-R196-01","status":"NotRun"},{"requirement":"REQ-43A20C15CD93F7A065F9-R197-01","test":"TEST-43A20C15CD93F7A065F9-R197-01","status":"NotRun"},{"requirement":"REQ-43A20C15CD93F7A065F9-R234-01","test":"TEST-43A20C15CD93F7A065F9-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact policy change encoding, approval/CAS and outcome-resolution interface."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["SEC1-LOCAL-CUSTODY: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-security/src/policy_admin.rs

**Proposed Safe Rust source, not implemented.** Owner: security. [Design](../../../docs/implementation/178-sdl-pol1-administration.md) · [Qualification](../../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Validate canonical bound plan, current old-policy authority, scoped activation idempotency and transaction CAS.

## Acceptance
L04–L08: no self-activation, stale approval or duplicate outcome.

## Attribute provenance and reclassification (R079)

Activate once through exact scoped operation/digest and expected-generation CAS. Verify original authority authorizes transformation. Issuer-key change or reclassification invalidates older approval evidence before effects.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**SubmitPolicyChange(bound canonical candidate, old-generation approval, operation receipt identity) → activation result or refusal.** Resolve original idempotent identity, verify the current old policy approves exact normalized change, then invoke owner CAS. Proposal granting its own issuer approval cannot self-activate. If approval is withdrawn before CAS, active generation stays untouched.

## Paired interface R089 · O11

[Integration rule O11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o11) · [Counterpart](../../../crates/samueldb-cli/src/commands/user.contract.md).

**O11 consumer ← CLI User command (crates/samueldb-cli/src/commands/user.rs).** Resolve original operation identity, verify predecessor policy authority and exact canonical subject action, then compare predecessor via owner CAS. An authorized unchanged proposal can activate once; changed subject or stale revision cannot apply even with a prior preview. Retire private staging on refusal.

## Implementation acceptance R095-OPS-23

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B23.** Stage policy candidate C under epoch 8 and current old-policy approval A. Same compatible exact C may activate once. It cannot authorize a different candidate C2, activate itself via permissions it would introduce, or use A after epoch changes. Confirm zero writes for these refusers and release staging evidence privately.

## End-to-end schedule R101-O02-3

[Implementation schedule O02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o02) · [Step 1](../../../crates/samueldb-cli/src/commands/user.contract.md#end-to-end-schedule-r101-o02-1) · [Step 2](../../../crates/samueldb-security/src/permission.contract.md#end-to-end-schedule-r101-o02-2). Documentary acceptance only; not executed.

**O02 · Compare and submit.** Verify old-policy approval and expected generation atomically at owner transition. Same exact authorized action can activate once; intervening revision or target subject substitution yields conflict/refusal without rebasing. Return original disposition on authorized replay and dispose stale staging.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Policy transition signoff.** Capture canonical approved operation digest, pre-existing policy authorization and exact owner CAS records, all scoped to actor/request. Run wrong digest/changed predecessor control and independently prove generation and active policy unchanged. Authorized original replay returns prior disposition without activating a successor or leaking old privileged policy.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Compile/validate a candidate against the current old-policy authority and exact scoped identity before proposing it to the existing owner-mediated activation path. The candidate view and its digest remain inert until expected-generation CAS. Missing original authorization or stale activation state blocks the owner handoff; retain existing authority and never use permissions introduced by the proposal to approve itself.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Preview, changed digest or old-policy denial cannot self-activate, so close staging and show no CAS effect. Candidate losing expected-generation compare never becomes active; fresh validation/approval required rather than automatic rebase. If response after CAS is lost, resolve original identity through owner and never issue a second activation based on timeout.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/178-sdl-pol1-administration.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind approval to canonical policy semantic change plus exact predecessor and actor/scoped operation identity, not raw textual formatting or a display name. Even authorization to inspect candidate cannot authorize its application. Before CAS use the current old-policy authority, and unresolved prior outcome must be resolved exactly; the proposed permissions never justify their own publication.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional SDL-POL1 administration is separate from existing scoped AUTH1 decision gate and G1-V synthetic local admission. Require semantic lowering equivalence, old-policy approvals, generation CAS and no self-grant controls before advertising apply. If missing, disable the language administration route; any separately qualified owner policy operation retains original semantics without fallback reinterpretation.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Security checks canonical exact policy proposal and old-policy authority via existing owner-provided transition interface, not direct catalog, transaction or migration crate imports. Publishing CAS remains with the existing owner. Old authorization, changed digest or unknown original transition blocks new activation; a proposal cannot enact itself or resolve predecessor by replacement.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Optional SDL-POL1 activation worksheet.** Run one candidate under proved old-policy approval and expected catalog generation; independent owner CAS trace records one qualified activation. Keep currently qualified AUTH1 unaffected when separately admitted old-generation/stale or self-grant proposal is refused. Retain canonical digest, predecessor generation and denied activation count; parser success alone does not qualify.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R130 | Review section |
| Requirements | L55: literal candidate | Review context |
| Invariants | L49: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L53: literal candidate | Review context |
| Security | L1: Contract: crates/samueldb-security/src/policy_admin.rs | Review section |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R124 | Review section |
| Observability | L39: Implementation sign-off evidence R103 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-43A20C15CD93F7A065F9-F7A86C685F | 8 | evidence_group |
| TEST-43A20C15CD93F7A065F9-5396811B67 | 39 | evidence_group |
| TEST-43A20C15CD93F7A065F9-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: **SubmitPolicyChange(bound canonical candidate, old-generation approval, operation receipt identity) → activation result or refusal.** Resolve original idempotent identity, verify the current old policy approves exact normalized change, then invoke owner CAS. Proposal granting its own issuer approval cannot self-activate. If approval is withdrawn before CAS, active generation stays untouched. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R130; L74: **Dependency/authority guard:** Security checks canonical exact policy proposal and old-policy authority via existing owner-provided transition interface, not direct catalog, transaction or migration crate imports. Publishing CAS remains with the existing owner. Old authorization, changed digest or unknown original transition blocks new activation; a proposal cannot enact itself or resolve predecessor by replacement.; existing IDs TEST-43A20C15CD93F7A065F9-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: **Failure decisions:** Preview, changed digest or old-policy denial cannot self-activate, so close staging and show no CAS effect. Candidate losing expected-generation compare never becomes active; fresh validation/approval required rather than automatic rebase. If response after CAS is lost, resolve original identity through owner and never issue a second activation based on timeout. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: **Optional SDL-POL1 activation worksheet.** Run one candidate under proved old-policy approval and expected catalog generation; independent owner CAS trace records one qualified activation. Keep currently qualified AUTH1 unaffected when separately admitted old-generation/stale or self-grant proposal is refused. Retain canonical digest, predecessor generation and denied activation count; parser success alone does not qualify.; existing IDs TEST-43A20C15CD93F7A065F9-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SubmitPolicyChange resolves original operation identity, exact canonical candidate, current predecessor approval and owner CAS.

Controlling and related design paths: [policy.contract.md](policy.contract.md) · [policy_expression.contract.md](policy_expression.contract.md) · [user.contract.md](../../samueldb-cli/src/commands/user.contract.md).

### Normative behaviour and paired acceptance

**REQ-43A20C15CD93F7A065F9-R153-01.** A proposed policy change MUST NOT authorize itself using its intended new policy.

**TEST-43A20C15CD93F7A065F9-R153-01 (NotRun; verifies REQ-43A20C15CD93F7A065F9-R153-01).** NotRun: Candidate adds approval to submitter not authorized under predecessor; assert denial and no active generation change.

**REQ-43A20C15CD93F7A065F9-R153-02.** Current predecessor approval and candidate digest MUST agree at activation CAS.

**TEST-43A20C15CD93F7A065F9-R153-02 (NotRun; verifies REQ-43A20C15CD93F7A065F9-R153-02).** NotRun: Approve exact candidate C for generation G; alter C to add another role or advance G before activation. Assert stale/conflict and no new activation.

### Applicability and remaining decisions

Administration does not own transaction CAS implementation or bypass current policy.

**Open before D4:** Canonical change encoding and durable loss-of-response resolution remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Represent candidate policy change and predecessor as immutable approved identities, then consult owner CAS under current predecessor authorization; the candidate's own grants cannot justify its activation. If publication response is lost, resolve original change identity before creating another generation or accepting candidate permissions.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [user.contract.md](../../samueldb-cli/src/commands/user.contract.md) · [policy_fence.contract.md](policy_fence.contract.md).

**REQ-43A20C15CD93F7A065F9-R193-01.** Activation outcome and candidate contents remain independent until predecessor-fenced publication proof.

**TEST-43A20C15CD93F7A065F9-R193-01 (NotRun; verifies REQ-43A20C15CD93F7A065F9-R193-01).** Candidate C grants its sponsor new rights, approved by predecessor actor. CAS reply lost. Sponsor cannot use C's grant until authoritative current generation proves C, nor retry with C2.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact policy change encoding, approval/CAS and outcome-resolution interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exact predecessor policy proposal compare current record tenant/revision/digest to expected, validate same predecessor-bound independent positive approval fact (candidate authority not used), check proposed revision=checked prior+1. Return immutable next-record plan only, exact prior/current binding; canonical digest supplied by owner, no actual hashing/CAS/publication. Refuse stale/unknown/mismatch without effect.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_fence.contract.md](policy_fence.contract.md) · [privacy.contract.md](privacy.contract.md) · [share_grant.contract.md](share_grant.contract.md) · [retention.contract.md](retention.contract.md) · [audit.contract.md](audit.contract.md) · [lib.contract.md](lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md).

**REQ-43A20C15CD93F7A065F9-R196-01.** SEC1 admin MUST bind proposal to actual predecessor approval and exact generation successor, not candidate self-authorization.

**TEST-43A20C15CD93F7A065F9-R196-01 (NotRun; verifies REQ-43A20C15CD93F7A065F9-R196-01).** SEC1-A: current tenantA rev3 digestA, prior approval rev3 and proposed rev4 digestB → plan; changed current rev4 or approval only rev4 refuses; max rev refuses, no runtime policy change.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/policy_admin.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SEC1-LOCAL-CUSTODY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-43A20C15CD93F7A065F9-R197-01.** Preserve exact approved role crates/samueldb-security/src/policy_admin.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-43A20C15CD93F7A065F9-R197-01 (NotRun; verifies REQ-43A20C15CD93F7A065F9-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/policy_admin.contract.md membership and scope SEC1-LOCAL-CUSTODY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exact predecessor-bound private policy plan

**REQ-43A20C15CD93F7A065F9-R234-01.** Match current exact tenant/revision/digest and expected predecessor; independent matching current predecessor approval fact, checked +1 revision, immutable proposal only, no policy installation.

**TEST-43A20C15CD93F7A065F9-R234-01 (NotRun; verifies REQ-43A20C15CD93F7A065F9-R234-01).** Exact revision3→4 succeeds as proposal, candidate-generation approval and stale predecessor refuse.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
