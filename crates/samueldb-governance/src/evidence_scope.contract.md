---
document_id: "SDB-DOC-3B3E8E2E542ABC36C22D"
title: "Rust contract: crates/samueldb-governance/src/evidence_scope.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/evidence_scope.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/evidence_scope.contract.md"
implementation_path: "crates/samueldb-governance/src/evidence_scope.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3B3E8E2E542ABC36C22D-813FFB0E44","REQ-3B3E8E2E542ABC36C22D-6D2BA34116","REQ-3B3E8E2E542ABC36C22D-R153-01","REQ-3B3E8E2E542ABC36C22D-R153-02","REQ-3B3E8E2E542ABC36C22D-R162-01","REQ-3B3E8E2E542ABC36C22D-R163-01","REQ-3B3E8E2E542ABC36C22D-R165-01","REQ-3B3E8E2E542ABC36C22D-R173-01","REQ-3B3E8E2E542ABC36C22D-R193-01","REQ-3B3E8E2E542ABC36C22D-R195-01","REQ-3B3E8E2E542ABC36C22D-R196-01","REQ-3B3E8E2E542ABC36C22D-R234-01"]
test_ids: ["TEST-3B3E8E2E542ABC36C22D-A2E94225D0","TEST-3B3E8E2E542ABC36C22D-A7E75369AE","TEST-3B3E8E2E542ABC36C22D-73CFC5ACB1","TEST-3B3E8E2E542ABC36C22D-R153-01","TEST-3B3E8E2E542ABC36C22D-R153-02","TEST-3B3E8E2E542ABC36C22D-R162-01","TEST-3B3E8E2E542ABC36C22D-R163-01","TEST-3B3E8E2E542ABC36C22D-R165-01","TEST-3B3E8E2E542ABC36C22D-R173-01","TEST-3B3E8E2E542ABC36C22D-R193-01","TEST-3B3E8E2E542ABC36C22D-R195-01","TEST-3B3E8E2E542ABC36C22D-R196-01","TEST-3B3E8E2E542ABC36C22D-R234-01"]
referenced_requirement_ids: ["F66","F70","P099"]
prior_document_sha256: "813ec8216e2d307ab41bdc8995ed7d7fc63a6b96bf68b85d32f7c71ea4183c9e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0c3283af1722946e3e41947da75d28e279633e87c889275aa714a863a5ea084b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3B3E8E2E542ABC36C22D-813FFB0E44","REQ-3B3E8E2E542ABC36C22D-6D2BA34116"],"dependency":["TEST-3B3E8E2E542ABC36C22D-73CFC5ACB1"],"verification":["TEST-3B3E8E2E542ABC36C22D-73CFC5ACB1"]}}
paired_requirement_tests: [{"requirement":"REQ-3B3E8E2E542ABC36C22D-R153-01","test":"TEST-3B3E8E2E542ABC36C22D-R153-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R153-02","test":"TEST-3B3E8E2E542ABC36C22D-R153-02","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R162-01","test":"TEST-3B3E8E2E542ABC36C22D-R162-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R163-01","test":"TEST-3B3E8E2E542ABC36C22D-R163-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R165-01","test":"TEST-3B3E8E2E542ABC36C22D-R165-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R173-01","test":"TEST-3B3E8E2E542ABC36C22D-R173-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R193-01","test":"TEST-3B3E8E2E542ABC36C22D-R193-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R195-01","test":"TEST-3B3E8E2E542ABC36C22D-R195-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R196-01","test":"TEST-3B3E8E2E542ABC36C22D-R196-01","status":"NotRun"},{"requirement":"REQ-3B3E8E2E542ABC36C22D-R234-01","test":"TEST-3B3E8E2E542ABC36C22D-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact evidence-scope view type and publication fence/allowed metadata schema."}
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["GOV0-EVIDENCE: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-governance/src/evidence_scope.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/evidence_scope.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F66](../../../docs/implementation/features/F66.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource and governed epoch → decision/scope/exposure or transformation

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Derived export custody and destination proof (R078)

Require distinct current evidence for payload, manifest, scratch and relevant intermediaries. If any required class is unqualified, report partial qualification privately but never ready or a public manifest. No placement claim from a payload-only receipt.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-009), [M06-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-013), [M20-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m20-002), [M21-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m21-001), [M56-019](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-019), [M57-027](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-027).

Bind source classification, history cut, active policy and output scope into separate evidence applicable at publication. Verify access to a metadata carrier does not expose hidden derived values or substitute for approval to export. Query results, audit evidence and governing administrative receipts each have independent release checks.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AdmitEvidenceProjection(evidence class/version, intended audience, presentation purpose, live scope) → bounded projection ticket or refusal.** Require authority over both evidence itself and identifiers it would expose. A permitted public projection does not validate access to private resolver coordinates; trying to include an unapproved correlation key refuses before serialization.

## Paired interface R090 · D09

[Integration rule D09](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d09) · [Counterpart](../../../crates/samueldb-security/src/masking.contract.md).

**D09 consumer ← Security Masking (crates/samueldb-security/src/masking.rs).** Recheck audience, purpose and evidence class independently of in-session masking. Allowed masked read does not necessarily approve a stored/public evidence export; if audience mismatches, release private projection and publish neither record nor field-count hint.

## Paired interface R093 · U07

[Integration rule U07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u07) · [Counterpart](../../../crates/samueldb-governance/src/lib.contract.md).

**U07 producer → Governance Library (crates/samueldb-governance/src/lib.rs).** Produce bounded authorized evidence view tied to exact class, audience, purpose and current policy. Inclusion of a private resolver ID in an otherwise safe fact invalidates that projection before serialization. Release private reference handles, not raw hidden context.

## Implementation acceptance R095-OPS-15

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B15.** Evidence contains two audience-approved fields and one resolver identifier governed privately. Public projection emits exactly the approved fields; adding the private identifier as required makes that projection refuse rather than hash or truncate it. Drop internal references after projection and do not infer broader inspection privileges from output.

## End-to-end schedule R099-O03-3

[Implementation schedule O03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o03) · [Step 1](../../../crates/samueldb-governance/src/provenance.contract.md#end-to-end-schedule-r099-o03-1) · [Step 2](../../../crates/samueldb-governance/src/lineage.contract.md#end-to-end-schedule-r099-o03-2). Documentary acceptance only; not executed.

**O03 · Publish permitted facts.** Match requested audience, purpose and live scope to the traversal projection; issue one governed view only for approved fields. Evidence that is complete privately may not expose a private resolver key when public fields are requested; remove/refuse before emission according to profile and release held projection refs.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Audience projection sign-off.** Capture exact audience/purpose bound by current authorization and independently inspect public bytes/field set. A private resolver key added to a proposed view cannot emerge directly, as hash, or as hidden-count metadata when not sanctioned. Scope denial leaves zero data-bearing output and releases private projected buffers.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Accept scoped owner facts and current security authority for exact audience/purpose before generating bounded projection. Evidence capture and public resolver access stay distinct; disclosure goes only to admitted caller after current check. Missing authorization, provenance or audience binding causes omission/refusal according to profile, without substituting a hash, count or field leak.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Wrong audience or private resolver field in requiring public projection yields suppression/refusal before serialization; free candidate evidence refs. Governing approval withdrawn after preparing a private view prevents new bytes without asserting retraction of earlier confirmed delivery. Fresh projection requires independent present scope and correct facts, not retry of obsolete queued bytes.

## Master clause reconciliation R119 M21-012

[Pinned master clause M21-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1091-L1091) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m21-012). Reviewed-partial; design only, runtime NotRun.

Compliance reports must scope evidence by tenant, cutoff, event class and intended audience before counting or exporting. Distinguish observed proof from policy claims and explicitly record missing evidence without exposing prohibited existence/count details. A visible summary cannot stand in for a full conforming record, or authorize unapproved inspection of the underlying facts.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Privacy-safe G1-V qualification evidence does not qualify external compliance/audit reporting. Require real audience/purpose and approved projection proof, including hidden count/identifier controls at publication. Without current scope withhold evidence or export refusal; requalify projections separately when intended audience, sink or disclosure dimensions change.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Use security authorization plus typed core owner evidence within allowed governance edges; do not import observability/transaction/backup implementation to reconstruct hidden event or source traces. Return governed inert projection only. Absent audience/current scope, suppress/refuse without counts/correlation leak and leave underlying owner decisions unchanged.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Audience evidence worksheet.** Owner supplies scoped fact with one public field and one private lookup coordinate; use purpose-specific approved projection on positive case. Try alternate audience sharing same displayed role and mark private field required; actual projection yields allowed omission/refusal and no leakage. Independently capture output byte/count behavior plus closure of held fact references.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-019

**Gov numeric evidence.**

- **Input and exact expected result:** Authorized evidence may preserve qualified exact Rational (1,3) or explicit Decimal scale only when current audience and carrier support it. The independent expected public result in an omitted-value scope contains neither exact number nor anonymized fake zero; omission and null differ.
- **Scope, failure and reviewer evidence:** Unsupported exact carrier or expired evidence grant refuses or omits only as declared, never quietly coerce to host float/zero. Capture allowed field-set equality and private staging disposal alongside exact typed public result where allowed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Rust contract: crates/samueldb-governance/src/evidence_scope.rs | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L41: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R125 | Review section |
| Observability | L1: Rust contract: crates/samueldb-governance/src/evidence_scope.rs | Review section |
| Testing | L1: Rust contract: crates/samueldb-governance/src/evidence_scope.rs | Review section |
| Acceptance criteria | L1: Rust contract: crates/samueldb-governance/src/evidence_scope.rs | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3B3E8E2E542ABC36C22D-813FFB0E44 | 12 | requirement_group |
| REQ-3B3E8E2E542ABC36C22D-6D2BA34116 | 17 | requirement_group |
| TEST-3B3E8E2E542ABC36C22D-A2E94225D0 | 22 | evidence_group |
| TEST-3B3E8E2E542ABC36C22D-A7E75369AE | 67 | evidence_group |
| TEST-3B3E8E2E542ABC36C22D-73CFC5ACB1 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: **AdmitEvidenceProjection(evidence class/version, intended audience, presentation purpose, live scope) → bounded projection ticket or refusal.** Require authority over both evidence itself and identifiers it would expose. A permitted public projection does not validate access to private resolver coordinates; trying to include an unapproved correlation key refuses before serialization. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-3B3E8E2E542ABC36C22D-813FFB0E44, REQ-3B3E8E2E542ABC36C22D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R129; L102: **Dependency/authority guard:** Use security authorization plus typed core owner evidence within allowed governance edges; do not import observability/transaction/backup implementation to reconstruct hidden event or source traces. Return governed inert projection only. Absent audience/current scope, suppress/refuse without counts/correlation leak and leave underlying owner decisions unchanged.; existing IDs TEST-3B3E8E2E542ABC36C22D-73CFC5ACB1 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: **Failure decisions:** Wrong audience or private resolver field in requiring public projection yields suppression/refusal before serialization; free candidate evidence refs. Governing approval withdrawn after preparing a private view prevents new bytes without asserting retraction of earlier confirmed delivery. Fresh projection requires independent present scope and correct facts, not retry of obsolete queued bytes. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R133; L108: **Audience evidence worksheet.** Owner supplies scoped fact with one public field and one private lookup coordinate; use purpose-specific approved projection on positive case. Try alternate audience sharing same displayed role and mark private field required; actual projection yields allowed omission/refusal and no leakage. Independently capture output byte/count behavior plus closure of held fact references.; existing IDs TEST-3B3E8E2E542ABC36C22D-73CFC5ACB1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3B3E8E2E542ABC36C22D-813FFB0E44, REQ-3B3E8E2E542ABC36C22D-6D2BA34116 and existing verification identifiers TEST-3B3E8E2E542ABC36C22D-73CFC5ACB1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

AdmitEvidenceProjection consumes evidence class/version, audience, purpose and live authority scope; yields bounded projection ticket or refusal.

Controlling and related design paths: [lib.contract.md](lib.contract.md) · [masking.contract.md](../../samueldb-security/src/masking.contract.md).

### Normative behaviour and paired acceptance

**REQ-3B3E8E2E542ABC36C22D-R153-01.** Approval for evidence payload MUST NOT implicitly approve private resolver identifiers.

**TEST-3B3E8E2E542ABC36C22D-R153-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R153-01).** NotRun: Attempt publishing an approved aggregate status with private correlation key to public audience; assert refusal before serialization.

