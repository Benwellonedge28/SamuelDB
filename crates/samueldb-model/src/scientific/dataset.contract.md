---
document_id: "SDB-DOC-3D6CDE3AAB20AB68C980"
title: "Rust contract: crates/samueldb-model/src/scientific/dataset.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/scientific/dataset.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/scientific/dataset.contract.md"
implementation_path: "crates/samueldb-model/src/scientific/dataset.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3D6CDE3AAB20AB68C980-9E73E878F3","REQ-3D6CDE3AAB20AB68C980-53D0C7ED15","REQ-3D6CDE3AAB20AB68C980-R153-01","REQ-3D6CDE3AAB20AB68C980-R153-02","REQ-3D6CDE3AAB20AB68C980-R193-01","REQ-3D6CDE3AAB20AB68C980-R196-01","REQ-3D6CDE3AAB20AB68C980-R196-02","REQ-3D6CDE3AAB20AB68C980-R197-01"]
test_ids: ["TEST-3D6CDE3AAB20AB68C980-2B1D6194EB","TEST-3D6CDE3AAB20AB68C980-DC9504B2F7","TEST-3D6CDE3AAB20AB68C980-A6A0BF138A","TEST-3D6CDE3AAB20AB68C980-R153-01","TEST-3D6CDE3AAB20AB68C980-R153-02","TEST-3D6CDE3AAB20AB68C980-R193-01","TEST-3D6CDE3AAB20AB68C980-R196-01","TEST-3D6CDE3AAB20AB68C980-R196-02","TEST-3D6CDE3AAB20AB68C980-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P095","P099"]
prior_document_sha256: "589378899af8c09100854ca66b88b9d915c312b85680e0a48f7bf1c0efdbf313"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cccef922aae2b0f28c22b3c6aeee1a9830107c0f9e767999f921bc7ff8b8ebe8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3D6CDE3AAB20AB68C980-9E73E878F3","REQ-3D6CDE3AAB20AB68C980-53D0C7ED15"],"dependency":["TEST-3D6CDE3AAB20AB68C980-A6A0BF138A"],"verification":["TEST-3D6CDE3AAB20AB68C980-A6A0BF138A"]}}
paired_requirement_tests: [{"requirement":"REQ-3D6CDE3AAB20AB68C980-R153-01","test":"TEST-3D6CDE3AAB20AB68C980-R153-01","status":"NotRun"},{"requirement":"REQ-3D6CDE3AAB20AB68C980-R153-02","test":"TEST-3D6CDE3AAB20AB68C980-R153-02","status":"NotRun"},{"requirement":"REQ-3D6CDE3AAB20AB68C980-R193-01","test":"TEST-3D6CDE3AAB20AB68C980-R193-01","status":"NotRun"},{"requirement":"REQ-3D6CDE3AAB20AB68C980-R196-01","test":"TEST-3D6CDE3AAB20AB68C980-R196-01","status":"NotRun"},{"requirement":"REQ-3D6CDE3AAB20AB68C980-R196-02","test":"TEST-3D6CDE3AAB20AB68C980-R196-02","status":"NotRun"},{"requirement":"REQ-3D6CDE3AAB20AB68C980-R197-01","test":"TEST-3D6CDE3AAB20AB68C980-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Fixture generator algorithm/version and independent oracle registry"}
r196_review: {"disposition":"New joint verification-only inclusion proposal","remaining_gate":"Actual source graph and runtime evidence NotRun."}
approved_design_scopes: ["MODEL-SCI1-observation-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/scientific/dataset.rs

**Revision 045 P095:** [Candidate refinement](../../../../docs/implementation/302-p095-scientific-observations.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/scientific/dataset.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved synthetic fixture ID or input descriptor → stable bounded typed dataset and oracle digest

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Generate deterministically from seed with canonical types, validate scope and deliver without real credentials

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown fixture or budget failure explicitly

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same seed and profile yield same fixture digest; incompatible input refuses
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific axis alignment and lineage (R078)

Pin tensor/axis generations, element type and lineage at one catalog cut before activation. Mutable aliases cannot retarget historical tensors. Missing mandatory coordinate digest prevents a qualified aligned projection.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-005](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-005), [M01-009](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-009), [M01-010](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-010), [M31-001](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-001), [M31-002](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-002), [M31-003](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-003), [M31-007](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-007), [M31-009](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-009), [M31-010](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-010).

Classical, waveform and hybrid observation artifacts share versioned descriptors and exact role-safe data references. A hybrid dataset may name qualified distinct carriers under a manifest, but one known member cannot authorize inspection or execution of unknown artifacts. Test exact waveform state and numerical observation round-trip while simulator, synthesizer and accelerator are absent; unsupported required semantics refuse or use a separately approved opaque carrier.

Admit immutable typed datasets with registered representation, ordered member and payload identity plus lineage; classify trusted typed, explicitly opaque and unsupported import separately. Classical input/output traces, qualified QDATA1 counts and WAVE1 observations are inert data; no execution, synthesis or device control attaches at publication. Fixture replacing a payload under a valid metadata label refuses if digest or representation does not match its pinned descriptor.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SealObservationDataset takes immutable typed metadata, member descriptors and complete digest/provenance evidence; validate metadata and ordered members before assembling one scoped inert revision. For an admitted scientific archive, reject reordered mandatory records even if wrapped in a recomputed checksum. Fixture held source observation calibration v1 remains associated with v1, and a byte-identical member claimed under mismatched units cannot acquire an exact dataset qualification.

## Paired interface R091 · G07

[Integration rule G07](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g07) · [Counterpart](../../../../crates/samueldb-model/src/scientific/provenance.contract.md).

G07 → crates/samueldb-model/src/scientific/provenance.contract.md. PrepareScientificRevision(orderedTypedMembers,descriptor,verifiedCoverage) validates logical member identity and exact carrier before returning candidate dataset plus lineage obligations; does not decide source observation role. Fixture identical values in measured and simulated candidate datasets can both validate as data but do not satisfy each other's provenance obligations.

## Paired interface R093 · N04

[Integration rule N04](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n04) · [Counterpart](../../../../crates/samueldb-model/src/scientific/mod.contract.md).

N04 → crates/samueldb-model/src/scientific/mod.contract.md. IssueScopedDatasetProof returns immutable dataset descriptor, exact typed role, completeness and required provenance bound to its approved representation after member validation. Archive digest alone is only structure. Fixture an exact measured dataset and identical simulated byte payload retain distinct roles; unknown required lineage prevents a verified semantic dataset proof.

## Implementation acceptance R095-MODEL-14

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

SCI-OBS1 candidate fixture exact 7/4 m inside [3/2,2] m, dataset/source/incarnation/sequence fixed, produces one scoped immutable observation after verified terminal integrity and metadata references. Identical replay is harmless; same key with 7/4 s or value outside admitted interval refuses and leaves previous revision pinned unchanged. No installation from digest alone and no residue of the invalid candidate.

## End-to-end schedule R098-N07-2

[Implementation schedule N07](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n07) · [Step 1](../../../../crates/samueldb-model/src/scientific/provenance.contract.md#end-to-end-schedule-r098-n07-1) · [Step 3](../../../../crates/samueldb-model/src/interoperability.contract.md#end-to-end-schedule-r098-n07-3). Documentary acceptance only; not executed.

N07 role 2/3 · Pair authoritative descriptor/unit/calibration references with scoped observation key and final canonical terminal proof. Valid exact duplicate key and equal canonical payload is harmless in its admitted replay case; competing same key with 7/4 s refuses. Interrupt before terminal validation or publication: no new dataset revision/proof and staged members remain private or are reclaimed safely.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record R098-N07 scoped observation key (D,S,epoch2,seq7), required references, original measured carrier 7/4 m with [3/2,2] m, and terminal proof. Test identical committed replay against independently counted one observation at cut, and a changed same-key 7/4 s against unchanged prior revision. Any new visible revision before terminal validation or acceptance that confuses unit context blocks scientific import signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Optional scientific import consumes qualified typed stream validation, original immutable provenance/units, complete termination proof and owner-admitted scope before assembling logical dataset proposal. Original-byte and authenticated carrier evidence arrive through the caller; model verifies required relationships and exact semantics, not archive IO or simulation. Missing required metadata/lineage or terminal proof blocks qualified publish, even when opaque bytes may be separately retained.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A fully verified SCI-OBS1 staged dataset with qualified scope, mandatory metadata and terminal proof may publish once; equal committed replay is harmless where qualified but conflicting data at same observation key refuses. Missing terminal/lineage proof yields no dataset revision, and private candidate references stay governed until safe cleanup. Retry original identity when publication outcome is uncertain, not duplicate import or opaque-to-typed substitution.

## Master clause reconciliation R119 M08-040

[Pinned master clause M08-040](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L333-L333) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m08-040). Reviewed-partial; design only, runtime NotRun.

For qualified QDATA1 keep the ordered logical wire IDs in immutable dataset descriptor, not inferred display sorting. Histogram "10" under [q2,q1] and [q1,q2] describes different typed observations even with equal counts and bytes. Validate exact width, uniqueness, nonnegative stated total and positive bin counts against the pinned representation before staging. Unknown circuit/gate semantics may qualify only separately authorized opacity, never execution or processor authority.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later SCI-OBS1 candidate: complete typed members, unit/calibration references, terminal digest and authorized role are separate from valid archive bytes. Keep stage private or qualified opaque-only when mandatory semantic proof unavailable; do not create destination revision from plausible payload. Exit requires independently verified identity/replay conflict and terminal/authority interruption evidence under [ p095 scientific observations](../../../../docs/implementation/302-p095-scientific-observations.md); no scientific provider execution enabled.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model owns typed logical dataset/observation lineage using types/schema/catalog/core/error; scoped carrier verification and admitted dataset terminal proof must be supplied by their respective owners, not direct archive/codec/runtime dependencies. Missing mandatory calibration/units/role or complete terminal evidence blocks semantic publication, even when a separately authorized opaque byte record can be retained.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-SCI-OBS: qualified SCI-OBS1 scoped source epoch/sequence carries exact 9/8 m within [1,5/4] m and approved calibration c2. Independently compare interval containment and exact source key, then verify one observation after identical replay. Changed same-key value 11/8 or missing terminal proof must not publish a new revision; preserve source evidence and observe candidate-stage cleanup. No runtime or customer-data qualification.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-012 · ScientificDatasetRevision](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-012)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L83: Failure decisions R116 | Review section |
| Serialization | L93: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R123 | Review section |
| Observability | L71: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3D6CDE3AAB20AB68C980-9E73E878F3 | 14 | requirement_group |
| REQ-3D6CDE3AAB20AB68C980-53D0C7ED15 | 19 | requirement_group |
| TEST-3D6CDE3AAB20AB68C980-2B1D6194EB | 24 | evidence_group |
| TEST-3D6CDE3AAB20AB68C980-DC9504B2F7 | 71 | evidence_group |
| TEST-3D6CDE3AAB20AB68C980-A6A0BF138A | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: SealObservationDataset takes immutable typed metadata, member descriptors and complete digest/provenance evidence; validate metadata and ordered members before assembling one scoped inert revision. For an admitted scientific archive, reject reordered mandatory records even if wrapped in a recomputed checksum. Fixture held source observation calibration v1 remains associated with v1, and a byte-identical member claimed under mismatched units cannot acquire an exact dataset qualification. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Generate deterministically from seed with canonical types, validate scope and deliver without real credentials; existing IDs REQ-3D6CDE3AAB20AB68C980-9E73E878F3, REQ-3D6CDE3AAB20AB68C980-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R128; L106: Model owns typed logical dataset/observation lineage using types/schema/catalog/core/error; scoped carrier verification and admitted dataset terminal proof must be supplied by their respective owners, not direct archive/codec/runtime dependencies. Missing mandatory calibration/units/role or complete terminal evidence blocks semantic publication, even when a separately authorized opaque byte record can be retained.; existing IDs TEST-3D6CDE3AAB20AB68C980-A6A0BF138A | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R116; L88: A fully verified SCI-OBS1 staged dataset with qualified scope, mandatory metadata and terminal proof may publish once; equal committed replay is harmless where qualified but conflicting data at same observation key refuses. Missing terminal/lineage proof yields no dataset revision, and private candidate references stay governed until safe cleanup. Retry original identity when publication outcome is uncertain, not duplicate import or opaque-to-typed substitution. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R132; L112: V132-SCI-OBS: qualified SCI-OBS1 scoped source epoch/sequence carries exact 9/8 m within [1,5/4] m and approved calibration c2. Independently compare interval containment and exact source key, then verify one observation after identical replay. Changed same-key value 11/8 or missing terminal proof must not publish a new revision; preserve source evidence and observe candidate-stage cleanup. No runtime or customer-data qualification.; existing IDs TEST-3D6CDE3AAB20AB68C980-A6A0BF138A | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3D6CDE3AAB20AB68C980-9E73E878F3, REQ-3D6CDE3AAB20AB68C980-53D0C7ED15 and existing verification identifiers TEST-3D6CDE3AAB20AB68C980-A6A0BF138A are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized typed dataset, scoped synthetic fixture and manifest → private validated dataset. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [provenance.contract.md](provenance.contract.md).

### Normative behaviour and paired acceptance

**REQ-3D6CDE3AAB20AB68C980-R153-01.** MUST bind complete typed members, units and calibration to terminal evidence

**TEST-3D6CDE3AAB20AB68C980-R153-01 (NotRun; verifies REQ-3D6CDE3AAB20AB68C980-R153-01).** SCI fixture has two observations but manifest omits calibration reference; typed adoption refuses despite valid archive hash. (NotRun).

**REQ-3D6CDE3AAB20AB68C980-R153-02.** MUST ensure deterministic synthetic fixture generation stays independent of real credentials

**TEST-3D6CDE3AAB20AB68C980-R153-02 (NotRun; verifies REQ-3D6CDE3AAB20AB68C980-R153-02).** Same admitted fixture seed and profile yields identical exact ordered member digest; changed seed distinct oracle; no ambient credentials read. (NotRun).

### Applicability and remaining decisions

Later SCI-OBS1 and declared synthetic fixtures. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish authorized typed dataset, scoped synthetic fixture and manifest under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate fixture seed, version and exact schema from generated values. Canonical output digest identifies only generated synthetic bytes, not real-world statistical validity. Budget checked before each generated extent. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-3D6CDE3AAB20AB68C980-R193-01.** Separate fixture seed, version and exact schema from generated values; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-3D6CDE3AAB20AB68C980-R193-01 (NotRun; verifies REQ-3D6CDE3AAB20AB68C980-R193-01).** Identical seed with different declared fixture version is not same provenance; insufficient grant yields no valid partial fixture digest.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Fixture generator algorithm/version and independent oracle registry.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Validate complete supplied logical observation sequence against immutable dataset descriptor/version, exact key identity/order/uniqueness, count and each quantity+provenance validation. Assemble charged candidate only; fixture generation/digest proof not selected. Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [measurement.contract.md](measurement.contract.md) · [provenance.contract.md](provenance.contract.md) · [mod.contract.md](mod.contract.md) · [311-distributed-and-science-evidence-reconciliation.md](../../../../docs/implementation/311-distributed-and-science-evidence-reconciliation.md).

**REQ-3D6CDE3AAB20AB68C980-R196-01.** The scientific/dataset role MUST implement its exact positive fixture contract while excluding live authority.

**TEST-3D6CDE3AAB20AB68C980-R196-01 (NotRun; verifies REQ-3D6CDE3AAB20AB68C980-R196-01).** Two distinct source keys ordered under one matching descriptor produce two observations; duplicate key, missing required calibration or declared count mismatch refuses entire candidate. Actual verification NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Joint proposal with underlying Rev196 candidate MODEL-SCI1-observation-pure: one private cfg(test)-only child tests/integration/scientific_descriptors.rs (relative ../../../../tests/integration/scientific_descriptors.rs) from crates/samueldb-model/src/scientific/dataset.rs only in exact isolated model-sci1-observation-pure native unit selector. Preserve earlier inline tests and ordinary graph; exact underlying owner source and normal dependency role set jointly approved first. No additional package, dev/build edge, separate Cargo integration target or public export; verify actual source resolution independently, no duplicated path inclusion.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [scientific_descriptors.contract.md](../../../../tests/integration/scientific_descriptors.contract.md).

**REQ-3D6CDE3AAB20AB68C980-R196-02.** crates/samueldb-model/src/scientific/dataset.contract.md MUST isolate the exact proposed tests/integration/scientific_descriptors.rs source attachment to selected test graph only.

**TEST-3D6CDE3AAB20AB68C980-R196-02 (NotRun; verifies REQ-3D6CDE3AAB20AB68C980-R196-02).** NotRun: in model-sci1-observation-pure, compare crates/samueldb-model/src/scientific/dataset.contract.md ordinary and unit source inventories, allow only named private test child and reject duplicate separate tests/integration/scientific_descriptors.rs integration target.

**Design handoff disposition:** New joint verification-only inclusion proposal.

**Remaining gate:** Actual source graph and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/scientific/dataset.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-SCI1-observation-pure. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3D6CDE3AAB20AB68C980-R197-01.** Preserve exact approved role crates/samueldb-model/src/scientific/dataset.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3D6CDE3AAB20AB68C980-R197-01 (NotRun; verifies REQ-3D6CDE3AAB20AB68C980-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/scientific/dataset.contract.md membership and scope MODEL-SCI1-observation-pure with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Validate complete supplied count, strictly increasing sequence, distinct observation IDs, exact supplied source inventory and quantity/provenance; charged returned collection; no source reads.

**REQ-R236-SRC-SCIENTIFIC-DATASET-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-SCIENTIFIC-DATASET-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/scientific_descriptors.rs only as private cfg(test) child under model-sci1-observation-pure + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
