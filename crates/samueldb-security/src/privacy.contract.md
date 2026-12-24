---
document_id: "SDB-DOC-D39758F14D476F7A005E"
title: "Rust contract: crates/samueldb-security/src/privacy.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/privacy.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/privacy.contract.md"
implementation_path: "crates/samueldb-security/src/privacy.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D39758F14D476F7A005E-813FFB0E44","REQ-D39758F14D476F7A005E-6D2BA34116","REQ-D39758F14D476F7A005E-R153-01","REQ-D39758F14D476F7A005E-R153-02","REQ-D39758F14D476F7A005E-R162-01","REQ-D39758F14D476F7A005E-R163-01","REQ-D39758F14D476F7A005E-R193-01","REQ-D39758F14D476F7A005E-R196-01","REQ-D39758F14D476F7A005E-R197-01","REQ-D39758F14D476F7A005E-R234-01"]
test_ids: ["TEST-D39758F14D476F7A005E-A2E94225D0","TEST-D39758F14D476F7A005E-E2DCB101A1","TEST-D39758F14D476F7A005E-374CE85C3B","TEST-D39758F14D476F7A005E-R153-01","TEST-D39758F14D476F7A005E-R153-02","TEST-D39758F14D476F7A005E-R162-01","TEST-D39758F14D476F7A005E-R163-01","TEST-D39758F14D476F7A005E-R193-01","TEST-D39758F14D476F7A005E-R196-01","TEST-D39758F14D476F7A005E-R197-01","TEST-D39758F14D476F7A005E-R234-01"]
referenced_requirement_ids: ["F21","F22","F23","F70","P099"]
prior_document_sha256: "6af2e3edf14d945c3c990d0a7d2f80e52a75575379b79720038dbbf985b4e0f5"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e378625b4f8c0c870bc8ad27b71ad0fa37410a8e22a492835b32f2981d820320"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D39758F14D476F7A005E-813FFB0E44","REQ-D39758F14D476F7A005E-6D2BA34116"],"dependency":["TEST-D39758F14D476F7A005E-374CE85C3B"],"verification":["TEST-D39758F14D476F7A005E-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-D39758F14D476F7A005E-R153-01","test":"TEST-D39758F14D476F7A005E-R153-01","status":"NotRun"},{"requirement":"REQ-D39758F14D476F7A005E-R153-02","test":"TEST-D39758F14D476F7A005E-R153-02","status":"NotRun"},{"requirement":"REQ-D39758F14D476F7A005E-R162-01","test":"TEST-D39758F14D476F7A005E-R162-01","status":"NotRun"},{"requirement":"REQ-D39758F14D476F7A005E-R163-01","test":"TEST-D39758F14D476F7A005E-R163-01","status":"NotRun"},{"requirement":"REQ-D39758F14D476F7A005E-R193-01","test":"TEST-D39758F14D476F7A005E-R193-01","status":"NotRun"},{"requirement":"REQ-D39758F14D476F7A005E-R196-01","test":"TEST-D39758F14D476F7A005E-R196-01","status":"NotRun"},{"requirement":"REQ-D39758F14D476F7A005E-R197-01","test":"TEST-D39758F14D476F7A005E-R197-01","status":"NotRun"},{"requirement":"REQ-D39758F14D476F7A005E-R234-01","test":"TEST-D39758F14D476F7A005E-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact privacy mechanism, derivative policy and release interface."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["SEC1-LOCAL-CUSTODY: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-security/src/privacy.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/privacy.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource and governed epoch → decision/scope/exposure or transformation

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied, expired or unsupported; redact existence-sensitive metadata

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revocation blocks further batches and retained anonymous evidence doesn't leak private row
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Attribute provenance and reclassification (R079)

Separate current facts from old evidence and current visibility to past receipts. Invalidate stale authorization cache without erasing valid historical proof or exposing private attributes.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M20-021](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-021).

Track governed erasure and disclosure as separate actions. A nondisclosing read refusal or deletion mark must not certify purge while retention, historical export or independent backups remain unresolved. Record affected lineage and exact admissible evidence; expose only currently permitted state.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ApprovePurposeExposure(classified artifact, actor purpose, destination audience, pinned effective policy) → bounded disclosure intent or refusal.** Validate purpose and downstream handling independently from original read access. Operator allowed to inspect one scoped record cannot export anonymized data unless its export purpose and projection qualify separately.

## Paired interface R091 · K06

[Integration rule K06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k06) · [Counterpart](../../../crates/samueldb-security/src/share_grant.contract.md).

**K06 producer → Security Share Grant (crates/samueldb-security/src/share_grant.rs).** Issue inert BoundedPurposeExposure tied to exact recipient, purpose, artifact class and policy revision after authorized disclosure review. An approved derivative does not prove eligibility of its original. Suppress refused projection and release evaluation budget.

## Paired interface R093 · U05

[Integration rule U05](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u05) · [Counterpart](../../../crates/samueldb-governance/src/private_releases.contract.md).

**U05 producer → Governance Private Releases (crates/samueldb-governance/src/private_releases.rs).** Project immutable purpose, privacy domain and allowed audience/template evidence, withholding raw classified inputs or authority to spend budget. Inspection rights alone do not qualify a release request. A change of purpose refuses new projection and drops evaluation context.

## Implementation acceptance R097-OPS-31

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D31.** Actor allowed to inspect object under one purpose asks approved report with distinct audience identity. Explicit purpose and projection review can authorize allowed descriptive output only; inspection grant by itself cannot authorize downstream export or release-derived equality tokens. Suppressed result releases private evidence quota and emits zero bytes.

## End-to-end schedule R098-O06-1

[Implementation schedule O06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o06) · [Step 2](../../../crates/samueldb-security/src/share_grant.contract.md#end-to-end-schedule-r098-o06-2) · [Step 3](../../../crates/samueldb-security/src/policy_fence.contract.md#end-to-end-schedule-r098-o06-3). Documentary acceptance only; not executed.

**O06 · Bound purpose.** Permit exact derivative identity/version for one declared recipient and classified purpose; inspection of the source asset does not substitute. Rotate recipient grant before transfer in negative fixture; withhold a new bounded intent and dispose classification evidence on both paths.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Purpose sign-off.** Bind permitted purpose, artifact and specific approved disclosure audience; compare projection against independently scoped policy expectation and actual disposition. Read or inspect-only grant cannot authorize export or private statistical release, with zero bytes and no budget spend in denial. Retire private contextual evidence on both branches.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Match classified immutable object, current actor purpose and requested audience under existing governed policy before issuing scoped disclosure evidence. This evidence precedes data release and remains narrower than storage read access. Missing accepted purpose/destination proof refuses or suppresses; do not treat inspection, anonymization assertion or previous permitted export as current approval.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Inspection entitlement lacking eligible export purpose/recipient creates no release intent or spend; destroy unapproved projection staging before publication. Purpose revocation after accepted authorized release blocks additional data but cannot certify earlier bytes recalled. Retry exact approved objective with fresh recipient/context evidence and separate original resolution if earlier release remains unknown.

## Master clause reconciliation R117 M21-011

[Pinned master clause M21-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1090-L1090) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m21-011). Reviewed-partial; design only, runtime NotRun.

Bind purpose, artifact identity, approved data granularity and audience in the same disclosure decision. Aggregate-only purpose cannot authorize per-row evidence or a warrant to refresh stale audience data. Where purpose and classification permit only bounded projection, narrowing the requested slice must not implicitly expand the allowed fields or remove suppression of small populations.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Privacy-aware disclosure or summarized export beyond G1-V local prototype needs independently qualified purpose/audience, exact transformation policy and revoke-before-release controls. If missing withhold derived output and no privacy claims from terminology; requalify each exact scope, artifact and sink rather than extending a local inspection grant.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Security evaluates exact purpose, classification and audience over supplied typed owner facts; it does not import governance budget, query or export implementation to spend/resample or publish its own release. Missing required purpose/scope blocks projection independently of inspection access. Previously released evidence is not a grant for wider audience or new source material.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Purpose restriction worksheet.** An actor can view one scoped synthetic record for operational inspection, but report export targets a different purpose/audience. Positive separately approved report projects only eligible aggregate evidence; inspection-only negative must create zero export bytes or private-release budget activity. Record governed decision and independent sink/accounting observations, not raw sensitive input or remaining private allowance.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/privacy.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R126 | Review section |
| Observability | L67: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D39758F14D476F7A005E-813FFB0E44 | 12 | requirement_group |
| REQ-D39758F14D476F7A005E-6D2BA34116 | 17 | requirement_group |
| TEST-D39758F14D476F7A005E-A2E94225D0 | 22 | evidence_group |
| TEST-D39758F14D476F7A005E-E2DCB101A1 | 67 | evidence_group |
| TEST-D39758F14D476F7A005E-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: **ApprovePurposeExposure(classified artifact, actor purpose, destination audience, pinned effective policy) → bounded disclosure intent or refusal.** Validate purpose and downstream handling independently from original read access. Operator allowed to inspect one scoped record cannot export anonymized data unless its export purpose and projection qualify separately. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-D39758F14D476F7A005E-813FFB0E44, REQ-D39758F14D476F7A005E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R130; L102: **Dependency/authority guard:** Security evaluates exact purpose, classification and audience over supplied typed owner facts; it does not import governance budget, query or export implementation to spend/resample or publish its own release. Missing required purpose/scope blocks projection independently of inspection access. Previously released evidence is not a grant for wider audience or new source material.; existing IDs TEST-D39758F14D476F7A005E-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R116; L84: **Failure decisions:** Inspection entitlement lacking eligible export purpose/recipient creates no release intent or spend; destroy unapproved projection staging before publication. Purpose revocation after accepted authorized release blocks additional data but cannot certify earlier bytes recalled. Retry exact approved objective with fresh recipient/context evidence and separate original resolution if earlier release remains unknown. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R134; L108: **Purpose restriction worksheet.** An actor can view one scoped synthetic record for operational inspection, but report export targets a different purpose/audience. Positive separately approved report projects only eligible aggregate evidence; inspection-only negative must create zero export bytes or private-release budget activity. Record governed decision and independent sink/accounting observations, not raw sensitive input or remaining private allowance.; existing IDs TEST-D39758F14D476F7A005E-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D39758F14D476F7A005E-813FFB0E44, REQ-D39758F14D476F7A005E-6D2BA34116 and existing verification identifiers TEST-D39758F14D476F7A005E-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ApprovePurposeExposure consumes classified artifact, purpose, destination audience and effective policy; yields bounded disclosure intent or refusal.

Controlling and related design paths: [share_grant.contract.md](share_grant.contract.md) · [private_releases.contract.md](../../samueldb-governance/src/private_releases.contract.md).

### Normative behaviour and paired acceptance

**REQ-D39758F14D476F7A005E-R153-01.** Permission to inspect source MUST NOT automatically authorize disclosure of derivative under a different purpose.

**TEST-D39758F14D476F7A005E-R153-01 (NotRun; verifies REQ-D39758F14D476F7A005E-R153-01).** NotRun: Allow source inspection for service diagnosis but request anonymized external export; assert no exposure intent unless purpose independently approved.

**REQ-D39758F14D476F7A005E-R153-02.** Disclosure intent MUST bind artifact class, exact recipient and purpose; it MUST NOT qualify original content based on derivative permission.

**TEST-D39758F14D476F7A005E-R153-02 (NotRun; verifies REQ-D39758F14D476F7A005E-R153-02).** NotRun: Approve transcript for recipient A; request original audio using same purpose evidence and assert no authorization context.

### Applicability and remaining decisions

Security narrows disclosure; governance private releases owns scoped privacy budget evidence, not security policy.

**Open before D4:** Qualified derivative policy and actual privacy mechanism remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-D39758F14D476F7A005E-R162-01.** MUST distinguish eligible target results from private full-extent facts. Only authorized as-of metadata and terminal outcome eligibility through the selected cursor may leave the read path; no later existence, IDs, timing-derived per-record progress logs or counters in user results.

**TEST-D39758F14D476F7A005E-R162-01 (NotRun; verifies REQ-D39758F14D476F7A005E-R162-01).** NotRun: Compare independently valid extents with matching authorized selected prefix and different later reserves; after accounting for externally supplied extent identity, expose no difference in projected row/receipt/allocator fields or emitted progress diagnostics.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected-candidate defensive authority boundary only. Preserve each existing profile. No new policy grammar, cryptographic mechanism, dependency edge, data effect or release authority.

Controlling design references: [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-D39758F14D476F7A005E-R163-01.** MUST check release eligibility and authorized recipient, purpose, extent and projection independently before exposing any protected view. Treat successful private full-coverage verification as necessary evidence, never disclosure permission; withhold unauthorized identifiers and diagnostics on failure.

**TEST-D39758F14D476F7A005E-R163-01 (NotRun; verifies REQ-D39758F14D476F7A005E-R163-01).** NotRun: All archive members validate but one unauthorised projection path asks for a secondary recipient. No partial intermediate, member identity or later receipt leaks to that recipient.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Separate private verification/materialization and public exposure decision: admitted derivative scope includes exact purpose, recipient, source cut and allowed projection. Keep counts, provenance and identifiers for out-of-scope portions private even if digest verified; failure exposes only owner's permitted error projection.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [evidence_scope.contract.md](../../samueldb-governance/src/evidence_scope.contract.md) · [private_releases.contract.md](../../samueldb-governance/src/private_releases.contract.md).

**REQ-D39758F14D476F7A005E-R193-01.** Private full verification must not widen derivative release metadata or authority.

**TEST-D39758F14D476F7A005E-R193-01 (NotRun; verifies REQ-D39758F14D476F7A005E-R193-01).** Verified derivative includes permitted rows and restricted later record. Authorized recipient receives only permitted projection/metadata; substituting recipient or purpose before release refuses with no later-record indication.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact privacy mechanism, derivative policy and release interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exact derivative eligibility comparison on immutable full source Basis + projection_id and independently observed source and recipient authorization facts. Both must be positive, current and exact. Unknown/missing ⇒ Unresolved; mismatched or false ⇒ Denied with no data/projection payload. CandidateEligible is local private proposal, not actual privacy transformation, anonymous guarantee or release. Explicit negative or mismatch has priority over missing/unknown evidence; otherwise missing/unknown is unresolved. No partial output.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_admin.contract.md](policy_admin.contract.md) · [policy_fence.contract.md](policy_fence.contract.md) · [share_grant.contract.md](share_grant.contract.md) · [retention.contract.md](retention.contract.md) · [audit.contract.md](audit.contract.md) · [lib.contract.md](lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md).

**REQ-D39758F14D476F7A005E-R196-01.** SEC1 privacy MUST preserve distinct source and recipient rights and require exact projection identity before candidate.

**TEST-D39758F14D476F7A005E-R196-01 (NotRun; verifies REQ-D39758F14D476F7A005E-R196-01).** SEC1-P: exact source positive + recipient unknown ⇒ Unresolved; recipient=B substituted under A record ⇒ Denied; both exact positive and projection matches ⇒ CandidateEligible only, zero data output.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/privacy.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SEC1-LOCAL-CUSTODY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D39758F14D476F7A005E-R197-01.** Preserve exact approved role crates/samueldb-security/src/privacy.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D39758F14D476F7A005E-R197-01 (NotRun; verifies REQ-D39758F14D476F7A005E-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/privacy.contract.md membership and scope SEC1-LOCAL-CUSTODY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exact derivative evidence precedence

**REQ-D39758F14D476F7A005E-R234-01.** Require independent exact current source and recipient observations plus matching nonzero projection ID; explicit negative/stale dominates unknown, else unknown unresolved, only all positive candidate. No actual privacy result.

**TEST-D39758F14D476F7A005E-R234-01 (NotRun; verifies REQ-D39758F14D476F7A005E-R234-01).** Matching facts candidate, changed projection denied, unknown plus negative denied.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