**REQ-3B3E8E2E542ABC36C22D-R153-02.** A projection MUST bind exact audience and purpose, not inherit access from a masked in-session view.

**TEST-3B3E8E2E542ABC36C22D-R153-02 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R153-02).** NotRun: Take a permitted masked private view then submit same bytes as public stored export; assert separate audience refusal with no durable output.

### Applicability and remaining decisions

Projection is constrained evidence, never authority over source mutation or raw identifier exposure.

**Open before D4:** Exact audience representation and projection schema remain incomplete.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Evidence scope MUST apply current authorization at output publication and may surface only data at or before the selected target; privately verified later entries are never disclosed. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-3B3E8E2E542ABC36C22D-R162-01.** Evidence scope MUST apply current authorization at output publication and may surface only data at or before the selected target; privately verified later entries are never disclosed.

**TEST-3B3E8E2E542ABC36C22D-R162-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R162-01).** At AllocationThrough reserve 02, fully verify later scope containing reserve 03. Revoke authorization before publish; no view or later reservation existence is returned.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected-candidate defensive authority boundary only. Preserve each existing profile. No new policy grammar, cryptographic mechanism, dependency edge, data effect or release authority.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-3B3E8E2E542ABC36C22D-R163-01.** MUST preserve separate evidence for authentic protected data at exact cut, current custody capability, current publication grant, and durable terminal root outcome. No valid item can fill another evidence slot, and qualified historical evidence never claims current writable readiness.

