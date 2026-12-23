---
document_id: "SDB-DOC-6864F47D9E561A070FBA"
title: "Rust contract: crates/samueldb-model/src/scientific/measurement.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/scientific/measurement.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/scientific/measurement.contract.md"
implementation_path: "crates/samueldb-model/src/scientific/measurement.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6864F47D9E561A070FBA-813FFB0E44","REQ-6864F47D9E561A070FBA-6D2BA34116","REQ-6864F47D9E561A070FBA-R153-01","REQ-6864F47D9E561A070FBA-R153-02","REQ-6864F47D9E561A070FBA-R193-01","REQ-6864F47D9E561A070FBA-R196-01","REQ-6864F47D9E561A070FBA-R197-01"]
test_ids: ["TEST-6864F47D9E561A070FBA-A2E94225D0","TEST-6864F47D9E561A070FBA-25FC8B2EAD","TEST-6864F47D9E561A070FBA-26A923AB66","TEST-6864F47D9E561A070FBA-R153-01","TEST-6864F47D9E561A070FBA-R153-02","TEST-6864F47D9E561A070FBA-R193-01","TEST-6864F47D9E561A070FBA-R196-01","TEST-6864F47D9E561A070FBA-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "d02b0391dcaca7537a7490212f7ce3e4e78111ea59b492efce48c1e6e5890686"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dfa6cb53b51728200f2e9f02fcdcafee26f5abb70796d929534ec9e632f011bb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6864F47D9E561A070FBA-813FFB0E44","REQ-6864F47D9E561A070FBA-6D2BA34116"],"dependency":["TEST-6864F47D9E561A070FBA-26A923AB66"],"verification":["TEST-6864F47D9E561A070FBA-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-6864F47D9E561A070FBA-R153-01","test":"TEST-6864F47D9E561A070FBA-R153-01","status":"NotRun"},{"requirement":"REQ-6864F47D9E561A070FBA-R153-02","test":"TEST-6864F47D9E561A070FBA-R153-02","status":"NotRun"},{"requirement":"REQ-6864F47D9E561A070FBA-R193-01","test":"TEST-6864F47D9E561A070FBA-R193-01","status":"NotRun"},{"requirement":"REQ-6864F47D9E561A070FBA-R196-01","test":"TEST-6864F47D9E561A070FBA-R196-01","status":"NotRun"},{"requirement":"REQ-6864F47D9E561A070FBA-R197-01","test":"TEST-6864F47D9E561A070FBA-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified unit/precision and conversion registry"}
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
approved_design_scopes: ["MODEL-SCI1-observation-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/scientific/measurement.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/scientific/measurement.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Numeric value, source/target context and declared resources → checked exact/rounded result

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use typed unit/precision/representation, checked finite computations and explicit rounding/flags

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue/Inexact/OutOfBudget; no ambient float or unlimited expansion

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsupported precision and preserve exact synthetic expected value
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact affine uncertainty envelopes (R072)

Derivative conversion binds source observation revision, source and target unit digests, profile, original uncertainty mode, and exact result. Recheck rights at publication; source remains unchanged. Unknown uncertainty stays Unknown after conversion. Failed upper/lower bound, resource exhaustion or revocation cannot publish point-only content.

## Scientific axis alignment and lineage (R078)

Coordinate conversion from centimetres to metres does not change temperature cell values or their uncertainty. Cell conversion needs separately admitted value-kind and point/displacement semantics tied to the same observation lineage.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M31-007](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-007).

Preserve exact measured carrier, unit/context and explicitly declared uncertainty or Unknown; avoid inventing uncertainty from carrier precision. A lossless adapter must preserve context and provenance rather than only reproducing the magnitude. Fixture exact quantity with unknown uncertainty stays distinct from verified singleton interval, and unsupported unit conversion refuses.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindQuantityForExactTransform takes exact value, unit/dimension, declared uncertainty role and calibration version; bind quantity-point versus difference before arithmetic. Require transformed uncertainty proof or preserve Unknown according to qualified context; normalization cannot create calibration evidence. Fixture an affine offset applies to a point and not its difference; applying unknown unit conversion or pretending Unknown is a singleton fails.

## Paired interface R089 · N07

[Integration rule N07](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n07) · [Counterpart](../../../../crates/samueldb-numeric/src/units.contract.md).

N07 ← crates/samueldb-numeric/src/units.contract.md. AdmitConvertedMeasurement(scopedSource,exactTransformResult,uncertaintyContext) checks provenance/role for the same transform edition, regenerates transformed uncertainty only when authorized semantics qualify, and keeps Unknown as Unknown. Fixture the exact point result 11 is retained without assigning zero uncertainty, and a difference result whose producer used point metadata refuses publication.

