---
document_id: "SDB-DOC-827E8B04E7DE42246649"
title: "Rust contract: crates/samueldb-model/src/interoperability.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/interoperability.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/interoperability.contract.md"
implementation_path: "crates/samueldb-model/src/interoperability.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-827E8B04E7DE42246649-C6867AC191","REQ-827E8B04E7DE42246649-7DB322AFFE","REQ-827E8B04E7DE42246649-R153-01","REQ-827E8B04E7DE42246649-R153-02","REQ-827E8B04E7DE42246649-R165-01","REQ-827E8B04E7DE42246649-R193-01","REQ-827E8B04E7DE42246649-R196-01","REQ-827E8B04E7DE42246649-R197-01"]
test_ids: ["TEST-827E8B04E7DE42246649-1190F25CA0","TEST-827E8B04E7DE42246649-E2DCB101A1","TEST-827E8B04E7DE42246649-C887F60636","TEST-827E8B04E7DE42246649-R153-01","TEST-827E8B04E7DE42246649-R153-02","TEST-827E8B04E7DE42246649-R165-01","TEST-827E8B04E7DE42246649-R193-01","TEST-827E8B04E7DE42246649-R196-01","TEST-827E8B04E7DE42246649-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P096","P097","P099"]
prior_document_sha256: "6ad81082103b24a261facae576442829d2afd08594836ed94dfe5bcd65a259b7"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e91e227e1a68eaf136d8da2e27908e028836554d9f1adebdcfef9261999e83c4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-827E8B04E7DE42246649-C6867AC191","REQ-827E8B04E7DE42246649-7DB322AFFE"],"dependency":["TEST-827E8B04E7DE42246649-C887F60636"],"verification":["TEST-827E8B04E7DE42246649-C887F60636"]}}
paired_requirement_tests: [{"requirement":"REQ-827E8B04E7DE42246649-R153-01","test":"TEST-827E8B04E7DE42246649-R153-01","status":"NotRun"},{"requirement":"REQ-827E8B04E7DE42246649-R153-02","test":"TEST-827E8B04E7DE42246649-R153-02","status":"NotRun"},{"requirement":"REQ-827E8B04E7DE42246649-R165-01","test":"TEST-827E8B04E7DE42246649-R165-01","status":"NotRun"},{"requirement":"REQ-827E8B04E7DE42246649-R193-01","test":"TEST-827E8B04E7DE42246649-R193-01","status":"NotRun"},{"requirement":"REQ-827E8B04E7DE42246649-R196-01","test":"TEST-827E8B04E7DE42246649-R196-01","status":"NotRun"},{"requirement":"REQ-827E8B04E7DE42246649-R197-01","test":"TEST-827E8B04E7DE42246649-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified cross-model conversion and joint transaction profile"}
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-QDATA1-histogram-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
approved_design_scopes: ["MODEL-QDATA1-histogram-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/interoperability.rs

**Revision 045 P097:** [Candidate refinement](../../../docs/implementation/304-p097-hdl-immutable-waveform-index.md). Existing authority remains controlling.

**Revision 045 P096:** [Candidate refinement](../../../docs/implementation/303-p096-quantum-data-descriptors.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/interoperability.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../docs/implementation/features/F15.md), [F16](../../../docs/implementation/features/F16.md), [F38](../../../docs/implementation/features/F38.md), [F39](../../../docs/implementation/features/F39.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed value/reference and counterpart model profile → approved shared logical representation

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Retain stable IDs and exact scopes, use qualified multi-model transaction and preserve missing vs null

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or explicit InexactConversion before applying

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Atomic row/reference mutation under one scope leaves neither action on abort
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Classify each artifact by explicit typed role and descriptor revision before typed interpretation. Equal shape does not equate observed waveform, quantum histogram and simulated state. Qualified opaque copy cannot claim successful typed conversion.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-006](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-006), [M08-039](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-039), [M08-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-040), [M31-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-003), [M31-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-009), [M31-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-010).

Support inert carrier paths for circuit artifacts only where explicitly qualified and exact typed QDATA1 measurement histograms within their narrow profile; unsupported device effects cannot be requested by interpreting payload text. Tagged measurements preserve wire order and exact counts independently of backend indexing; receiving an opaque artifact is not evidence that a circuit can execute or that results are physically verified.

For qualified QDATA1 preserve ordered unique logical wires, width-exact bit keys and nonnegative stated shots equal to sum of positive bins; WAVE1 preserves typed signal widths, 0/1/X/Z words, positive rational tick period and ordered change records. Neither runtime, simulator correctness nor HDL language execution is asserted. Unsupported mandatory circuit/gate or HDL semantics may only enter the separately admitted opaque carrier, preserving original bytes and associated context; they are not silently downgraded to a profile that omits them.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitQDATA1Histogram takes scoped experiment, declared ordered wire IDs, shot total and ordered bins, validates uniqueness, exact binary width and positive bin counts before checked sum comparison; no gate/runtime calls. ReadWAVE1Signal takes a complete pinned generation and tick; find last ordered predecessor including same-tick changes, verify addressed record and refuse or exact-scan if generation proof fails. Fixtures [a,b], 01:2 and 10:1 decode only against the declared wire order; dropping WAVE1's later 10 at tick 5 must not produce XZ from an authentic earlier chunk.

## Paired interface R092 · N04

[Integration rule N04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n04) · [Counterpart](../../../crates/samueldb-model/src/media/mod.contract.md).

N04 ← crates/samueldb-model/src/media/mod.contract.md. ProjectRolePreservingMedia rejects a carrier whose selected role, lineage or receiving decoder cannot represent every mandatory export obligation. For an authorized opaque carrier preserve exact source bytes and required custody metadata without interpretation. Fixture archival reproduction of OCR result alone cannot claim original-image restoration; matching output digest does not erase the role mismatch.

## Implementation acceptance R095-MODEL-17

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

QDATA1 fixture ordered wires [b,a,c], bins 011:2 and 100:3, shot count 5; 011 means b=0,a=1,c=1. Width-2 bin or declared count 6 refuses before typed publication, even with valid outer digest. WAVE1 fixture two changes X then Z for one one-bit signal at (8,0),(8,1), query tick 8 sees Z and tick 7 is UNSET only with complete proof; omitted later change demands qualified exact scan or refusal, not X. Keep both artifact profiles inert with zero execution/device calls.

## End-to-end schedule R098-N07-3

[Implementation schedule N07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n07) · [Step 1](../../../crates/samueldb-model/src/scientific/provenance.contract.md#end-to-end-schedule-r098-n07-1) · [Step 2](../../../crates/samueldb-model/src/scientific/dataset.contract.md#end-to-end-schedule-r098-n07-2). Documentary acceptance only; not executed.

N07 role 3/3 · Export or adopt only verified committed N07 member set with exact measured role, edition, units, original lineage and required evidence. An opaque carriage policy can preserve a separately eligible byte stream but does not confer typed scientific interpretation. Destination unable to represent c1/role fails claimed lossless import; no simulator/provider execution or destination revision.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R098-N07 exact scientific projection, require observed preservation of measured role, 7/4 m, interval [3/2,2], c1 and original lineage; independently compare declared member/context tuple with decoded export. Receiver losing c1 or role must refuse typed losslessness even if bytes can be separately retained opaquely. Destination revision or simulator call on that refusal is a blocker.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume exact source role, committed immutable source representation, registered mapping and receiving typed/opaque qualification evidence through owners. Verify every required role, context and lineage can survive the selected mode, then provide a scoped logical projection/adoption proposal to transport or transaction caller. Opaque retention is not semantic conversion; absent mandatory provenance or unauthenticated source blocks typed losslessness.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Typed lossless transfer requires exact role, enough qualified target type/provenance support and complete authorized artifact; authorized opaque carrier may preserve bytes only when its own required context survives. Missing mandatory role/calibration blocks typed transfer despite matching digest. Drop tentative destination proposal and avoid compute/device calls; retry qualified explicit opaque or exact typed route, not metadata truncation or promoted semantic claim.

## Master clause reconciliation R117 M31-010

[Pinned master clause M31-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1289-L1289) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m31-010). Reviewed-partial; design only, runtime NotRun.

For WAVE1 HDL trace, order lookup by authorized signal and exact tick/change order under pinned trace revision, while signal width and 0/1/X/Z distinguish unknown and high impedance from absence. Mark UNSET only when complete relevant revision proof establishes no predecessor. If valid chunk proof exists for an older X record but a later Z at the same tick was omitted from the index generation, use verified exact fallback or refuse, and never credit data interchange as HDL synthesis/simulation.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later named SCI-OBS1/QDATA1/WAVE1 carriers are independent of first typed value support. Verified mandatory role, source provenance and receiver semantics are needed before any typed lossless claim; missing evidence refuses typed adoption and only separately authorized opacity can survive. Exit with qualified observation, ordered-wire and waveform fixtures under [302 p095 scientific observations](../../../docs/implementation/302-p095-scientific-observations.md), [303 p096 quantum data descriptors](../../../docs/implementation/303-p096-quantum-data-descriptors.md) and [304 p097 hdl immutable waveform index](../../../docs/implementation/304-p097-hdl-immutable-waveform-index.md); never infer runtime execution.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model validates exact logical representations and required lineage through its allowed typed/catalog/schema/core/error boundaries, taking verified carrier/source proofs as inputs from caller. No direct encoding/archive/workflow/simulator dependencies to reconstruct missing semantic facts or drive equipment. Unavailable recipient type/role proof blocks exact typed adoption, separate from explicitly governed opaque transport.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-QDATA-WAVE: for QDATA1 wires [q2,q0,q1] and typed bins 001:4,110:2, independent sum 6 and first bin means q2=0,q0=0,q1=1. Wrong declared total 7 refuses before publish. For separately qualified WAVE1 signal width 2, updates (7,0)=0X and (7,1)=Z1 yield Z1 at tick 7; absent second record in proof cannot turn valid 0X into complete result. Scope both data initiatives independently; no decoder result grants simulation or hardware action.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-016 · QuantumExperimentRevision](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-016)
- [TYPE-SCI-017 · QuantumLogicalWireOrder](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-017)
- [TYPE-SCI-018 · QuantumShotHistogram](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-018)
- [TYPE-SCI-019 · HDLWaveformTraceRevision](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-019)
- [TYPE-SCI-020 · HDLSignalStateWord](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-020)
- [TYPE-SCI-021 · HDLWaveformIndexWitness](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-021)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L39: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R125 | Review section |
| Observability | L67: Implementation sign-off evidence R107 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-827E8B04E7DE42246649-C6867AC191 | 16 | requirement_group |
| REQ-827E8B04E7DE42246649-7DB322AFFE | 21 | requirement_group |
| TEST-827E8B04E7DE42246649-1190F25CA0 | 26 | evidence_group |
| TEST-827E8B04E7DE42246649-E2DCB101A1 | 67 | evidence_group |
| TEST-827E8B04E7DE42246649-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: AdmitQDATA1Histogram takes scoped experiment, declared ordered wire IDs, shot total and ordered bins, validates uniqueness, exact binary width and positive bin counts before checked sum comparison; no gate/runtime calls. ReadWAVE1Signal takes a complete pinned generation and tick; find last ordered predecessor including same-tick changes, verify addressed record and refuse or exact-scan if generation proof fails. Fixtures [a,b], 01:2 and 10:1 decode only against the declared wire order; dropping […] | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Retain stable IDs and exact scopes, use qualified multi-model transaction and preserve missing vs null; existing IDs REQ-827E8B04E7DE42246649-C6867AC191, REQ-827E8B04E7DE42246649-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R129; L102: Model validates exact logical representations and required lineage through its allowed typed/catalog/schema/core/error boundaries, taking verified carrier/source proofs as inputs from caller. No direct encoding/archive/workflow/simulator dependencies to reconstruct missing semantic facts or drive equipment. Unavailable recipient type/role proof blocks exact typed adoption, separate from explicitly governed opaque transport.; existing IDs TEST-827E8B04E7DE42246649-C887F60636 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: Typed lossless transfer requires exact role, enough qualified target type/provenance support and complete authorized artifact; authorized opaque carrier may preserve bytes only when its own required context survives. Missing mandatory role/calibration blocks typed transfer despite matching digest. Drop tentative destination proposal and avoid compute/device calls; retry qualified explicit opaque or exact typed route, not metadata truncation or promoted semantic claim. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R132; L108: V132-QDATA-WAVE: for QDATA1 wires [q2,q0,q1] and typed bins 001:4,110:2, independent sum 6 and first bin means q2=0,q0=0,q1=1. Wrong declared total 7 refuses before publish. For separately qualified WAVE1 signal width 2, updates (7,0)=0X and (7,1)=Z1 yield Z1 at tick 7; absent second record in proof cannot turn valid 0X into complete result. Scope both data initiatives independently; no decoder result grants simulation or hardware action.; existing IDs TEST-827E8B04E7DE42246649-C887F60636 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-827E8B04E7DE42246649-C6867AC191, REQ-827E8B04E7DE42246649-7DB322AFFE and existing verification identifiers TEST-827E8B04E7DE42246649-C887F60636 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped typed reference and destination model profile → validated shared logical carrier. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [302-p095-scientific-observations.md](../../../docs/implementation/302-p095-scientific-observations.md) · [303-p096-quantum-data-descriptors.md](../../../docs/implementation/303-p096-quantum-data-descriptors.md) · [304-p097-hdl-immutable-waveform-index.md](../../../docs/implementation/304-p097-hdl-immutable-waveform-index.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [423-r092-paired-admission-and-retirement-review.md](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

### Normative behaviour and paired acceptance

**REQ-827E8B04E7DE42246649-R153-01.** MUST preserve exact identity, presence and role in qualified transfer

**TEST-827E8B04E7DE42246649-R153-01 (NotRun; verifies REQ-827E8B04E7DE42246649-R153-01).** Document field absent and field NULL serialize into destination carrier as different admitted states; reject lossy adapter. (NotRun).

**REQ-827E8B04E7DE42246649-R153-02.** MUST deny lossless claim if destination cannot represent required provenance

**TEST-827E8B04E7DE42246649-R153-02 (NotRun; verifies REQ-827E8B04E7DE42246649-R153-02).** SCI observation with unit and calibration references sent to carrier lacking calibration; withhold typed lossless result, opaque-only if separately qualified. (NotRun).

### Applicability and remaining decisions

Named SCI-OBS1/QDATA1/WAVE1 carriers otherwise disabled. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped typed reference and destination model profile under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [120-sdl-g1-property-graph-profile.md](../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [121-sdl-g1-identity-and-policy.md](../../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [122-sdl-g1-reference-execution-and-interop.md](../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md).

**REQ-827E8B04E7DE42246649-R165-01.** Interoperability MUST keep direction-specific conversion approval and may not infer inverse mapping, preserved identity or equivalent Missing/NULL behavior from successful outbound conversion.

**TEST-827E8B04E7DE42246649-R165-01 (NotRun; verifies REQ-827E8B04E7DE42246649-R165-01).** NotRun: Projection converts typed doc into permitted flattened output that omits a key; inverse lacks lossless null/missing qualification and refuses without creating values.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Map shared typed representation by stable model/field identity and version, not display value. Cross-model stage carries all dependencies to shared transaction; unsupported conversion creates no staged write. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [304-p097-hdl-immutable-waveform-index.md](../../../docs/implementation/304-p097-hdl-immutable-waveform-index.md) · [303-p096-quantum-data-descriptors.md](../../../docs/implementation/303-p096-quantum-data-descriptors.md) · [F15.md](../../../docs/implementation/features/F15.md) · [F16.md](../../../docs/implementation/features/F16.md).

**REQ-827E8B04E7DE42246649-R193-01.** Map shared typed representation by stable model/field identity and version, not display value; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-827E8B04E7DE42246649-R193-01 (NotRun; verifies REQ-827E8B04E7DE42246649-R193-01).** Row reference points to graph node with same display name as replacement but different ID; no identity substitute; abort leaves both original states.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified cross-model conversion and joint transaction profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Validate exact QDATA1 typed inert measured-bit histogram fixture, strict binary key width/byte order, distinct logical wire IDs, exact positive counts and total sum, preserve revision/provenance without device or generic conversion semantics. Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [303-p096-quantum-data-descriptors.md](../../../docs/implementation/303-p096-quantum-data-descriptors.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-827E8B04E7DE42246649-R196-01.** The interoperability role MUST implement its exact positive fixture contract while excluding live authority.

**TEST-827E8B04E7DE42246649-R196-01 (NotRun; verifies REQ-827E8B04E7DE42246649-R196-01).** 01:2,10:1 on [a,b] validates total3; same bins total4 refuses. Changing wire order changes descriptor and correspondence, not silent remapping. Actual verification NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-QDATA1-histogram-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/interoperability.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-QDATA1-histogram-pure. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-827E8B04E7DE42246649-R197-01.** Preserve exact approved role crates/samueldb-model/src/interoperability.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-827E8B04E7DE42246649-R197-01 (NotRun; verifies REQ-827E8B04E7DE42246649-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/interoperability.contract.md membership and scope MODEL-QDATA1-histogram-pure with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Validate complete ordered binary measured histogram keys and wire identities; exact positive arbitrary Integer counts and owner-computed total. No simulator, device, conversion or proof.

**REQ-R236-SRC-INTEROPERABILITY-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-INTEROPERABILITY-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
