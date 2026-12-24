---
document_id: "SDB-DOC-39B08BF6022C899FB1AD"
title: "Rust contract: crates/samueldb-governance/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 251
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/lib.contract.md"
implementation_path: "crates/samueldb-governance/src/lib.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-39B08BF6022C899FB1AD-813FFB0E44","REQ-39B08BF6022C899FB1AD-6D2BA34116","REQ-39B08BF6022C899FB1AD-R153-01","REQ-39B08BF6022C899FB1AD-R153-02","REQ-39B08BF6022C899FB1AD-R193-01","REQ-39B08BF6022C899FB1AD-R195-01","REQ-39B08BF6022C899FB1AD-R196-01","REQ-39B08BF6022C899FB1AD-R196-02","REQ-39B08BF6022C899FB1AD-R196-03","REQ-39B08BF6022C899FB1AD-R234-01","REQ-39B08BF6022C899FB1AD-R251-01"]
test_ids: ["TEST-39B08BF6022C899FB1AD-A2E94225D0","TEST-39B08BF6022C899FB1AD-E3641F06A0","TEST-39B08BF6022C899FB1AD-83E15902D6","TEST-39B08BF6022C899FB1AD-R153-01","TEST-39B08BF6022C899FB1AD-R153-02","TEST-39B08BF6022C899FB1AD-R193-01","TEST-39B08BF6022C899FB1AD-R195-01","TEST-39B08BF6022C899FB1AD-R196-01","TEST-39B08BF6022C899FB1AD-R196-02","TEST-39B08BF6022C899FB1AD-R196-03","TEST-39B08BF6022C899FB1AD-R234-01","TEST-39B08BF6022C899FB1AD-R251-01"]
referenced_requirement_ids: ["F28","F51","F70","F71"]
prior_document_sha256: "f8b95ef8b90cc54bd4230a43ecae1286d3624ebe33a5dbcb1dcc8c9dc924f7c4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2ed8d3c7f263574a41e281545400b82b5f8e1746050da32be6e91c6ce42244fa"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-39B08BF6022C899FB1AD-813FFB0E44","REQ-39B08BF6022C899FB1AD-6D2BA34116"],"dependency":["TEST-39B08BF6022C899FB1AD-83E15902D6"],"verification":["TEST-39B08BF6022C899FB1AD-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-39B08BF6022C899FB1AD-R153-01","test":"TEST-39B08BF6022C899FB1AD-R153-01","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R153-02","test":"TEST-39B08BF6022C899FB1AD-R153-02","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R193-01","test":"TEST-39B08BF6022C899FB1AD-R193-01","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R195-01","test":"TEST-39B08BF6022C899FB1AD-R195-01","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R196-01","test":"TEST-39B08BF6022C899FB1AD-R196-01","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R196-02","test":"TEST-39B08BF6022C899FB1AD-R196-02","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R196-03","test":"TEST-39B08BF6022C899FB1AD-R196-03","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R234-01","test":"TEST-39B08BF6022C899FB1AD-R234-01","status":"NotRun"},{"requirement":"REQ-39B08BF6022C899FB1AD-R251-01","test":"TEST-39B08BF6022C899FB1AD-R251-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact public read view types and action-route authorization contract."}
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["GOV0-EVIDENCE: D4 scoped; runtime NotRun"]
r251_prior_document_sha256: "fc1d783cd71dae199cbac5bd0016bf772d7a54539bbc0e68bca7797e7e4a9c2e"
---

# Rust contract: crates/samueldb-governance/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/lib.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F28](../../../docs/implementation/features/F28.md), [F51](../../../docs/implementation/features/F51.md), [F70](../../../docs/implementation/features/F70.md), [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for governance; bind declared sibling modules (classification, evidence_scope, lineage, private_releases, provenance, quality, residency, retention), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Keep authorization to inspect evidence distinct from execute, restore and export permissions. A documentation type carrying a hold or deletion reference does not itself grant a governing mutation. Verify read-only discovery cannot delete, unhold or restore a resource via a generic helper.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**QueryGovernanceEvidence(requested fact type, scoped identity, authorized snapshot and projection) → inert governed fact or nondisclosing refusal.** Separate obtaining a snapshot from accessing any object facts. A placement evidence inspection never opens a destination or grants export; a caller lacking subject scope learns no object existence. Release evidence/snapshot leases even on formatting failure.

