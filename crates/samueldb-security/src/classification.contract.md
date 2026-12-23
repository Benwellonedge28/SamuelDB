---
document_id: "SDB-DOC-C831C8CCB6D19CBA9457"
title: "Rust contract: crates/samueldb-security/src/classification.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/classification.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/classification.contract.md"
implementation_path: "crates/samueldb-security/src/classification.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C831C8CCB6D19CBA9457-9E73E878F3","REQ-C831C8CCB6D19CBA9457-53D0C7ED15","REQ-C831C8CCB6D19CBA9457-R153-01","REQ-C831C8CCB6D19CBA9457-R153-02","REQ-C831C8CCB6D19CBA9457-R193-01","REQ-C831C8CCB6D19CBA9457-R195-01","REQ-C831C8CCB6D19CBA9457-R196-01","REQ-C831C8CCB6D19CBA9457-R234-01"]
test_ids: ["TEST-C831C8CCB6D19CBA9457-2B1D6194EB","TEST-C831C8CCB6D19CBA9457-1D8A8BD5B9","TEST-C831C8CCB6D19CBA9457-97D40E00E0","TEST-C831C8CCB6D19CBA9457-R153-01","TEST-C831C8CCB6D19CBA9457-R153-02","TEST-C831C8CCB6D19CBA9457-R193-01","TEST-C831C8CCB6D19CBA9457-R195-01","TEST-C831C8CCB6D19CBA9457-R196-01","TEST-C831C8CCB6D19CBA9457-R234-01"]
referenced_requirement_ids: ["F21","F22","F23","F70"]
prior_document_sha256: "e0cc7bda819b787016fc4f490dd5cb611115e0182af4d41f22196369b0fa2d74"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "90dbf8419aa41e0b92831fe91484d0958948cf1cb5769c2f0c64b5d509b0caab"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C831C8CCB6D19CBA9457-9E73E878F3","REQ-C831C8CCB6D19CBA9457-53D0C7ED15"],"dependency":["TEST-C831C8CCB6D19CBA9457-97D40E00E0"],"verification":["TEST-C831C8CCB6D19CBA9457-97D40E00E0"]}}
paired_requirement_tests: [{"requirement":"REQ-C831C8CCB6D19CBA9457-R153-01","test":"TEST-C831C8CCB6D19CBA9457-R153-01","status":"NotRun"},{"requirement":"REQ-C831C8CCB6D19CBA9457-R153-02","test":"TEST-C831C8CCB6D19CBA9457-R153-02","status":"NotRun"},{"requirement":"REQ-C831C8CCB6D19CBA9457-R193-01","test":"TEST-C831C8CCB6D19CBA9457-R193-01","status":"NotRun"},{"requirement":"REQ-C831C8CCB6D19CBA9457-R195-01","test":"TEST-C831C8CCB6D19CBA9457-R195-01","status":"NotRun"},{"requirement":"REQ-C831C8CCB6D19CBA9457-R196-01","test":"TEST-C831C8CCB6D19CBA9457-R196-01","status":"NotRun"},{"requirement":"REQ-C831C8CCB6D19CBA9457-R234-01","test":"TEST-C831C8CCB6D19CBA9457-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact classification fact and policy operand encoding/current authority interface."}
r195_review: {"disposition":"SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["SEC0-FACT-PROJECTION: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-security/src/classification.rs

**Revision 017 ownership:** see [cross-crate authority decisions](../../../docs/implementation/83-cross-crate-authority-boundaries.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/classification.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource, typed effective tag evidence and policy epoch → scoped disclosure decision or named handling obligation.

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use the authorized context for effective tags and validate it against resource/scope/version. Do not recompute governance classification, directly import governance, or infer permission from missing tags. Evaluate required obligations and refuse/return indeterminate on unusable evidence.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied, expired or unsupported; redact existence-sensitive metadata

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revocation blocks further batches and retained anonymous evidence doesn't leak private row
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Attribute provenance and reclassification (R079)

Compare labels only under exact registered lattice edition. Incomparable/unknown evidence never silently weakens restrictions; require restrictive equivalent or refuse instead of lexicographic ranking.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ResolveEffectiveTag(verified local tags, inherited rules, taxonomy generation) → label plus provenance or unresolved.** Confirm all mandatory inherited inputs are from the same accepted taxonomy before computing declared handling obligations; no fallback to least restrictive label. Missing parent evidence means unresolved and blocks protected disclosure, even when local classification is readable.

## Paired interface R091 · K05

[Integration rule K05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k05) · [Counterpart](../../../crates/samueldb-governance/src/classification.contract.md).

**K05 consumer ← Governance Classification (crates/samueldb-governance/src/classification.rs).** Bind EffectiveTagEvidence to current scope and same object/classification generation before choosing approved disclosure or obligations. Same label text under a rotated taxonomy cannot authorize release until revalidated. Drop private classification references when publication is denied.

## Implementation acceptance R097-OPS-24

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D24.** A complete named taxonomy and applicable inherited evidence authorize a governed projection within current disclosure policy. Identical local label with an unresolved mandatory inherited restriction must not yield less restrictive output. Test release count zero for unknown ancestry and that all lookup leases close.

## End-to-end schedule R100-O06-2

[Implementation schedule O06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o06) · [Step 1](../../../crates/samueldb-governance/src/classification.contract.md#end-to-end-schedule-r100-o06-1) · [Step 3](../../../crates/samueldb-security/src/masking.contract.md#end-to-end-schedule-r100-o06-3). Documentary acceptance only; not executed.

**O06 · Gate scoped handling.** Match tag evidence to current policy, specific object/version and actor purpose before preparing disclosure. Taxonomy advances after evaluation in negative fixture: refuse old proof and release classification context. No output from unresolved generation.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Handling sign-off.** Compare effective tag witness against independent test taxonomy, matched object generation and complete inheritance. If required parent evidence is unresolved or label from prior generation, require no newly authorized disclosure and no least-restrictive default. Pin retirement and independent sink-byte counts must be observed, not inferred from output wording.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Consume exact owner scope, current effective classification/taxonomy facts and approved provenance, resolving mandatory inherited restrictions before deriving a scoped handling obligation. Pass decision to the intended disclosure/placement owner, not executable access from labels alone. Missing required fact or mismatched generation blocks protected handling rather than selecting a weaker tag.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Incompatible taxonomy or missing mandatory inherited evidence leaves effective handling unresolved, never defaults to permissive or lower classification. Staged output whose facts become stale is discarded before disclosure with leases released. Retry requires exact current object and taxonomy evidence and independent visibility check; same printable tag is insufficient.

## Master clause reconciliation R120 M20-020

[Pinned master clause M20-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1074-L1074) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m20-020). Reviewed-partial; design only, runtime NotRun.

A classification attached to an authorized export shall distinguish the source label from the effective derivative handling label. Deriving a visible projection cannot reduce restrictions merely because fields were masked; a lower class needs independently qualified transformation evidence and current governed classification. Unknown mandatory inputs remain unresolved and block handling under the requested protection profile.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Optional governed data handling for export/protected profiles requires exact taxonomy, mandatory inherited facts and live disclosure controls. First G1-V value/admission tests alone do not qualify class translation. Without facts keep protected projection suppressed or unresolved; requalify each target taxonomy/handling revision and never assume lowest class from unknown input.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Security consumes typed classification/fact evidence through allowed core/types/resource/platform/error seams; no direct governance, catalog, storage or observability import to infer unknown tags from raw fields. The classification input is evidence for policy, not executable permission. Unknown inherited data or taxonomy mismatch blocks disclosure, not permissive fallback.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Handling projection worksheet.** Approved known classified fact can support one exact allowed scoped handling projection. Substitute same printable tag from stale taxonomy or remove mandatory inherited provenance: no permissive default or unauthorized bytes. Compare source-generation and sink evidence independently. Free lookup/projection staging whether or not an audience gets allowed result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/classification.rs | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R126 | Review section |
| Observability | L57: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C831C8CCB6D19CBA9457-9E73E878F3 | 14 | requirement_group |
| REQ-C831C8CCB6D19CBA9457-53D0C7ED15 | 19 | requirement_group |
| TEST-C831C8CCB6D19CBA9457-2B1D6194EB | 24 | evidence_group |
| TEST-C831C8CCB6D19CBA9457-1D8A8BD5B9 | 57 | evidence_group |
| TEST-C831C8CCB6D19CBA9457-97D40E00E0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R086; L38: **ResolveEffectiveTag(verified local tags, inherited rules, taxonomy generation) → label plus provenance or unresolved.** Confirm all mandatory inherited inputs are from the same accepted taxonomy before computing declared handling obligations; no fallback to least restrictive label. Missing parent evidence means unresolved and blocks protected disclosure, even when local classification is readable. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Use the authorized context for effective tags and validate it against resource/scope/version. Do not recompute governance classification, directly import governance, or infer permission from missing tags. Evaluate required obligations and refuse/return indeterminate on unusable evidence.; existing IDs REQ-C831C8CCB6D19CBA9457-9E73E878F3, REQ-C831C8CCB6D19CBA9457-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R130; L92: **Dependency/authority guard:** Security consumes typed classification/fact evidence through allowed core/types/resource/platform/error seams; no direct governance, catalog, storage or observability import to infer unknown tags from raw fields. The classification input is evidence for policy, not executable permission. Unknown inherited data or taxonomy mismatch blocks disclosure, not permissive fallback.; existing IDs TEST-C831C8CCB6D19CBA9457-97D40E00E0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R116; L74: **Failure decisions:** Incompatible taxonomy or missing mandatory inherited evidence leaves effective handling unresolved, never defaults to permissive or lower classification. Staged output whose facts become stale is discarded before disclosure with leases released. Retry requires exact current object and taxonomy evidence and independent visibility check; same printable tag is insufficient. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R134; L98: **Handling projection worksheet.** Approved known classified fact can support one exact allowed scoped handling projection. Substitute same printable tag from stale taxonomy or remove mandatory inherited provenance: no permissive default or unauthorized bytes. Compare source-generation and sink evidence independently. Free lookup/projection staging whether or not an audience gets allowed result.; existing IDs TEST-C831C8CCB6D19CBA9457-97D40E00E0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C831C8CCB6D19CBA9457-9E73E878F3, REQ-C831C8CCB6D19CBA9457-53D0C7ED15 and existing verification identifiers TEST-C831C8CCB6D19CBA9457-97D40E00E0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ResolveEffectiveTag consumes mandatory inherited scopes and local verified tags tied to same accepted taxonomy generation; produces handling evidence or unresolved.

Controlling and related design paths: [classification.contract.md](../../samueldb-governance/src/classification.contract.md) · [policy.contract.md](policy.contract.md) · [masking.contract.md](masking.contract.md).

### Normative behaviour and paired acceptance

**REQ-C831C8CCB6D19CBA9457-R153-01.** Security handling MUST reject protected disclosure when mandatory inheritance evidence is missing.

**TEST-C831C8CCB6D19CBA9457-R153-01 (NotRun; verifies REQ-C831C8CCB6D19CBA9457-R153-01).** NotRun: Local public label supplied but parent ancestry not provided; assert unresolved and zero protected output.

**REQ-C831C8CCB6D19CBA9457-R153-02.** Tag text MUST NOT be used to widen authority across changed taxonomy versions.

**TEST-C831C8CCB6D19CBA9457-R153-02 (NotRun; verifies REQ-C831C8CCB6D19CBA9457-R153-02).** NotRun: Rotate taxonomy where same display tag carries restrictive obligation; reuse old EffectiveTagEvidence and assert refusal until new generation proof.

### Applicability and remaining decisions

Governance owns taxonomy/classification facts; security derives qualified handling obligations.

**Open before D4:** Exact label encoding and policy qualification remain unresolved.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Consume current classification facts as typed owner-issued evidence of taxonomy and inheritance, then bind handling decision to exact scope and version. Deny protected disclosure where mandatory facts are missing; equal label strings under different taxonomy do not establish equivalence or permission.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [classification.contract.md](../../samueldb-governance/src/classification.contract.md) · [masking.contract.md](masking.contract.md).

**REQ-C831C8CCB6D19CBA9457-R193-01.** Security classification must preserve governance authority identity and mandatory inherited obligations.

**TEST-C831C8CCB6D19CBA9457-R193-01 (NotRun; verifies REQ-C831C8CCB6D19CBA9457-R193-01).** Same label text from old and new taxonomy with different inherited handling; old unverified record cannot satisfy current disclosure check and no protected fields are emitted.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact classification fact and policy operand encoding/current authority interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### SEC0-FACT-PROJECTION selected local contract

Own fixture classification handling rank Public<Internal<Confidential<Restricted and exact expected Basis. Only admitted verified complete inheritance fact with exact matching basis compares rank to supplied synthetic clearance and yields CandidateEligible/Ineligible. Unknown/mismatched/incomplete ⇒ Unknown. Never recompute taxonomy or convert label string to proof; no actual authorization.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [173-auth1-row-field-and-plan-obligations.md](../../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [09-security-and-crypto-profile.md](../../../docs/implementation/09-security-and-crypto-profile.md) · [policy_expression.contract.md](policy_expression.contract.md) · [masking.contract.md](masking.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-C831C8CCB6D19CBA9457-R195-01.** Handling MUST fail closed on missing inheritance or stale basis and avoid granting from equal label text.

**TEST-C831C8CCB6D19CBA9457-R195-01 (NotRun; verifies REQ-C831C8CCB6D19CBA9457-R195-01).** Verified Restricted with complete inheritance, clearance Confidential ⇒ Ineligible; same with Restricted ⇒ CandidateEligible only. Incomplete inheritance at same label ⇒ Unknown; old gen ⇒ Unknown.

**Design handoff disposition:** SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-security/src/classification.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SEC0-FACT-PROJECTION. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C831C8CCB6D19CBA9457-R196-01.** Preserve exact approved role crates/samueldb-security/src/classification.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C831C8CCB6D19CBA9457-R196-01 (NotRun; verifies REQ-C831C8CCB6D19CBA9457-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-security/src/classification.contract.md membership and scope SEC0-FACT-PROJECTION with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exact local handling comparison

**REQ-C831C8CCB6D19CBA9457-R234-01.** Require matching basis, independently observed verified and complete mandatory label inheritance; compare fixture label rank to clearance; CandidateEligible not disclosure grant, stale/unknown/incomplete returns Unknown.

**TEST-C831C8CCB6D19CBA9457-R234-01 (NotRun; verifies REQ-C831C8CCB6D19CBA9457-R234-01).** Combine 128 clearance/label/completeness/verification/projection observations; unknown prevents selected protected output.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