## Implementation acceptance R095-MODEL-15

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under event-time calibration evidence, fixture occurrence 14 arriving at 27 may use authorized calibration validity [10,15), preserving original timestamps and unit revision; occurrence 15 refuses that revision despite earlier ingestion metadata. Any separately approved raw record remains raw; candidate calibrated output and scratch disappear on failure, not a fallback calibrated value.

## End-to-end schedule R100-N06-3

[Implementation schedule N06](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n06) · [Step 1](../../../../crates/samueldb-numeric/src/units.contract.md#end-to-end-schedule-r100-n06-1) · [Step 2](../../../../crates/samueldb-numeric/src/measurement_context.contract.md#end-to-end-schedule-r100-n06-2). Documentary acceptance only; not executed.

N06 role 3/3 · Stage derived scientific observation only after both exact transform and context evidence match source role, immutable calibration and lineage. Exact output (8,[6,12]) retains linkage to original (3,[2,5]); wrong transformed interval or missing required calibration refuses before owner publication. No source rewrite or substitution of another exact value by matching displays.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N06 record original point 3 in [2,5], exact transform evidence y=2x+2 and independently expected derived point 8 in [6,12], with scoped original/calibration identity. Submit a mismatched calibration or changed lower endpoint while payload point remains 8: authoritative adoption refuses, keeps original observation unmodified and drops private candidate. Passing scalar arithmetic alone does not qualify measured provenance.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Require immutable approved observation/source/calibration evidence and the exact registered unit, precision and uncertainty roles before constructing a model quantity. Validate math/transform proof delivered through the qualified numeric/type owner seam and preserve source plus derived lineage; hand complete logical observation to owner. Unknown uncertainty or missing transform/context cannot gain a fabricated interval or rewritten source, and model does not infer domain decisions from numeric equality.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A known exact quantity within declared uncertainty under applicable calibration differs from an unknown uncertainty or out-of-range calibration at occurrence time. If required calibration/time context or exact transform cannot qualify, produce no calibrated observation; independently authorized raw evidence may remain explicitly raw. Drop derived candidate and retry with correct exact context, never assume sensor certainty or use ingestion time as fallback.

## Master clause reconciliation R118 M09-060

[Pinned master clause M09-060](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L439-L439) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-060). Reviewed-partial; design only, runtime NotRun.

Separate source observation precision, calibrated context edition and uncertainty from computed carrier equality when accepting a measurement projection. Choose a calibration by exact original event tick in its versioned half-open validity interval, never by arrival or destination commit position. An observation at excluded upper tick refuses that calibrated edition even if raw evidence can be separately retained, and later correction appends authorized derived lineage rather than rewriting its original context.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later SCI-OBS1 exact observation/verifiable metadata: pinned calibration/units, measurement role and explicit uncertainty must bind before a calibrated result can publish. Missing context or out-of-interval event refuses calibrated claim; separately permitted raw evidence stays raw. Exit with independent exact calibrated points/uncertainty, scope and event-time boundary controls under [302 p095 scientific observations](../../../../docs/implementation/302-p095-scientific-observations.md) and [394 r058 ingestion time contract](../../../../docs/implementation/394-r058-ingestion-time-contract.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Model consumes typed unit/calibration/context and exact transform evidence through its allowed interfaces and caller, not a new direct numeric, clock/runtime or laboratory controller edge. Keep source/derived observation roles and scoped proposal separate from computation and commit. Missing admitted physical/reference context or uncertainty proof blocks the qualified calibrated claim, rather than choosing a display unit or rewriting observations.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-MEASUREMENT-CLOCK: qualified calibration c3 valid [20,24) admits event at 23 received at 29; event tick 24 refuses that calibration even if arrival metadata says 22. Independent half-open oracle and recorded descriptor/retained original timestamps prove no observed-time fallback. Refused candidate cannot become calibrated; separately authorized raw evidence can remain raw.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-010 · ScientificMeasurementQuantity](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-010)
- [TYPE-SCI-013 · ScientificObservationBounds](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-013)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R116 | Review section |
| Serialization | L109: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R126 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6864F47D9E561A070FBA-813FFB0E44 | 12 | requirement_group |
| REQ-6864F47D9E561A070FBA-6D2BA34116 | 17 | requirement_group |
| TEST-6864F47D9E561A070FBA-A2E94225D0 | 22 | evidence_group |
| TEST-6864F47D9E561A070FBA-25FC8B2EAD | 65 | evidence_group |
| TEST-6864F47D9E561A070FBA-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: BindQuantityForExactTransform takes exact value, unit/dimension, declared uncertainty role and calibration version; bind quantity-point versus difference before arithmetic. Require transformed uncertainty proof or preserve Unknown according to qualified context; normalization cannot create calibration evidence. Fixture an affine offset applies to a point and not its difference; applying unknown unit conversion or pretending Unknown is a singleton fails. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use typed unit/precision/representation, checked finite computations and explicit rounding/flags; existing IDs REQ-6864F47D9E561A070FBA-813FFB0E44, REQ-6864F47D9E561A070FBA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Model consumes typed unit/calibration/context and exact transform evidence through its allowed interfaces and caller, not a new direct numeric, clock/runtime or laboratory controller edge. Keep source/derived observation roles and scoped proposal separate from computation and commit. Missing admitted physical/reference context or uncertainty proof blocks the qualified calibrated claim, rather than choosing a display unit or rewriting observations.; existing IDs TEST-6864F47D9E561A070FBA-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R116; L82: A known exact quantity within declared uncertainty under applicable calibration differs from an unknown uncertainty or out-of-range calibration at occurrence time. If required calibration/time context or exact transform cannot qualify, produce no calibrated observation; independently authorized raw evidence may remain explicitly raw. Drop derived candidate and retry with correct exact context, never assume sensor certainty or use ingestion time as fallback. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R132; L106: V132-MEASUREMENT-CLOCK: qualified calibration c3 valid [20,24) admits event at 23 received at 29; event tick 24 refuses that calibration even if arrival metadata says 22. Independent half-open oracle and recorded descriptor/retained original timestamps prove no observed-time fallback. Refused candidate cannot become calibrated; separately authorized raw evidence can remain raw.; existing IDs TEST-6864F47D9E561A070FBA-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6864F47D9E561A070FBA-813FFB0E44, REQ-6864F47D9E561A070FBA-6D2BA34116 and existing verification identifiers TEST-6864F47D9E561A070FBA-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed measurement, unit/calibration context and numeric policy → checked observation. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [394-r058-ingestion-time-contract.md](../../../../docs/implementation/394-r058-ingestion-time-contract.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md).