## Paired interface R093 · U07

[Integration rule U07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u07) · [Counterpart](../../../crates/samueldb-governance/src/evidence_scope.contract.md).

**U07 consumer ← Evidence Scope (crates/samueldb-governance/src/evidence_scope.rs).** Expose the authorized view as inert facts under the declared audience; no public constructor turns a text copy of the projection into placement, retention or budget authority. Wrong audience prevents even a listing side channel, and dispose borrowed evidence snapshot after collection or error.

## Implementation acceptance R097-OPS-14

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D14.** Authorized inspection can return a projected retention fact about exact artifact A. Passing that fact to disposal for A or B without separate current authority grants zero deletion dispatch; inspect and dispose remain distinct. Close view pin on sink error with no hidden record count.

## End-to-end schedule R101-O06-3

[Implementation schedule O06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o06) · [Step 1](../../../crates/samueldb-security/src/retention.contract.md#end-to-end-schedule-r101-o06-1) · [Step 2](../../../crates/samueldb-governance/src/retention.contract.md#end-to-end-schedule-r101-o06-2). Documentary acceptance only; not executed.

**O06 · Project verified completion.** Expose scoped disposal status only from current ticket and physical owner evidence. Closing last logical access on a still-pinned backup shows no physical deletion completion. Release evidence view after reporting; no inferred disposal from no-longer-visible data.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Disposal projection sign-off.** Observe logical retirement status and actual qualified physical owner inventory separately. If backup copy remains pinned, no public erasure-complete verdict even where original record is inaccessible. Allowed status omits unrelated object/hold details and no inspection route triggers disposal or unpinning.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Expose scoped Classification, RetentionRule, ResidencyRule, AuditAnchor and Hold evidence without constructing execution routes. Evaluate current security scope before transferring inspect results to callers; actual placement/disposal stays with relevant owner. Unverified source or scope suppresses disclosure and cannot become admission, physical destruction or release permission.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** A visible governance fact lacking current audience approval refuses projection and disposes its scoped view; no placement, release or disposal occurs. A projected logical retirement status cannot assert completed physical erasure where owner proof is absent. Obtain new authorized projection or exact owner resolution, not reconstructed authority from cached output.

## Master clause reconciliation R120 M21-013

[Pinned master clause M21-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1092-L1092) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m21-013). Reviewed-partial; design only, runtime NotRun.

