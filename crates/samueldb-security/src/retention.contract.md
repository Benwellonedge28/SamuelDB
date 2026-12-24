---
document_id: "SDB-DOC-C177E5CEA9666177425F"
title: "Rust contract: crates/samueldb-security/src/retention.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/retention.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/retention.contract.md"
implementation_path: "crates/samueldb-security/src/retention.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C177E5CEA9666177425F-813FFB0E44","REQ-C177E5CEA9666177425F-6D2BA34116","REQ-C177E5CEA9666177425F-R153-01","REQ-C177E5CEA9666177425F-R153-02","REQ-C177E5CEA9666177425F-R193-01","REQ-C177E5CEA9666177425F-R196-01","REQ-C177E5CEA9666177425F-R197-01","REQ-C177E5CEA9666177425F-R234-01"]
test_ids: ["TEST-C177E5CEA9666177425F-A2E94225D0","TEST-C177E5CEA9666177425F-275DA258E8","TEST-C177E5CEA9666177425F-73436B18C9","TEST-C177E5CEA9666177425F-R153-01","TEST-C177E5CEA9666177425F-R153-02","TEST-C177E5CEA9666177425F-R193-01","TEST-C177E5CEA9666177425F-R196-01","TEST-C177E5CEA9666177425F-R197-01","TEST-C177E5CEA9666177425F-R234-01"]
referenced_requirement_ids: ["F21","F22","F23","F70"]
prior_document_sha256: "f95ef99ecd89ec4ed0fa7bdb8d6188b3a517014e7de13346d9f81cab37029774"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1670e2a61607abb1f661e131e812779854b3a40daa864727bd60b8a70bd1d5dd"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C177E5CEA9666177425F-813FFB0E44","REQ-C177E5CEA9666177425F-6D2BA34116"],"dependency":["TEST-C177E5CEA9666177425F-73436B18C9"],"verification":["TEST-C177E5CEA9666177425F-73436B18C9"]}}
paired_requirement_tests: [{"requirement":"REQ-C177E5CEA9666177425F-R153-01","test":"TEST-C177E5CEA9666177425F-R153-01","status":"NotRun"},{"requirement":"REQ-C177E5CEA9666177425F-R153-02","test":"TEST-C177E5CEA9666177425F-R153-02","status":"NotRun"},{"requirement":"REQ-C177E5CEA9666177425F-R193-01","test":"TEST-C177E5CEA9666177425F-R193-01","status":"NotRun"},{"requirement":"REQ-C177E5CEA9666177425F-R196-01","test":"TEST-C177E5CEA9666177425F-R196-01","status":"NotRun"},{"requirement":"REQ-C177E5CEA9666177425F-R197-01","test":"TEST-C177E5CEA9666177425F-R197-01","status":"NotRun"},{"requirement":"REQ-C177E5CEA9666177425F-R234-01","test":"TEST-C177E5CEA9666177425F-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact hold-provider/copy proof and security-to-disposal ticket representation."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["SEC1-LOCAL-CUSTODY: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-security/src/retention.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/retention.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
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

## Restart-safe rewrap runs (R072)

A live work item omitted because its exact reference is no longer reachable in the live root is not proof it is unreferenced by old snapshots, archive custody, leases or holds. Evaluate independent full retirement closure before any key state or destruction transition; run completion is not authority.

## Attribute provenance and reclassification (R079)

Reclassification does not by itself shorten retention or release active holds. Before disposition independently recompute qualified current eligibility and exact active blockers.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CheckRetentionPermission(classified identity, effective scope, requested retention action, live legal/hold evidence) → scoped decision or unresolved.** Use security decision separately from governance disposal authorization. Authorized inspection of cutoff cannot authorize erase; when hold evidence is unavailable no erasure dispatch occurs, and release any lookup pins without changing retention.

## Paired interface R091 · K08

[Integration rule K08](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k08) · [Counterpart](../../../crates/samueldb-governance/src/retention.contract.md).

**K08 producer → Governance Retention (crates/samueldb-governance/src/retention.rs).** Emit ScopedRetentionIntent for specific copy/object identity and permitted action, not disposal authority. Current policy evidence may approve inspection only; an unresolved hold context yields no action intent. Drop policy snapshot on refusal.

## Implementation acceptance R096-OPS-22

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C22.** Actor can inspect cutoff evidence for object X but lacks erasure authority; inspect succeeds at permitted scope, dispose dispatch count zero. Independent approved erasure intent with unresolved hold inventory likewise cannot dispose. Dispose evidence access pins and distinguish inspection from actual erasure proof in both output statuses.

## End-to-end schedule R101-O06-1

[Implementation schedule O06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o06) · [Step 2](../../../crates/samueldb-governance/src/retention.contract.md#end-to-end-schedule-r101-o06-2) · [Step 3](../../../crates/samueldb-governance/src/lib.contract.md#end-to-end-schedule-r101-o06-3). Documentary acceptance only; not executed.

**O06 · Separate inspect from erase.** Grant authorized cutoff inspection for exact X but do not confer execution; distinct qualified erasure intent requires current policy and resolved hold evidence. An inspection result completely unchanged across a hold update cannot be used to dispatch disposal. Release lookups.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Retention permission sign-off.** Record independent hold state and live policy generation, and compare inspected cutoff versus actual provider disposal calls. Authorized inspection or erasure intent with unresolved hold policy must still cause zero disposal. Verify read resources released without changing pin/custody and do not treat data unavailability as destruction.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Establish current scoped retention-policy reason and known hold/authority context before supplying security intent to governance retention and owner disposal path. This is decision evidence, not physical erasure. Unknown hold, stale authorization or prohibited action blocks disposal; approved inspection and hidden logical history cannot prove bytes destroyed or release owner/pin accounting.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Valid scoped inspection or elapsed retention period leaves disposal unauthorized absent current action grant and known hold/reference evidence. Unknown holds or changed owner constraint block dispatch and retire assessment leases; no conclusion of physical removal. Retry at exact currently qualified governance and physical owner boundary, with separate disposal proof collection.

## Master clause reconciliation R119 M21-014

[Pinned master clause M21-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1094-L1094) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m21-014). Reviewed-partial; design only, runtime NotRun.

A privacy deletion decision must separately express current lookup restriction, retention/hold eligibility and proof of any physical removal. Immutable audit evidence retains governed scope and cannot be rewritten to pretend the event never existed. When lawful ownership evidence is incomplete, report unresolved retention without promising erasure or deriving approval from elapsed wall time.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Optional durable retention/erasure authorization is separate from volatile root cleanup or logical read expiry. Need actual copy/hold and disposition evidence from governance/storage owners per scoped action. Absent proof block disposal and completion claims; requalify independently on custody/history/policy changes, never infer destruction from unavailable reads or a qualifying cutoff.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Keep scope/permission evaluation wholly separate from governance hold/copy decisions and physical storage action. Security consumes owner-provided current hold/retention evidence without importing governance, backup or storage implementations. Missing unknown hold/proof blocks disposal authorization; no read lock, expiry or masking observation attests physical deletion.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**Retention permission worksheet.** Actor with cutoff inspection scope on X may see permitted policy facts without disposal grant. In separate authorized-erasure-intent fixture insert unresolved hold evidence; confirm independently the security decision never yields deletion dispatch or completed erasure. Retain allowed view, original object/copy class and actual provider call/accounting observations, closing all policy pins on both denial and success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/retention.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R126 | Review section |
| Observability | L59: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C177E5CEA9666177425F-813FFB0E44 | 12 | requirement_group |
| REQ-C177E5CEA9666177425F-6D2BA34116 | 17 | requirement_group |
| TEST-C177E5CEA9666177425F-A2E94225D0 | 22 | evidence_group |
| TEST-C177E5CEA9666177425F-275DA258E8 | 59 | evidence_group |
| TEST-C177E5CEA9666177425F-73436B18C9 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: **CheckRetentionPermission(classified identity, effective scope, requested retention action, live legal/hold evidence) → scoped decision or unresolved.** Use security decision separately from governance disposal authorization. Authorized inspection of cutoff cannot authorize erase; when hold evidence is unavailable no erasure dispatch occurs, and release any lookup pins without changing retention. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-C177E5CEA9666177425F-813FFB0E44, REQ-C177E5CEA9666177425F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: **Dependency/authority guard:** Keep scope/permission evaluation wholly separate from governance hold/copy decisions and physical storage action. Security consumes owner-provided current hold/retention evidence without importing governance, backup or storage implementations. Missing unknown hold/proof blocks disposal authorization; no read lock, expiry or masking observation attests physical deletion.; existing IDs TEST-C177E5CEA9666177425F-73436B18C9 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: **Failure decisions:** Valid scoped inspection or elapsed retention period leaves disposal unauthorized absent current action grant and known hold/reference evidence. Unknown holds or changed owner constraint block dispatch and retire assessment leases; no conclusion of physical removal. Retry at exact currently qualified governance and physical owner boundary, with separate disposal proof collection. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R135; L100: **Retention permission worksheet.** Actor with cutoff inspection scope on X may see permitted policy facts without disposal grant. In separate authorized-erasure-intent fixture insert unresolved hold evidence; confirm independently the security decision never yields deletion dispatch or completed erasure. Retain allowed view, original object/copy class and actual provider call/accounting observations, closing all policy pins on both denial and success.; existing IDs TEST-C177E5CEA9666177425F-73436B18C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C177E5CEA9666177425F-813FFB0E44, REQ-C177E5CEA9666177425F-6D2BA34116 and existing verification identifiers TEST-C177E5CEA9666177425F-73436B18C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CheckRetentionPermission consumes classified identity, requested action, current scope and hold evidence; yields security intent or unresolved.

Controlling and related design paths: [retention.contract.md](../../samueldb-governance/src/retention.contract.md) · [privacy.contract.md](privacy.contract.md) · [policy.contract.md](policy.contract.md).

### Normative behaviour and paired acceptance

**REQ-C177E5CEA9666177425F-R153-01.** Inspection rights MUST NOT authorize erase even when cutoff has passed.

**TEST-C177E5CEA9666177425F-R153-01 (NotRun; verifies REQ-C177E5CEA9666177425F-R153-01).** NotRun: Grant actor permission to inspect retention dates for record R; submit erase for expired R and assert no action intent.

**REQ-C177E5CEA9666177425F-R153-02.** Unknown hold context MUST block erasure intent rather than infer that no hold exists.

**TEST-C177E5CEA9666177425F-R153-02 (NotRun; verifies REQ-C177E5CEA9666177425F-R153-02).** NotRun: Provide otherwise authorized erase request with unavailable hold lookup; assert unresolved and no ticket to disposal owner.

### Applicability and remaining decisions

Security decides scoped action authorization only. Governance owns retention planning and storage owner physical destruction.

**Open before D4:** Live hold provider and synchronized scope qualification remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Authorize action only against current scoped holder and verified hold/copy eligibility evidence provided by Governance; distinguish inspect, intent and owner-confirmed physical disposition. Missing hold evidence is unresolved rather than absent; erasure action must not be fabricated from expired retention timestamp.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [retention.contract.md](../../samueldb-governance/src/retention.contract.md) · [key_registry.contract.md](key_registry.contract.md).

**REQ-C177E5CEA9666177425F-R193-01.** Erasure authorization and physical deletion receipt remain independent.

**TEST-C177E5CEA9666177425F-R193-01 (NotRun; verifies REQ-C177E5CEA9666177425F-R193-01).** Expired record has verified no hold but one unknown archive copy; no completion claim; inspection remains read-only and no key/copy retirement invoked without current eligibility and authority.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact hold-provider/copy proof and security-to-disposal ticket representation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own typed non-destructive inspection and disposal proposal scope. Inspect yields only permitted observed closure classification, not action. ProposeDispose checks exact current action grant, holds known false, complete dependency/pin closure and no live refs, returns immutable locator/version/generation-bound local candidate. Missing graph/hold ⇒ unresolved; positive hold/ref ⇒ blocked; no deletion/withdrawal or destruction.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_admin.contract.md](policy_admin.contract.md) · [policy_fence.contract.md](policy_fence.contract.md) · [privacy.contract.md](privacy.contract.md) · [share_grant.contract.md](share_grant.contract.md) · [audit.contract.md](audit.contract.md) · [lib.contract.md](lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md).

**REQ-C177E5CEA9666177425F-R196-01.** SEC1 retention MUST separate inspection from disposal proposal and preserve unknown hold or copy/pin evidence.

**TEST-C177E5CEA9666177425F-R196-01 (NotRun; verifies REQ-C177E5CEA9666177425F-R196-01).** SEC1-R: expired record inspected with active hold ⇒ Blocked metadata; authenticated disposal candidate with missing hold ⇒ Unresolved; exact independent action fact and complete zero deps/hold false ⇒ proposal only, no deletion.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/retention.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SEC1-LOCAL-CUSTODY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C177E5CEA9666177425F-R197-01.** Preserve exact approved role crates/samueldb-security/src/retention.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C177E5CEA9666177425F-R197-01 (NotRun; verifies REQ-C177E5CEA9666177425F-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/retention.contract.md membership and scope SEC1-LOCAL-CUSTODY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Distinct inspect and disposal observations

**REQ-C177E5CEA9666177425F-R234-01.** Require separately action-tagged exact current fact; Inspect cannot authorize disposal. Positive hold/reference/pin blocked, unknown or incomplete unresolved; known closure yields non-destructive observed classification or immutable exact-basis disposal proposal. No erase/destruction.

**TEST-C177E5CEA9666177425F-R234-01 (NotRun; verifies REQ-C177E5CEA9666177425F-R234-01).** Inspect known closure observation; reuse inspect authorization for dispose denied; missing hold unresolved, exact dispose candidate not deletion.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
