---
document_id: "SDB-DOC-5F01142BE13027A3A4EB"
title: "Rust contract: crates/samueldb-model/src/scientific/provenance.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/scientific/provenance.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/scientific/provenance.contract.md"
implementation_path: "crates/samueldb-model/src/scientific/provenance.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5F01142BE13027A3A4EB-9E73E878F3","REQ-5F01142BE13027A3A4EB-53D0C7ED15","REQ-5F01142BE13027A3A4EB-R153-01","REQ-5F01142BE13027A3A4EB-R153-02","REQ-5F01142BE13027A3A4EB-R193-01","REQ-5F01142BE13027A3A4EB-R196-01","REQ-5F01142BE13027A3A4EB-R197-01"]
test_ids: ["TEST-5F01142BE13027A3A4EB-2B1D6194EB","TEST-5F01142BE13027A3A4EB-8E3B0DDDFA","TEST-5F01142BE13027A3A4EB-BBE9BE9E04","TEST-5F01142BE13027A3A4EB-R153-01","TEST-5F01142BE13027A3A4EB-R153-02","TEST-5F01142BE13027A3A4EB-R193-01","TEST-5F01142BE13027A3A4EB-R196-01","TEST-5F01142BE13027A3A4EB-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "c6f69d562f7124a89fc4fe242a1d0378e316741a8ad5f24e0a3f80861d343e2d"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5d5353858e5244b34d8144508a41386b12e80e7137e42f5b2cfaac0ec82fa4a7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5F01142BE13027A3A4EB-9E73E878F3","REQ-5F01142BE13027A3A4EB-53D0C7ED15"],"dependency":["TEST-5F01142BE13027A3A4EB-BBE9BE9E04"],"verification":["TEST-5F01142BE13027A3A4EB-BBE9BE9E04"]}}
paired_requirement_tests: [{"requirement":"REQ-5F01142BE13027A3A4EB-R153-01","test":"TEST-5F01142BE13027A3A4EB-R153-01","status":"NotRun"},{"requirement":"REQ-5F01142BE13027A3A4EB-R153-02","test":"TEST-5F01142BE13027A3A4EB-R153-02","status":"NotRun"},{"requirement":"REQ-5F01142BE13027A3A4EB-R193-01","test":"TEST-5F01142BE13027A3A4EB-R193-01","status":"NotRun"},{"requirement":"REQ-5F01142BE13027A3A4EB-R196-01","test":"TEST-5F01142BE13027A3A4EB-R196-01","status":"NotRun"},{"requirement":"REQ-5F01142BE13027A3A4EB-R197-01","test":"TEST-5F01142BE13027A3A4EB-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Provenance source registry, owner receipt and disclosure policy"}
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
approved_design_scopes: ["MODEL-SCI1-observation-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/scientific/provenance.rs

**SDL-TENSOR1 seam:** The admitted tensor result carries authorized measurement and versioned axis context; exact scalar values alone do not prove complete scientific identity. [Qualification](../../../../docs/implementation/152-sdl-tensor1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/scientific/provenance.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized decision and source/reference evidence → scoped immutable metadata fact

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind tenant, epoch, purpose and receipt; publish through owning transaction and redact out-of-scope inputs

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Denied or UnavailableEvidence; never invent provenance

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Authorized receipt sees its origin only; wrong tenant cannot see digest or counts
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact affine uncertainty envelopes (R072)

Record immutable original observation revision, source/target descriptor proofs and exact normalized uncertainty variant in derivative provenance. Pin descriptor registry context; display symbol is not identity. Preserve source original uncertainty mode for audit without claiming a probability distribution.

## Redacted signed evidence without private linkage (R077)

When sharing a redacted observation evidence receipt, do not export supporting private content hash or stable equality token merely because the raw measurement is omitted. Use scoped projection signature and separately controlled resolver for private provenance, not an externally guessable digest.

## Scientific axis alignment and lineage (R078)

Bind source/target revisions, explicit permutation, transform version, immutable unit digests and coverage proof. Exact scoped retry resolves original derivative; conflicting intent refuses. Plain display labels are not provenance evidence.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-056](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-056), [M09-058](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-058), [M09-059](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-059), [M09-061](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-061).

Keep roles observation versus simulation, numerical context, source revisions and derivation profile in one hypothesis- or measurement-specific lineage record. Equal coefficients under different context do not erase provenance, and an observed field cannot be backfilled by a simulation result after observation coverage becomes unavailable. Opaque portability conveys no validation or computational authority.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M31-002](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-002), [M31-003](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-003), [M31-007](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-007), [M31-009](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-009), [M31-010](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-010).

Bind observation vs simulation role, source revision, format edition, scope and exact artifact/reference digests without upgrading uploader claims into verified execution. Fixture two equal waveform/histogram payloads from declared simulated and observed origins retain distinct lineage; authorized opaque export must preserve required role and scope or fail.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProjectScientificLineage takes requested typed or opaque transport level and exact scoped evidence roles; verify required provenance is representable before materializing output. Transform/export history may append but cannot rewrite original observed/simulated role. Fixture a signed simulated trace remains simulated after round-trip; recipient missing mandatory role or ordered-wire evidence cannot claim lossless typed import.

## Paired interface R091 · G07

[Integration rule G07](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g07) · [Counterpart](../../../../crates/samueldb-model/src/scientific/dataset.contract.md).

G07 ← crates/samueldb-model/src/scientific/dataset.contract.md. SealDatasetLineage(candidate,verifiedSources,role,exportIntent) checks all required model, digest, unit/calibration and role provenance under one scope, then builds immutable decision input or refuses. Fixture a simulated source cannot label exact payload observation, and dropping required provenance blocks typed lossless export even if received bytes remain preservable by a separately qualified opaque carrier.

## Implementation acceptance R095-MODEL-16

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

For a scoped dataset projection, choose same immutable content digest in one simulated and one observed origin under separate registered revisions. A qualified export retains each original role and source descriptor; if destination omits mandatory provenance role, refuse typed losslessness rather than merging facts. Retain only authorized export representation, with no simulation/provider call needed.

## End-to-end schedule R098-N07-1

[Implementation schedule N07](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n07) · [Step 2](../../../../crates/samueldb-model/src/scientific/dataset.contract.md#end-to-end-schedule-r098-n07-2) · [Step 3](../../../../crates/samueldb-model/src/interoperability.contract.md#end-to-end-schedule-r098-n07-3). Documentary acceptance only; not executed.

N07 role 1/3 · Freeze SCI-OBS1 observation key (D,S,epoch2,seq7), exact measured role, context m, calibration c1, value 7/4 m and interval [3/2,2] at admitted original time. Prepare immutable provenance evidence; same carrier value relabeled simulated or mismatching c2 cannot satisfy typed measured qualification.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N07 record qualified c1 calibration, observed role, source incarnation and originally selected clock/tick proof independently of encoded value bytes. Attempt replay of same exact magnitude as simulated origin or with c2: qualified original lineage remains unchanged and a typed measured export cannot promote the replacement. Matching payload digest without preserving required role/lineage or publishing an orphan provenance association blocks qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Accept qualified dataset/candidate identity plus immutable source role, context, calibration, payload/reference digest and retention evidence from the relevant owners; verify all mandatory references before exposing a typed provenance proposal or projection. Reencoding may preserve exact lineage but cannot invent source actor proof or relabel simulation. Missing required role/edition prevents typed lossless export, even if separately authorized opaque bytes can survive.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An authorized observed role with exact source/calibration proof is distinct from a simulated role with identical numeric content. Unknown required source, role or calibration prevents a qualified lineage/typed export; it never becomes observed proof by default. Discard staged claim but keep immutable prior history under policy; retry with independently verified scoped provenance or permitted opaque retention, not relabeling past data.

## Master clause reconciliation R119 M09-061

[Pinned master clause M09-061](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L440-L440) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-061). Reviewed-partial; design only, runtime NotRun.

Include source/lineage revision, admitted original and transformed role, calibration/unit context and scoped authorization in the provenance basis before returning typed dataset/export evidence. A content hash supports byte identity but cannot prove its actor, role or measurement context. Transform or re-export appends the explicit link; a receiver that preserves magnitudes while losing original source references cannot claim lossless typed provenance.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later SCI-OBS1 scoped semantic import/export: role, source/version/calibration and exact typed value lineage must all survive the admitted path. Missing measured/simulated role or required references blocks typed portability, even if separately permitted opaque bytes preserve integrity. Exit after proven lossless required provenance, exact datum and authorized terminal/cancel controls under [302 p095 scientific observations](../../../../docs/implementation/302-p095-scientific-observations.md); storage verification alone is insufficient.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use model's declared types/schema/catalog/core/error seams for typed context, scoped identity and lineage. Archive or codec verification is supplied as owner evidence through the caller, not achieved by a direct model→archive/encoding/provider edge. Preserve distinguished observed/simulated roles in logical proposal; unavailable required provenance blocks exact typed lossless claim while separately qualified opaque retention remains an independent policy choice.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-SCI-PROVENANCE: use equal typed observation magnitude 9/8 from registered measured source S and distinct simulated branch B. Independent provenance fixture records two roles/source versions despite payload equality; authorized export must preserve role and calibration, not infer observed status from digest. A receiver lacking mandatory source edition refuses typed lossless claim while any approved opaque route remains separately qualified; assert zero simulator/device calls.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-014 · ScientificProvenanceRecord](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-014)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L107: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L83: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L53: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L89: Failure decisions R116 | Review section |
| Serialization | L51: literal candidate | Review context |
| Compatibility | L101: Release qualification relevance R124 | Review section |
| Observability | L33: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5F01142BE13027A3A4EB-9E73E878F3 | 14 | requirement_group |
| REQ-5F01142BE13027A3A4EB-53D0C7ED15 | 19 | requirement_group |
| TEST-5F01142BE13027A3A4EB-2B1D6194EB | 24 | evidence_group |
| TEST-5F01142BE13027A3A4EB-8E3B0DDDFA | 77 | evidence_group |
| TEST-5F01142BE13027A3A4EB-BBE9BE9E04 | 113 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L54–59, Implementation handoff R086; L58: ProjectScientificLineage takes requested typed or opaque transport level and exact scoped evidence roles; verify required provenance is representable before materializing output. Transform/export history may append but cannot rewrite original observed/simulated role. Fixture a signed simulated trace remains simulated after round-trip; recipient missing mandatory role or ordered-wire evidence cannot claim lossless typed import. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Bind tenant, epoch, purpose and receipt; publish through owning transaction and redact out-of-scope inputs; existing IDs REQ-5F01142BE13027A3A4EB-9E73E878F3, REQ-5F01142BE13027A3A4EB-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L108–113, Dependency and authority boundary R126; L112: Use model's declared types/schema/catalog/core/error seams for typed context, scoped identity and lineage. Archive or codec verification is supplied as owner evidence through the caller, not achieved by a direct model→archive/encoding/provider edge. Preserve distinguished observed/simulated roles in logical proposal; unavailable required provenance blocks exact typed lossless claim while separately qualified opaque retention remains an independent policy choice.; existing IDs TEST-5F01142BE13027A3A4EB-BBE9BE9E04 | Review applicability and completeness |
| Failure/recovery | L90–95, Failure decisions R116; L94: An authorized observed role with exact source/calibration proof is distinct from a simulated role with identical numeric content. Unknown required source, role or calibration prevents a qualified lineage/typed export; it never becomes observed proof by default. Discard staged claim but keep immutable prior history under policy; retry with independently verified scoped provenance or permitted opaque retention, not relabeling past data. | Review applicability and completeness |
| Acceptance evidence | L114–119, Implementation evidence packet R132; L118: V132-SCI-PROVENANCE: use equal typed observation magnitude 9/8 from registered measured source S and distinct simulated branch B. Independent provenance fixture records two roles/source versions despite payload equality; authorized export must preserve role and calibration, not infer observed status from digest. A receiver lacking mandatory source edition refuses typed lossless claim while any approved opaque route remains separately qualified; assert zero simulator/device calls.; existing IDs TEST-5F01142BE13027A3A4EB-BBE9BE9E04 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5F01142BE13027A3A4EB-9E73E878F3, REQ-5F01142BE13027A3A4EB-53D0C7ED15 and existing verification identifiers TEST-5F01142BE13027A3A4EB-BBE9BE9E04 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped source lineage, role and owner receipt evidence → immutable provenance. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [152-sdl-tensor1-fixtures-and-paths.md](../../../../docs/implementation/152-sdl-tensor1-fixtures-and-paths.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [dataset.contract.md](dataset.contract.md).

### Normative behaviour and paired acceptance

**REQ-5F01142BE13027A3A4EB-R153-01.** MUST preserve measured/simulated role identity

**TEST-5F01142BE13027A3A4EB-R153-01 (NotRun; verifies REQ-5F01142BE13027A3A4EB-R153-01).** Two values 9 with calibration C, one simulated and one measured, remain distinct roles on export; role loss prevents typed portability. (NotRun).

**REQ-5F01142BE13027A3A4EB-R153-02.** MUST bind authorized scope and provenance references without leaking hidden source

**TEST-5F01142BE13027A3A4EB-R153-02 (NotRun; verifies REQ-5F01142BE13027A3A4EB-R153-02).** Export public derived record with restricted source reference; disallowed disclosure withheld or admitted redaction only; cannot claim complete typed lossless provenance. (NotRun).

### Applicability and remaining decisions

Later SCI-OBS1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped source lineage, role and owner receipt evidence under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Record exact source version, scope and authorized operation receipt as independent provenance fields; absence of source evidence is not a synthetic digest. Expose only permitted subset. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [152-sdl-tensor1-fixtures-and-paths.md](../../../../docs/implementation/152-sdl-tensor1-fixtures-and-paths.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-5F01142BE13027A3A4EB-R193-01.** Record exact source version, scope and authorized operation receipt as independent provenance fields; absence of source evidence is not a synthetic digest; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-5F01142BE13027A3A4EB-R193-01 (NotRun; verifies REQ-5F01142BE13027A3A4EB-R193-01).** Same source label and digest from another tenant cannot satisfy scoped provenance lookup or reveal its existence.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Provenance source registry, owner receipt and disclosure policy.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Validate explicitly supplied inert source ID/epoch, sequence, role and source artifact metadata association to exact candidate observation, preserve measured/simulated/derived distinct even if numeric bytes equal. No receipt or digest proof. Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [dataset.contract.md](dataset.contract.md) · [measurement.contract.md](measurement.contract.md) · [mod.contract.md](mod.contract.md) · [311-distributed-and-science-evidence-reconciliation.md](../../../../docs/implementation/311-distributed-and-science-evidence-reconciliation.md).

**REQ-5F01142BE13027A3A4EB-R196-01.** The scientific/provenance role MUST implement its exact positive fixture contract while excluding live authority.

**TEST-5F01142BE13027A3A4EB-R196-01 (NotRun; verifies REQ-5F01142BE13027A3A4EB-R196-01).** Equal measured/simulated 3/2 candidates keep separate roles; mismatched source identity/epoch refuses, digest alone authenticates neither. Actual verification NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/scientific/provenance.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-SCI1-observation-pure. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-5F01142BE13027A3A4EB-R197-01.** Preserve exact approved role crates/samueldb-model/src/scientific/provenance.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-5F01142BE13027A3A4EB-R197-01 (NotRun; verifies REQ-5F01142BE13027A3A4EB-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/scientific/provenance.contract.md membership and scope MODEL-SCI1-observation-pure with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Distinct measured/simulated/derived roles with exact supplied source identity/epoch, observation sequence, artifact metadata; opaque digest proves nothing.

**REQ-R236-SRC-SCIENTIFIC-PROVENANCE-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-SCIENTIFIC-PROVENANCE-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