Expose privacy erasure workflow status as distinct eligible, blocked/unresolved or owner-evidenced completed stages under the owning profile; display cannot make retention or custody decisions. Completion cannot be inferred from logical read suppression, disappearance of a listing, or expiration alone. Before making a qualified completion claim require the artifact owner to account for each mandated copy scope and disposition.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Governance placement, retention and release are optional authorities not enabled by first G1-V volatile lifecycle. Each needs independent owner evidence for effect plus exact scoped projection. Without qualification limit to inert inspection where allowed and never promise deletion/data movement; requalify by specific purpose and custody profile instead of aggregate governance status.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Expose governed classifications/retention/hold facts over core/types/security/error, no direct disposal, storage, cluster or backup implementation edge. A safe projected fact is not an active ticket. Missing owner proof for placement or removal leaves inspection-only/unsupported, not local mutation or asserted erasure.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Scoped governance facade worksheet.** Current read-only view may display approved legal-hold classification state for synthetic artifact A. Feed that projected view to attempted disposal or export request and confirm independent provider/effect counters remain zero absent fresh owner grant. Record evidence generation, authorized field set and revoked-view cleanup rather than equating report with permission.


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
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-39B08BF6022C899FB1AD-813FFB0E44 | 12 | requirement_group |
| REQ-39B08BF6022C899FB1AD-6D2BA34116 | 17 | requirement_group |
| TEST-39B08BF6022C899FB1AD-A2E94225D0 | 22 | evidence_group |
| TEST-39B08BF6022C899FB1AD-E3641F06A0 | 55 | evidence_group |
| TEST-39B08BF6022C899FB1AD-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **QueryGovernanceEvidence(requested fact type, scoped identity, authorized snapshot and projection) → inert governed fact or nondisclosing refusal.** Separate obtaining a snapshot from accessing any object facts. A placement evidence inspection never opens a destination or grants export; a caller lacking subject scope learns no object existence. Release evidence/snapshot leases even on formatting failure. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for governance; bind declared sibling modules (classification, evidence_scope, lineage, private_releases, provenance, quality, residency, retention), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-39B08BF6022C899FB1AD-813FFB0E44, REQ-39B08BF6022C899FB1AD-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: **Dependency/authority guard:** Expose governed classifications/retention/hold facts over core/types/security/error, no direct disposal, storage, cluster or backup implementation edge. A safe projected fact is not an active ticket. Missing owner proof for placement or removal leaves inspection-only/unsupported, not local mutation or asserted erasure.; existing IDs TEST-39B08BF6022C899FB1AD-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: **Failure decisions:** A visible governance fact lacking current audience approval refuses projection and disposes its scoped view; no placement, release or disposal occurs. A projected logical retirement status cannot assert completed physical erasure where owner proof is absent. Obtain new authorized projection or exact owner resolution, not reconstructed authority from cached output. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: **Scoped governance facade worksheet.** Current read-only view may display approved legal-hold classification state for synthetic artifact A. Feed that projected view to attempted disposal or export request and confirm independent provider/effect counters remain zero absent fresh owner grant. Record evidence generation, authorized field set and revoked-view cleanup rather than equating report with permission.; existing IDs TEST-39B08BF6022C899FB1AD-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-39B08BF6022C899FB1AD-813FFB0E44, REQ-39B08BF6022C899FB1AD-6D2BA34116 and existing verification identifiers TEST-39B08BF6022C899FB1AD-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

QueryGovernanceEvidence exposes authorized inert scoped facts; does not grant operational capability.

Controlling and related design paths: [evidence_scope.contract.md](evidence_scope.contract.md) · [residency.contract.md](residency.contract.md) · [classification.contract.md](classification.contract.md).

### Normative behaviour and paired acceptance

**REQ-39B08BF6022C899FB1AD-R153-01.** Façade MUST reject unscoped evidence lookup without disclosing object existence.

**TEST-39B08BF6022C899FB1AD-R153-01 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R153-01).** NotRun: Ask metadata for two objects, one absent and one existing in another tenant, using unauthorized subject; assert neither response reveals existence.

**REQ-39B08BF6022C899FB1AD-R153-02.** Placement evidence inspection MUST NOT create destination handles or export authority.

**TEST-39B08BF6022C899FB1AD-R153-02 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R153-02).** NotRun: Inspect qualified placement facts under read-only grant; assert no connection or staging opens and no export capability issued.

### Applicability and remaining decisions

Compile/export boundary excludes private provider state.

**Open before D4:** Actual façade and nondisclosing error path remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate governance lookup from action requests. An admitted evidence view may be projected through a scoped read façade, but does not create placement, erasure or release authority. Unknown/disallowed lookup receives a non-disclosing outcome consistent with owner projection.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [residency.contract.md](residency.contract.md).

**REQ-39B08BF6022C899FB1AD-R193-01.** Governance evidence handles are not mutation or placement tokens.

**TEST-39B08BF6022C899FB1AD-R193-01 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R193-01).** A user has an evidence view proving data eligible for region A; attempt to move data or erase via view without separate owner approval fails and acquires no destination writer.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact public read view types and action-route authorization contract..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### GOV0-EVIDENCE selected local contract