**TEST-3B3E8E2E542ABC36C22D-R163-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R163-01).** NotRun: Give a known historical cut with matching coverage and live lease but no current publication grant. Inventory may classify private evidence as historically verified, but no public restored view or readiness claim is produced.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Evidence scoping MUST authorize reportable metadata as well as rows and suppress evidence past the exact verified historical cut even after full private verification. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md) · [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md).

**REQ-3B3E8E2E542ABC36C22D-R165-01.** Evidence scoping MUST authorize reportable metadata as well as rows and suppress evidence past the exact verified historical cut even after full private verification.

**TEST-3B3E8E2E542ABC36C22D-R165-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R165-01).** Historical view validates later reserve privately; export includes a later allocation count in metadata. Refuse export or omit the disallowed metadata, never confirm the later reservation to the viewer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [provenance.contract.md](provenance.contract.md).

**REQ-3B3E8E2E542ABC36C22D-R173-01.** MUST authorize AP1 structural report metadata independently of facts that the archive self-declares. Do not disclose private names, omitted objects, counts or history to callers lacking scope; no content, trust or current lineage is inferred from structural closure.

**TEST-3B3E8E2E542ABC36C22D-R173-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R173-01).** NotRun: A tenant-scoped reviewer inspects a closed package with a claimed foreign object in a manifest. Report only permitted local inspection status without foreign ObjectID, count, receipt or freshness claim.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Represent a report scope as authorized audience, selected cut, source identity and permitted observation dimensions; independently project each report field before size/accounting and publication. Private structural observations beyond the cut remain private and cannot reveal omitted identifiers or missing-count metadata.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [provenance.contract.md](provenance.contract.md) · [privacy.contract.md](../../samueldb-security/src/privacy.contract.md).