### Normative behaviour and paired acceptance

**REQ-6864F47D9E561A070FBA-R153-01.** MUST require declared calibration interval and source role before conversion

**TEST-6864F47D9E561A070FBA-R153-01 (NotRun; verifies REQ-6864F47D9E561A070FBA-R153-01).** Calibration valid [10,20), observation at 20 refuses qualified calibrated value, preserves raw fact only if admitted. (NotRun).

**REQ-6864F47D9E561A070FBA-R153-02.** MUST retain uncertainty/rounding context independently of magnitude

**TEST-6864F47D9E561A070FBA-R153-02 (NotRun; verifies REQ-6864F47D9E561A070FBA-R153-02).** Observed 12±1 and 12±2 share center but distinct uncertainty; missing uncertainty must not default zero. (NotRun).

### Applicability and remaining decisions

Later SCI-OBS1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed measurement, unit/calibration context and numeric policy under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep quantity context and numeric value jointly typed. Exact conversion requiring a rounding context must refuse if not admitted; source units and result precision remain traceable. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-6864F47D9E561A070FBA-R193-01.** Keep quantity context and numeric value jointly typed; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-6864F47D9E561A070FBA-R193-01 (NotRun; verifies REQ-6864F47D9E561A070FBA-R193-01).** Convert a rational requiring nonterminating decimal representation without rounded context; refuse rather than return host float.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified unit/precision and conversion registry.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Check exact supplied Rational quantity and closed uncertainty endpoints under same explicitly registered synthetic unit/dimension/calibration context, using exact comparator; return inert validated measurement only. No unit conversion or dimension inference from label. Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../../docs/implementation/302-p095-scientific-observations.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [dataset.contract.md](dataset.contract.md) · [provenance.contract.md](provenance.contract.md) · [mod.contract.md](mod.contract.md) · [311-distributed-and-science-evidence-reconciliation.md](../../../../docs/implementation/311-distributed-and-science-evidence-reconciliation.md).

**REQ-6864F47D9E561A070FBA-R196-01.** The scientific/measurement role MUST implement its exact positive fixture contract while excluding live authority.

**TEST-6864F47D9E561A070FBA-R196-01 (NotRun; verifies REQ-6864F47D9E561A070FBA-R196-01).** 3/2 m within [7/5,8/5] m valid; 2 m outside or interval in seconds refuses, unknown conversion context not used. Actual verification NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/scientific/measurement.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-SCI1-observation-pure. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6864F47D9E561A070FBA-R197-01.** Preserve exact approved role crates/samueldb-model/src/scientific/measurement.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6864F47D9E561A070FBA-R197-01 (NotRun; verifies REQ-6864F47D9E561A070FBA-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/scientific/measurement.contract.md membership and scope MODEL-SCI1-observation-pure with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Exact Rational magnitude and closed uncertainty under same unit/dimension/calibration/version via Numeric owner comparator; no conversion.

**REQ-R236-SRC-SCIENTIFIC-MEASUREMENT-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-SCIENTIFIC-MEASUREMENT-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