Own typed private EvidenceRequest union selecting exactly one of classification, evidence projection, lineage, provenance, quality, residency or retention reducers, explicit immutable input basis and work allowance. Validate basis through selected leaf, result tagged by same reducer, no inactive branches. Reject foreign basis/no budget without mutation; no public release, private statistical mechanisms, authorization or transaction API.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](classification.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [lineage.contract.md](lineage.contract.md) · [provenance.contract.md](provenance.contract.md) · [quality.contract.md](quality.contract.md) · [residency.contract.md](residency.contract.md) · [retention.contract.md](retention.contract.md).

**REQ-39B08BF6022C899FB1AD-R195-01.** Façade MUST return only selected local evidence category, without casting it into another owner action.

**TEST-39B08BF6022C899FB1AD-R195-01 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R195-01).** Successful residency CandidateEligible remains placement evidence only, no writer API; retention ObservedClosed has no erase method; selected quality violation yields Fail, no external collector or activation.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-governance/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): GOV0-EVIDENCE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-39B08BF6022C899FB1AD-R196-01.** Preserve exact approved role crates/samueldb-governance/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-39B08BF6022C899FB1AD-R196-01 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-governance/src/lib.contract.md membership and scope GOV0-EVIDENCE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

GOV1 private façade routes only exact release-intent/receipt reconciliation and reserve proposal under externally supplied current authority observations. This feature does not expose sanitized values, a budget ledger, privacy mechanism or active publication. Existing GOV0 and governance runtime remain independently selected.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [private_releases.contract.md](private_releases.contract.md) · [34-privacy-preserving-aggregates.md](../../../docs/implementation/34-privacy-preserving-aggregates.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md).

**REQ-39B08BF6022C899FB1AD-R196-02.** GOV1 root MUST keep receipt reference and reserve candidate separate from real budget authority or statistical release.

**TEST-39B08BF6022C899FB1AD-R196-02 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R196-02).** GOV1-LIB: positive historical opaque receipt ref is not actual sanitized output and cannot create another sample or budget charge; existing GOV0 graph unchanged.

**Design handoff disposition:** GOV1-RELEASE-RESOLVE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. gov0-evidence -> tests/integration/governance_authority.rs (relative ../../../tests/integration/governance_authority.rs).

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [governance_authority.contract.md](../../../tests/integration/governance_authority.contract.md).

**REQ-39B08BF6022C899FB1AD-R196-03.** crates/samueldb-governance/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-39B08BF6022C899FB1AD-R196-03 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R196-03).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/governance_authority.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — GOV0/GOV1 independently selected local façade

**REQ-39B08BF6022C899FB1AD-R234-01.** Default-off GOV0 exact eight roles, GOV1 exact two roles, separate sterile evidence and original release resolution; selected request dispatches one reducer and returns only corresponding local category. No policy, deletion, spend or actual release authority.

**TEST-39B08BF6022C899FB1AD-R234-01 (NotRun; verifies REQ-39B08BF6022C899FB1AD-R234-01).** Normal/test dep-info exact roles, one approved GOV0 private child, no dependencies, both selected tests and combined refusal.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.

### Rev251 — exact restore governance metadata review

**REQ-39B08BF6022C899FB1AD-R251-01.** Existing independent GOV0-EVIDENCE metadata owner exposes inert exact RestoreGovernanceScope: original operation/intent digest, source StoreID/root, optional destination store/proposed distinct root, full source-cut digest, current generation, retention and erasure fence roots, lineage, hold-coverage and route digests. Exact coordinate comparison cannot establish actual current independently rooted governance, physical disjointness, hold census, route attestation or publication. Mode meaning and security/provider rights remain distinct. Selected residency/retention leaf reviewers verify ordered route occurrence and required exact copy/hold metadata continuity; result CandidateEligible/CandidateContinuity still inert, no target staging/adoption/erase/source-pin release. No new edge or selected runtime, exact fixture-only metadata scope.

**TEST-39B08BF6022C899FB1AD-R251-01 (NotRun documentary obligation).** Exact route and source-pin/current-census/target-copy hold review controls, scope substitutions, missing/unknown/prohibited/blocked precedence, resource shortage and unchanged previous GOV0/GOV1 profile tests. No source or target authority.
