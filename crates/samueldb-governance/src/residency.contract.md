---
document_id: "SDB-DOC-BF3CB663003D45562DA3"
title: "Rust contract: crates/samueldb-governance/src/residency.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 251
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/residency.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/residency.contract.md"
implementation_path: "crates/samueldb-governance/src/residency.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BF3CB663003D45562DA3-9E73E878F3","REQ-BF3CB663003D45562DA3-53D0C7ED15","REQ-BF3CB663003D45562DA3-R153-01","REQ-BF3CB663003D45562DA3-R153-02","REQ-BF3CB663003D45562DA3-R165-01","REQ-BF3CB663003D45562DA3-R193-01","REQ-BF3CB663003D45562DA3-R195-01","REQ-BF3CB663003D45562DA3-R196-01","REQ-BF3CB663003D45562DA3-R234-01","REQ-BF3CB663003D45562DA3-R251-01"]
test_ids: ["TEST-BF3CB663003D45562DA3-2B1D6194EB","TEST-BF3CB663003D45562DA3-722E1AEF94","TEST-BF3CB663003D45562DA3-E40261D091","TEST-BF3CB663003D45562DA3-R153-01","TEST-BF3CB663003D45562DA3-R153-02","TEST-BF3CB663003D45562DA3-R165-01","TEST-BF3CB663003D45562DA3-R193-01","TEST-BF3CB663003D45562DA3-R195-01","TEST-BF3CB663003D45562DA3-R196-01","TEST-BF3CB663003D45562DA3-R234-01","TEST-BF3CB663003D45562DA3-R251-01"]
referenced_requirement_ids: ["F28","F51","F70","F71","P029"]
prior_document_sha256: "30dd2ec617bad1af5f76c96a5941f208a4c3db635d9db88fb1e4f608a2ccb54c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "96565dd895ea4d81205bf8cdb515eb09c05aa1f937167114e548df37b1205632"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-BF3CB663003D45562DA3-9E73E878F3","REQ-BF3CB663003D45562DA3-53D0C7ED15"],"dependency":["TEST-BF3CB663003D45562DA3-E40261D091"],"verification":["TEST-BF3CB663003D45562DA3-E40261D091"]}}
paired_requirement_tests: [{"requirement":"REQ-BF3CB663003D45562DA3-R153-01","test":"TEST-BF3CB663003D45562DA3-R153-01","status":"NotRun"},{"requirement":"REQ-BF3CB663003D45562DA3-R153-02","test":"TEST-BF3CB663003D45562DA3-R153-02","status":"NotRun"},{"requirement":"REQ-BF3CB663003D45562DA3-R165-01","test":"TEST-BF3CB663003D45562DA3-R165-01","status":"NotRun"},{"requirement":"REQ-BF3CB663003D45562DA3-R193-01","test":"TEST-BF3CB663003D45562DA3-R193-01","status":"NotRun"},{"requirement":"REQ-BF3CB663003D45562DA3-R195-01","test":"TEST-BF3CB663003D45562DA3-R195-01","status":"NotRun"},{"requirement":"REQ-BF3CB663003D45562DA3-R196-01","test":"TEST-BF3CB663003D45562DA3-R196-01","status":"NotRun"},{"requirement":"REQ-BF3CB663003D45562DA3-R234-01","test":"TEST-BF3CB663003D45562DA3-R234-01","status":"NotRun"},{"requirement":"REQ-BF3CB663003D45562DA3-R251-01","test":"TEST-BF3CB663003D45562DA3-R251-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact residency policy/route attestation and host custody representation."}
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["GOV0-EVIDENCE: D4 scoped; runtime NotRun"]
r251_prior_document_sha256: "d7474de2499e2637bed87086409fc615da178894985ce8b8f1098742cbd19892"
---

# Rust contract: crates/samueldb-governance/src/residency.rs

**Revision 045 P029:** [Candidate refinement](../../../docs/implementation/276-p029-geo-placement-enforcement.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/residency.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F28](../../../docs/implementation/features/F28.md), [F51](../../../docs/implementation/features/F51.md), [F70](../../../docs/implementation/features/F70.md), [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested storage/replica/spill/archive destination, policy epoch and qualified route evidence → allowed placement scope or denial

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check all copies and fallbacks before transfer, including transient spills/staging; keep logical attempt redacted, revalidate target at cutover and never use unverified unknown region.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PlacementDenied; EvidenceUnavailable; StalePolicy.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject a staging directory in forbidden region even when final object destination is approved; no observable copy occurs.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived export custody and destination proof (R078)

Approve physical byte locations and unwrap/key-processing locations independently, including scratch and persistent relays. Allowed destination disk with prohibited remote unwrap is not a compliant path. Refuse prior to transfer when required own-scope placement is missing.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CheckPlacement(copy class, exact destination chain, key-processing route evidence, current policy) → private placement allowance or refusal.** Check staging, relay and final physical locations independently before opening destination handles. Moving a cut to an allowed disk through a prohibited relay refuses even if the final bytes would be identical. Missing route attestation never defaults to local.

## Paired interface R092 · U07

[Integration rule U07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u07) · [Counterpart](../../../crates/samueldb-client/src/foreign_source.contract.md).

**U07 producer → Client Foreign Source (crates/samueldb-client/src/foreign_source.rs).** Supply RouteScopeEvidence for qualified source/recipient chain, allowed scratch/relay locations and current policy epoch. A final destination allowed while one intermediate relay is forbidden gets no evidence. Release policy lookup pins before returning refusal and make no connection request.

## Implementation acceptance R095-OPS-17

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B17.** Qualified fixture has source S, staging P and destination D all independently admitted, including key-processing location when required. Move P to forbidden region while D remains allowed: provider logs its predispatch refusal and exactly zero transfer or staging writes. Release route evidence without choosing an unreviewed relay.

## End-to-end schedule R098-O08-1

[Implementation schedule O08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o08) · [Step 2](../../../crates/samueldb-client/src/foreign_source.contract.md#end-to-end-schedule-r098-o08-2) · [Step 3](../../../crates/samueldb-cli/src/commands/query.contract.md#end-to-end-schedule-r098-o08-3). Documentary acceptance only; not executed.

**O08 · Approve route.** Supply route evidence for exact source, bounded staging, authorized processing location and destination in independent profile. Source and final destination alone are insufficient; move staging to prohibited location and refuse before any transfer reservation.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Route sign-off.** Bind realized custody through source, staging, relay and required key-processing locations, independently observing actual transfer/provider calls. Denied intermediate staging despite approved final destination yields zero copy and no unwrap/work permit. A first/final endpoint listing alone cannot establish route compliance; preserve only authorized custody evidence.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Resolve named ResidencyRule against exact class/copy identity and independently qualified source, staging, transport/destination and unwrap custody as applicable. Produce a scoped placement decision for the requesting owner before it opens any route handles; no provider activation by policy reading alone. Missing route evidence blocks transfer rather than silently relocating or skipping scratch custody constraints.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Staging/relay/custody route unknown or denied before transfer causes zero staged/final copy writes, with temporary planning refs retired. If policy changes while private staging already exists, halt new publication and dispose or retain staged bytes only under approved owner policy. Retry requires fresh exact route and custody approval, not bypass via allowed final destination.

## Master clause reconciliation R117 M21-009

[Pinned master clause M21-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1088-L1088) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m21-009). Reviewed-partial; design only, runtime NotRun.

A residency proof shall cover each qualified placement transition including optional spill, archive and custody-processing hops. Cache proof only for exact path class, scope and governing epoch: adding a relay invalidates old proof even if final location is unchanged. Failed pre-read route admission creates no staged copy; failed post-stage recheck retains/disposes it only through current owning authority.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Distributed placement, staged exports and key-processing residency are optional beyond local G1-V. Qualify route custody for every actual hop with denied scratch/relay control before enabling transfer. Missing evidence keeps that workflow unavailable and no plaintext or route fallback. Requalify independently when source, processing region, custody or destination shifts.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Governance reasons over types, security and core-supplied route/custody evidence within existing edges. Do not add direct platform, storage or cluster implementation dependency to enumerate hidden locations or perform transfer. Missing qualified staging/relay/final proof blocks placement intent; governance projection is not a live storage grant.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Route qualification worksheet.** Fixture source, staging, transform/key-processing and destination are each named in approved route manifest. Match independent provider-call trace to expected qualified route; swap just intermediate staging/unwrap location to denied zone in control. Assert zero off-policy staging/work/output, no final-destination bypass. Retain only authorized route classes, generation and cleanup counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L55: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BF3CB663003D45562DA3-9E73E878F3 | 14 | requirement_group |
| REQ-BF3CB663003D45562DA3-53D0C7ED15 | 19 | requirement_group |
| TEST-BF3CB663003D45562DA3-2B1D6194EB | 24 | evidence_group |
| TEST-BF3CB663003D45562DA3-722E1AEF94 | 57 | evidence_group |
| TEST-BF3CB663003D45562DA3-E40261D091 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R086; L38: **CheckPlacement(copy class, exact destination chain, key-processing route evidence, current policy) → private placement allowance or refusal.** Check staging, relay and final physical locations independently before opening destination handles. Moving a cut to an allowed disk through a prohibited relay refuses even if the final bytes would be identical. Missing route attestation never defaults to local. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Check all copies and fallbacks before transfer, including transient spills/staging; keep logical attempt redacted, revalidate target at cutover and never use unverified unknown region.; existing IDs REQ-BF3CB663003D45562DA3-9E73E878F3, REQ-BF3CB663003D45562DA3-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R127; L92: **Dependency/authority guard:** Governance reasons over types, security and core-supplied route/custody evidence within existing edges. Do not add direct platform, storage or cluster implementation dependency to enumerate hidden locations or perform transfer. Missing qualified staging/relay/final proof blocks placement intent; governance projection is not a live storage grant.; existing IDs TEST-BF3CB663003D45562DA3-E40261D091 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R114; L74: **Failure decisions:** Staging/relay/custody route unknown or denied before transfer causes zero staged/final copy writes, with temporary planning refs retired. If policy changes while private staging already exists, halt new publication and dispose or retain staged bytes only under approved owner policy. Retry requires fresh exact route and custody approval, not bypass via allowed final destination. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R133; L98: **Route qualification worksheet.** Fixture source, staging, transform/key-processing and destination are each named in approved route manifest. Match independent provider-call trace to expected qualified route; swap just intermediate staging/unwrap location to denied zone in control. Assert zero off-policy staging/work/output, no final-destination bypass. Retain only authorized route classes, generation and cleanup counters.; existing IDs TEST-BF3CB663003D45562DA3-E40261D091 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BF3CB663003D45562DA3-9E73E878F3, REQ-BF3CB663003D45562DA3-53D0C7ED15 and existing verification identifiers TEST-BF3CB663003D45562DA3-E40261D091 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CheckPlacement consumes exact destination chain, copy class, key route and current placement policy; outputs bounded placement allowance or refusal.

Controlling and related design paths: [foreign_source.contract.md](../../samueldb-client/src/foreign_source.contract.md) · [classification.contract.md](classification.contract.md).

### Normative behaviour and paired acceptance

**REQ-BF3CB663003D45562DA3-R153-01.** Placement MUST validate every staging and relay location independently of final destination.

**TEST-BF3CB663003D45562DA3-R153-01 (NotRun; verifies REQ-BF3CB663003D45562DA3-R153-01).** NotRun: Permit destination region Z but forbid transit relay region Y; assert refusal before opening transfer connection.

**REQ-BF3CB663003D45562DA3-R153-02.** Missing key-processing route attestation MUST remain unresolved rather than being treated as local.

**TEST-BF3CB663003D45562DA3-R153-02 (NotRun; verifies REQ-BF3CB663003D45562DA3-R153-02).** NotRun: Provide approved scratch and target locations without evidence where keys are processed; assert no allowance and no destination handle.

### Applicability and remaining decisions

Governance supplies scope evidence only; storage/transport execute placement through qualified owners.

**Open before D4:** Current residency authority and infrastructure evidence remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Residency admission MUST bind private staging as well as final release destination to the approved policy scope; a compliant output region does not authorize staging in another region. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md) · [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md).

**REQ-BF3CB663003D45562DA3-R165-01.** Residency admission MUST bind private staging as well as final release destination to the approved policy scope; a compliant output region does not authorize staging in another region.

**TEST-BF3CB663003D45562DA3-R165-01 (NotRun; verifies REQ-BF3CB663003D45562DA3-R165-01).** Destination claims approved zone A but a scratch staging offer is in zone B with no approval. Refuse before writing any staging bytes.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Admit placement only from fresh authorized route evidence covering source, intermediate custody, destination and applicable classification. An unresolved intermediate route cannot be assumed to remain local merely because eventual destination is approved; inspection provides no route authorization.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [classification.contract.md](classification.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-BF3CB663003D45562DA3-R193-01.** Every relevant custody hop must satisfy the selected policy independently.

**TEST-BF3CB663003D45562DA3-R193-01 (NotRun; verifies REQ-BF3CB663003D45562DA3-R193-01).** Approved A→A destination but actual temporary staging path attestation absent; refuse placement/release, retain original custody, no fallback route selected.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact residency policy/route attestation and host custody representation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### GOV0-EVIDENCE selected local contract

Own private route reducer over explicit requested route hops and required classification/policy basis evidence. Each hop has Basis and Eligibility Eligible|Prohibited|Unknown. Precheck exact basis for all hops; any Prohibited ⇒ Prohibited; otherwise incomplete inventory, empty route or Unknown ⇒ Unresolved; else CandidateEligible. No network, key transfer, region identifiers or placement authority.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](classification.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [lineage.contract.md](lineage.contract.md) · [provenance.contract.md](provenance.contract.md) · [quality.contract.md](quality.contract.md) · [retention.contract.md](retention.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-BF3CB663003D45562DA3-R195-01.** A favorable destination MUST not compensate for unqualified intermediate hops.

**TEST-BF3CB663003D45562DA3-R195-01 (NotRun; verifies REQ-BF3CB663003D45562DA3-R195-01).** Route [Eligible,Unknown,Eligible] ⇒ Unresolved; [Eligible,Prohibited,Unknown] ⇒ Prohibited; complete [Eligible,Eligible] ⇒ CandidateEligible only, not destination admission.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-governance/src/residency.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): GOV0-EVIDENCE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BF3CB663003D45562DA3-R196-01.** Preserve exact approved role crates/samueldb-governance/src/residency.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BF3CB663003D45562DA3-R196-01 (NotRun; verifies REQ-BF3CB663003D45562DA3-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-governance/src/residency.contract.md membership and scope GOV0-EVIDENCE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Complete route eligibility candidate

**REQ-BF3CB663003D45562DA3-R234-01.** Precharge every hop, match all bases before returning; any Prohibited dominates unresolved, otherwise incomplete/empty/Unknown unresolved. CandidateEligible only full exact eligible route.

**TEST-BF3CB663003D45562DA3-R234-01 (NotRun; verifies REQ-BF3CB663003D45562DA3-R234-01).** Prohibited with wrong later basis refuses, positive route not placement authority.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.

### Rev251 — exact ordered restore route metadata inventory

**REQ-BF3CB663003D45562DA3-R251-01.** Before any future stage/adoption, separately reviewed route owner supplies expected complete ordered occurrence identities (including scratch/relay/custody hops). In selected GOV0 metadata review bind each observed HopEligibility to exact original operation/intent/source-cut/destination/current governance/fence/route coordinates and exact occurrence/order. Reject unknown/duplicate/zero, foreign scope, extra or substituted hop identity; missing observations remain unresolved, known Prohibited dominates unknown/incomplete, empty route not eligible. Precharge complete expected/observed extents and checked duplicate comparisons; no mutation on shortage. Equal final region or copied route digest cannot establish actual complete route/physical attestation, current policy or placement authority; CandidateEligible is inert metadata, no network/staging/adoption/disclosure.

**TEST-BF3CB663003D45562DA3-R251-01 (NotRun documentary obligation).** Exact three ordered occurrences candidate only, missing/unknown/prohibited precedence, reordered/duplicate/foreign generation and equal source/destination coordinate rejection, one-unit work shortage atomic refusal, no actual route or target effects.
