---
document_id: "SDB-DOC-BF1B4AE721AA7B359656"
title: "Rust contract: crates/samueldb-governance/src/classification.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-governance/src/classification.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/classification.contract.md"
implementation_path: "crates/samueldb-governance/src/classification.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BF1B4AE721AA7B359656-9E73E878F3","REQ-BF1B4AE721AA7B359656-53D0C7ED15","REQ-BF1B4AE721AA7B359656-R153-01","REQ-BF1B4AE721AA7B359656-R153-02"]
test_ids: ["TEST-BF1B4AE721AA7B359656-2B1D6194EB","TEST-BF1B4AE721AA7B359656-82B97136A0","TEST-BF1B4AE721AA7B359656-D4C24235AF","TEST-BF1B4AE721AA7B359656-R153-01","TEST-BF1B4AE721AA7B359656-R153-02"]
referenced_requirement_ids: ["F28","F51","F70","F71","P043","P099"]
prior_document_sha256: "29178fced41acabaf546501ee9c8cf78432968a3f153064991c882ae17485ea5"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "950be4c320c2ad1332c24dd0f840b8aa0cd5b29d6ccc5c9645160ba3b07e7066"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-BF1B4AE721AA7B359656-9E73E878F3","REQ-BF1B4AE721AA7B359656-53D0C7ED15"],"dependency":["TEST-BF1B4AE721AA7B359656-D4C24235AF"],"verification":["TEST-BF1B4AE721AA7B359656-D4C24235AF"]}}
paired_requirement_tests: [{"requirement":"REQ-BF1B4AE721AA7B359656-R153-01","test":"TEST-BF1B4AE721AA7B359656-R153-01","status":"NotRun"},{"requirement":"REQ-BF1B4AE721AA7B359656-R153-02","test":"TEST-BF1B4AE721AA7B359656-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-governance/src/classification.rs

**Revision 045 P043:** [Candidate refinement](../../../docs/implementation/281-p043-dynamic-data-classification.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/classification.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F28](../../../docs/implementation/features/F28.md), [F51](../../../docs/implementation/features/F51.md), [F70](../../../docs/implementation/features/F70.md), [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed object/field IDs, tag registry, inherited policy and classifier evidence → versioned effective classification with uncertainty

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply most restrictive qualified obligations for overlapping labels and carry source/version/projection provenance; no inferred permission or automatic declassification from missing evidence.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ClassificationConflict; UnknownRequiredTag; DeclassificationNotAuthorized.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Restricted source projected into untyped export retains required obligations; reviewer approval alone does not silently erase original lineage.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived export custody and destination proof (R078)

A derivative inherits applicable source restrictions unless separately authorized scoped declassification commits. OCR subset, redacted appearance or aggregate does not independently grant reduced custody class or broaden geographic placement.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M20-020](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-020).

Classifications bind stable subject lineage, edition and evidence rather than labels alone. Derived objects carry the governing classification until the qualified review authorizes a different result. Test delayed derivative publication after reclassification and require a current release decision without implying source bytes were rewritten.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ClassifyScopedObject(object and field identity, pinned taxonomy, approved classifier evidence) → scoped effective facts or unresolved.** Verify evidence provenance and inherited inputs before synthesizing the declared classification; hold the taxonomy lease through comparison. Equal display tags from different taxonomy versions cannot extend authorization. Unknown required inheritance prevents emitting the permissive label and frees private factors.

## Paired interface R091 · K05

[Integration rule K05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k05) · [Counterpart](../../../crates/samueldb-security/src/classification.contract.md).

**K05 producer → Security Classification (crates/samueldb-security/src/classification.rs).** Provide EffectiveTagEvidence tied to immutable object, taxonomy and proven inheritance. Incomplete tag ancestry remains unresolved without a default permissive tag; release held taxonomy lease on refusal.

## Implementation acceptance R096-OPS-12

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C12.** Two objects share apparent label code but have different taxonomy versions and inherited-rule evidence. Complete matching classification produces effective label with provenance; missing required parent evidence or mismatched taxonomy returns unresolved, not least restrictive tag. Release taxonomy pins and expose no effective data scope from unresolved evidence.

## End-to-end schedule R100-O06-1

[Implementation schedule O06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o06) · [Step 2](../../../crates/samueldb-security/src/classification.contract.md#end-to-end-schedule-r100-o06-2) · [Step 3](../../../crates/samueldb-security/src/masking.contract.md#end-to-end-schedule-r100-o06-3). Documentary acceptance only; not executed.

**O06 · Establish current tag.** Exact governed object and valid same-taxonomy inherited evidence produce a bound effective classification. Missing parent evidence returns unresolved, never least restrictive label. End classification query releases taxonomy pin.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Taxonomy sign-off.** Compare effective tag proof, verified ancestor evidence and exact object generation against an independently assembled allowed test taxonomy. Replace required inherited fact with unknown or another taxonomy revision; no low-classification default or publication authority. Confirm unresolved state at governed decision and no retained taxonomy lease after refusal.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Resolve exact object/field and governed taxonomy revision, then verify required inherited/actor scope evidence before deriving Classification. Give versioned effective evidence to security/disclosure consumers, not a direct read or export grant. Missing required fact remains unresolved; never default to a less restrictive class or disclose hidden classification context.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unknown required inherited restriction or mismatched taxonomy produces unresolved classification, not a permissive tag; dispose partial fact/registry refs and no disclosure proof. If valid classification became stale after staging, reclassify under exact current generation and current scope before release. Same label text does not carry old permission forward.

## Master clause reconciliation R117 M21-005

[Pinned master clause M21-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1084-L1084) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m21-005). Reviewed-partial; design only, runtime NotRun.

Resolve multiple applicable classification inputs using the precedence and combination of one pinned taxonomy, retaining which source revisions were admitted. Two taxonomies sharing a label name cannot be joined by display sorting or assumed numeric rank. If a required cross-taxonomy mapping is unqualified, return unresolved and preserve any previously governed record without exposing a less restrictive projection.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Qualified classification for governed disclosures is optional beyond local first G1-V policy scope. Require exact versioned source taxonomy and inherited evidence before advertising oracle-backed classification. Unknown predecessor or reclassified scope means unresolved and blocks protected release; requalify each taxonomy or approved mapping rather than assume lower category defaults.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Governance may compose types, core, security and error evidence to compute effective class; it cannot import catalog/storage internals to inspect unapproved payload or change write rules. Missing required taxonomy or ancestor evidence stays unresolved and no new disclosure/placement context is issued; classification result remains distinct from policy authority.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Taxonomy worksheet.** Build fixture with mandatory inherited label and scoped child label under one admitted taxonomy; independent expected effective handling must retain inherited restriction. Replace inherited evidence with unknown or different taxonomy version, while display name stays equal; no permissive tag/disclosure. Retain current object and evidence generations plus scope-safe decision and taxonomy lease retirement.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-015 · GovernedClassificationFact](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-015)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | L107: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BF1B4AE721AA7B359656-9E73E878F3 | 14 | requirement_group |
| REQ-BF1B4AE721AA7B359656-53D0C7ED15 | 19 | requirement_group |
| TEST-BF1B4AE721AA7B359656-2B1D6194EB | 24 | evidence_group |
| TEST-BF1B4AE721AA7B359656-82B97136A0 | 63 | evidence_group |
| TEST-BF1B4AE721AA7B359656-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R088; L44: **ClassifyScopedObject(object and field identity, pinned taxonomy, approved classifier evidence) → scoped effective facts or unresolved.** Verify evidence provenance and inherited inputs before synthesizing the declared classification; hold the taxonomy lease through comparison. Equal display tags from different taxonomy versions cannot extend authorization. Unknown required inheritance prevents emitting the permissive label and frees private factors. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Apply most restrictive qualified obligations for overlapping labels and carry source/version/projection provenance; no inferred permission or automatic declassification from missing evidence.; existing IDs REQ-BF1B4AE721AA7B359656-9E73E878F3, REQ-BF1B4AE721AA7B359656-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R128; L98: **Dependency guard:** Governance may compose types, core, security and error evidence to compute effective class; it cannot import catalog/storage internals to inspect unapproved payload or change write rules. Missing required taxonomy or ancestor evidence stays unresolved and no new disclosure/placement context is issued; classification result remains distinct from policy authority.; existing IDs TEST-BF1B4AE721AA7B359656-D4C24235AF | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: **Failure decisions:** Unknown required inherited restriction or mismatched taxonomy produces unresolved classification, not a permissive tag; dispose partial fact/registry refs and no disclosure proof. If valid classification became stale after staging, reclassify under exact current generation and current scope before release. Same label text does not carry old permission forward. | Review applicability and completeness |
| Acceptance evidence | L100–105, Implementation evidence packet R133; L104: **Taxonomy worksheet.** Build fixture with mandatory inherited label and scoped child label under one admitted taxonomy; independent expected effective handling must retain inherited restriction. Replace inherited evidence with unknown or different taxonomy version, while display name stays equal; no permissive tag/disclosure. Retain current object and evidence generations plus scope-safe decision and taxonomy lease retirement.; existing IDs TEST-BF1B4AE721AA7B359656-D4C24235AF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BF1B4AE721AA7B359656-9E73E878F3, REQ-BF1B4AE721AA7B359656-53D0C7ED15 and existing verification identifiers TEST-BF1B4AE721AA7B359656-D4C24235AF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ClassifyScopedObject uses immutable object/field identity, pinned taxonomy and approved evidence to produce effective tags or unresolved.

Controlling and related design paths: [classification.contract.md](../../samueldb-security/src/classification.contract.md) · [lineage.contract.md](lineage.contract.md).

### Normative behaviour and paired acceptance

**REQ-BF1B4AE721AA7B359656-R153-01.** Effective classification MUST retain restrictive inherited obligations when a projection omits identifying fields.

**TEST-BF1B4AE721AA7B359656-R153-01 (NotRun; verifies REQ-BF1B4AE721AA7B359656-R153-01).** NotRun: Project a restricted parent object into untyped child export; assert inherited restrictions remain and no permissive tag generated.

**REQ-BF1B4AE721AA7B359656-R153-02.** Identical display labels MUST NOT substitute for current taxonomy identity and validated inheritance.

**TEST-BF1B4AE721AA7B359656-R153-02 (NotRun; verifies REQ-BF1B4AE721AA7B359656-R153-02).** NotRun: Supply tag named Internal from older taxonomy while current facts reference different taxonomy generation; assert unresolved until revalidated.

### Applicability and remaining decisions

Governance provides classification evidence; security decides disclosure.

**Open before D4:** Taxonomy and declassification authority remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