**REQ-3B3E8E2E542ABC36C22D-R193-01.** Evidence completeness within one scope cannot authorize reporting outside its cut or audience.

**TEST-3B3E8E2E542ABC36C22D-R193-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R193-01).** Inspect full private archive containing later record R; authorized report through earlier cut omits R, its count/name and apparent absence; compare report with fixture containing no later record.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact evidence-scope view type and publication fence/allowed metadata schema..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### GOV0-EVIDENCE selected local contract

Own basis matching and authorized synthetic projection mask over four fixed booleans (classification knowledge, provenance verification, quality observation, route completeness). Both source membership and observation kind must be explicitly selected; unselected facts yield None, selected unknown remains Some(Unknown). Exact cut check required before projection, no later identifiers or counts, no dynamic output. This fixture policy is no release authorization.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](classification.contract.md) · [lineage.contract.md](lineage.contract.md) · [provenance.contract.md](provenance.contract.md) · [quality.contract.md](quality.contract.md) · [residency.contract.md](residency.contract.md) · [retention.contract.md](retention.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-3B3E8E2E542ABC36C22D-R195-01.** Projection MUST distinguish withheld from selected unknown and refuse changed basis.

**TEST-3B3E8E2E542ABC36C22D-R195-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R195-01).** Mask selects classification and quality only; lineage/provenance/route facts None; quality selected Unknown ⇒ Some(Unknown), not false. Change cut ⇒ BasisMismatch, no output.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-governance/src/evidence_scope.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): GOV0-EVIDENCE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3B3E8E2E542ABC36C22D-R196-01.** Preserve exact approved role crates/samueldb-governance/src/evidence_scope.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3B3E8E2E542ABC36C22D-R196-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-governance/src/evidence_scope.contract.md membership and scope GOV0-EVIDENCE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Fixed exact synthetic projection

**REQ-3B3E8E2E542ABC36C22D-R234-01.** Precharge and compare basis for all four observed slots; require both explicit source membership and selected observation; unselected None differs from selected Some(Unknown). No raw counts, release or participant information.

**TEST-3B3E8E2E542ABC36C22D-R234-01 (NotRun; verifies REQ-3B3E8E2E542ABC36C22D-R234-01).** Select classification and quality, preserve selected unknown and omit unselected categories; mismatched basis refuses.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
