---
document_id: "SDB-DOC-D8B57C6CE9CE98505BD8"
title: "Rust contract: crates/samueldb-model/src/scientific/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/scientific/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/scientific/mod.contract.md"
implementation_path: "crates/samueldb-model/src/scientific/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D8B57C6CE9CE98505BD8-813FFB0E44","REQ-D8B57C6CE9CE98505BD8-6D2BA34116","REQ-D8B57C6CE9CE98505BD8-R153-01","REQ-D8B57C6CE9CE98505BD8-R153-02","REQ-D8B57C6CE9CE98505BD8-R193-01","REQ-D8B57C6CE9CE98505BD8-R196-01","REQ-D8B57C6CE9CE98505BD8-R197-01"]
test_ids: ["TEST-D8B57C6CE9CE98505BD8-A2E94225D0","TEST-D8B57C6CE9CE98505BD8-55116AEEF9","TEST-D8B57C6CE9CE98505BD8-83E15902D6","TEST-D8B57C6CE9CE98505BD8-R153-01","TEST-D8B57C6CE9CE98505BD8-R153-02","TEST-D8B57C6CE9CE98505BD8-R193-01","TEST-D8B57C6CE9CE98505BD8-R196-01","TEST-D8B57C6CE9CE98505BD8-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "8a6d4cb4f86af1473addcccf59d75e3c40a1454708ea2fc719633c6f57f0ae94"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bb11f2ae3bd110a8066532dde987739c35b008deb33d8fbf144f6e01fda90969"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D8B57C6CE9CE98505BD8-813FFB0E44","REQ-D8B57C6CE9CE98505BD8-6D2BA34116"],"dependency":["TEST-D8B57C6CE9CE98505BD8-83E15902D6"],"verification":["TEST-D8B57C6CE9CE98505BD8-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-D8B57C6CE9CE98505BD8-R153-01","test":"TEST-D8B57C6CE9CE98505BD8-R153-01","status":"NotRun"},{"requirement":"REQ-D8B57C6CE9CE98505BD8-R153-02","test":"TEST-D8B57C6CE9CE98505BD8-R153-02","status":"NotRun"},{"requirement":"REQ-D8B57C6CE9CE98505BD8-R193-01","test":"TEST-D8B57C6CE9CE98505BD8-R193-01","status":"NotRun"},{"requirement":"REQ-D8B57C6CE9CE98505BD8-R196-01","test":"TEST-D8B57C6CE9CE98505BD8-R196-01","status":"NotRun"},{"requirement":"REQ-D8B57C6CE9CE98505BD8-R197-01","test":"TEST-D8B57C6CE9CE98505BD8-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Scientific selected module graph and public type exposure"}
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
approved_design_scopes: ["MODEL-SCI1-observation-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/scientific/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/scientific/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (dataset, measurement, provenance), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific axis alignment and lineage (R078)

Separate inert coordinate descriptors, raw values and qualified alignment. Without an admitted evaluator allow only independently authorized opaque storage/transport, not claims of conversion, alignment or calibration.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenScientificCarrier takes approved descriptor edition, scoped input intent and requested inspect/typed-read/opaque-carry mode. Select the qualified validator and provenance checks before exposing bounded data; no scientific provider or simulator executes merely by inspection or import. Fixture unsupported gate metadata can be retained only under explicitly qualified opaque carriage, and a later typed query refuses if validated wire ordering evidence is unavailable.

## Paired interface R093 · N04

[Integration rule N04](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n04) · [Counterpart](../../../../crates/samueldb-model/src/scientific/dataset.contract.md).

N04 ← crates/samueldb-model/src/scientific/dataset.contract.md. SelectScientificView takes scoped dataset proof and requested admitted inspect/read/export class. Check provenance and completeness for the requested class before choosing a qualified reader; opaque carry remains inert and cannot escalate. Fixture identical simulation bytes can be inspected as declared simulation, never shown as verified measurements by reusing the dataset digest.

## Implementation acceptance R097-MODEL-12

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified SCI-OBS1 scoped export, a registered measured length 9/8 with closed uncertainty [1,5/4] retains exact magnitude and measurement role through admitted typed reader. A recipient supporting only opaque bytes may forward only under explicit qualified carrier and cannot claim calibrated typed result; mandatory lost unit metadata refuses. Instrument zero simulator/device calls and one authorized frozen output only.

## End-to-end schedule R101-N07-3

[Implementation schedule N07](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n07) · [Step 1](../../../../crates/samueldb-model/src/event/mod.contract.md#end-to-end-schedule-r101-n07-1) · [Step 2](../../../../crates/samueldb-model/src/domain_event.contract.md#end-to-end-schedule-r101-n07-2). Documentary acceptance only; not executed.

N07 role 3/3 · Under separately qualified scientific typed export, accept scoped projection derived from E only if role, calibration/lineage and exact value 5/4 remain representable; a consumer demanding measured-only data cannot admit it as observed. Interrupt at export admission to withhold complete owned export and leave event/derived history unchanged.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N07 compare observed exact 5/4 with independent expected simulated role and source event lineage in qualified scientific typed export. A measured-only demand must refuse even if destination can represent the value, and interrupt at export admission leaves zero released output and no device/provider activity. Preserved bytes without calibrated role/lineage cannot certify semantic portability.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Open inert scientific inspection, typed operation or approved opaque-carriage role only after scoped descriptor/representation and exact required provenance are independently qualified. Bind the operation before routing to dataset/measurement/provenance; caller owns authoritative publication or export. Absent mandatory codec/role proof blocks typed use; no simulation, quantum/HDL execution or accelerator starts from descriptive data or façade import.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Qualified typed scientific query/export requires declared semantic role and lineage; an approved opaque carrier preserves permitted bytes without scientific validation or execution. Unsupported interpretation or incompatible receiver scope refuses typed admission and releases any private export. Retry via explicitly authorized opaque route or qualified typed evidence, not a simulator call, provenance erasure or declaring raw digest an experiment proof.

## Master clause reconciliation R118 M31-015

[Pinned master clause M31-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1295-L1295) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m31-015). Reviewed-partial; design only, runtime NotRun.

A qualified scientific record may preserve the experiment's typed result/context and exact inert evidence without owning the experiment's execution engine. Treat source execution provenance as a declared separately evidenced role: an admitted circuit histogram or waveform may be queried as data but cannot schedule device/HDL runtime or synthesize a verified execution claim from its digest. Missing receiver metadata prevents typed losslessness, not authority to run missing semantics.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later registered scientific typed/opaque operation routes (e.g. SCI-OBS1), not core computation authority: dataset role, context and required provenance must survive before exact typed adoption/export. Missing qualification blocks semantic read or engine use; opaque carriage only where separately allowed. Exit after scoped type/role-preserving fixtures and inert provider/no-device control under [302 p095 scientific observations](../../../../docs/implementation/302-p095-scientific-observations.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

The scientific façade builds admitted logical dataset/measurement/provenance routes over declared types/schema/catalog/core/error edges, with carrier and actual runtime qualification received from owner. No model→encoding/archive/external simulator dependency and no authority from compiler presence. Missing mandatory role, context or required receiver proof stops typed output; independently allowed opacity never calls hardware/workload.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-INERT-CARRIER: admitted SCI-OBS1 exporter carries exact value 11/8, specific unit/calibration and measured role as typed evidence. Receiver without required role mapping fails typed claim while separately eligible opaque carriage preserves original bytes and context; independent expected projector/provider execution count zero. Keep scope/format/version evidence and no implicit simulator or device use.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-EXT-014 · FiniteDiscreteProbabilityDistribution](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-014)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D8B57C6CE9CE98505BD8-813FFB0E44 | 12 | requirement_group |
| REQ-D8B57C6CE9CE98505BD8-6D2BA34116 | 17 | requirement_group |
| TEST-D8B57C6CE9CE98505BD8-A2E94225D0 | 22 | evidence_group |
| TEST-D8B57C6CE9CE98505BD8-55116AEEF9 | 55 | evidence_group |
| TEST-D8B57C6CE9CE98505BD8-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: OpenScientificCarrier takes approved descriptor edition, scoped input intent and requested inspect/typed-read/opaque-carry mode. Select the qualified validator and provenance checks before exposing bounded data; no scientific provider or simulator executes merely by inspection or import. Fixture unsupported gate metadata can be retained only under explicitly qualified opaque carriage, and a later typed query refuses if validated wire ordering evidence is unavailable. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (dataset, measurement, provenance), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-D8B57C6CE9CE98505BD8-813FFB0E44, REQ-D8B57C6CE9CE98505BD8-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: The scientific façade builds admitted logical dataset/measurement/provenance routes over declared types/schema/catalog/core/error edges, with carrier and actual runtime qualification received from owner. No model→encoding/archive/external simulator dependency and no authority from compiler presence. Missing mandatory role, context or required receiver proof stops typed output; independently allowed opacity never calls hardware/workload.; existing IDs TEST-D8B57C6CE9CE98505BD8-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Qualified typed scientific query/export requires declared semantic role and lineage; an approved opaque carrier preserves permitted bytes without scientific validation or execution. Unsupported interpretation or incompatible receiver scope refuses typed admission and releases any private export. Retry via explicitly authorized opaque route or qualified typed evidence, not a simulator call, provenance erasure or declaring raw digest an experiment proof. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R134; L96: V134-INERT-CARRIER: admitted SCI-OBS1 exporter carries exact value 11/8, specific unit/calibration and measured role as typed evidence. Receiver without required role mapping fails typed claim while separately eligible opaque carriage preserves original bytes and context; independent expected projector/provider execution count zero. Keep scope/format/version evidence and no implicit simulator or device use.; existing IDs TEST-D8B57C6CE9CE98505BD8-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D8B57C6CE9CE98505BD8-813FFB0E44, REQ-D8B57C6CE9CE98505BD8-6D2BA34116 and existing verification identifiers TEST-D8B57C6CE9CE98505BD8-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed scientific facade with separate semantic and opaque routes. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [dataset.contract.md](dataset.contract.md) · [mod.contract.md](../event/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-D8B57C6CE9CE98505BD8-R153-01.** MUST gate typed adoption on all required provenance

**TEST-D8B57C6CE9CE98505BD8-R153-01 (NotRun; verifies REQ-D8B57C6CE9CE98505BD8-R153-01).** SCI dataset with valid bytes but absent unit reference refuses typed route; opaque route only if separately authorized. (NotRun).

**REQ-D8B57C6CE9CE98505BD8-R153-02.** MUST not activate computation or numerical providers through import

**TEST-D8B57C6CE9CE98505BD8-R153-02 (NotRun; verifies REQ-D8B57C6CE9CE98505BD8-R153-02).** Build scientific facade with dataset transfer but no simulation qualification; simulation request rejects without compute call. (NotRun).

### Applicability and remaining decisions

Later registered scientific profiles. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed scientific facade with separate semantic and opaque routes under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep dataset construction, measurement semantics and provenance roles separate, with no automatic ingestion or model fitting on import. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-D8B57C6CE9CE98505BD8-R193-01.** Keep dataset construction, measurement semantics and provenance roles separate, with no automatic ingestion or model fitting on import; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-D8B57C6CE9CE98505BD8-R193-01 (NotRun; verifies REQ-D8B57C6CE9CE98505BD8-R193-01).** Synthetic fixture metadata import cannot start external dataset loading or change measurement units.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Scientific selected module graph and public type exposure.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Expose this positive inert observation/measurement/provenance candidate validator only; no generator, transformation engine, scientific import publication or lab provider. Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [dataset.contract.md](dataset.contract.md) · [measurement.contract.md](measurement.contract.md) · [provenance.contract.md](provenance.contract.md) · [311-distributed-and-science-evidence-reconciliation.md](../../../../docs/implementation/311-distributed-and-science-evidence-reconciliation.md).

**REQ-D8B57C6CE9CE98505BD8-R196-01.** The scientific/mod role MUST implement its exact positive fixture contract while excluding live authority.

**TEST-D8B57C6CE9CE98505BD8-R196-01 (NotRun; verifies REQ-D8B57C6CE9CE98505BD8-R196-01).** Select exact synthetic observation helper for 3/2 m and retrieve two supplied members; transform unit or publish dataset remains unqualified, no real data read. Actual verification NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/scientific/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-SCI1-observation-pure. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D8B57C6CE9CE98505BD8-R197-01.** Preserve exact approved role crates/samueldb-model/src/scientific/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D8B57C6CE9CE98505BD8-R197-01 (NotRun; verifies REQ-D8B57C6CE9CE98505BD8-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/scientific/mod.contract.md membership and scope MODEL-SCI1-observation-pure with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Expose inert complete scientific dataset, Rational measurement and provenance fixture only.

**REQ-R236-SRC-SCIENTIFIC-MOD-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-SCIENTIFIC-MOD-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
