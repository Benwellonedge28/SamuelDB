---
document_id: "SDB-DOC-201413A2C3122AFB872E"
title: "Rust contract: crates/samueldb-model/src/model_descriptor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/model_descriptor.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/model_descriptor.contract.md"
implementation_path: "crates/samueldb-model/src/model_descriptor.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-201413A2C3122AFB872E-813FFB0E44","REQ-201413A2C3122AFB872E-6D2BA34116","REQ-201413A2C3122AFB872E-R153-01","REQ-201413A2C3122AFB872E-R153-02","REQ-201413A2C3122AFB872E-R160-01"]
test_ids: ["TEST-201413A2C3122AFB872E-A2E94225D0","TEST-201413A2C3122AFB872E-9FC8F8A341","TEST-201413A2C3122AFB872E-462CB555EF","TEST-201413A2C3122AFB872E-R153-01","TEST-201413A2C3122AFB872E-R153-02","TEST-201413A2C3122AFB872E-R160-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "30a2a1252b7bdb97e62b6ba02cb970a8666dbc61fd8fcdb553d08f13e1baf5c9"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b394c22b1197744602e442bbfa8125f5006e0c9c4c0ccadb5d6a6847457e4954"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-201413A2C3122AFB872E-813FFB0E44","REQ-201413A2C3122AFB872E-6D2BA34116"],"dependency":["TEST-201413A2C3122AFB872E-462CB555EF"],"verification":["TEST-201413A2C3122AFB872E-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-201413A2C3122AFB872E-R153-01","test":"TEST-201413A2C3122AFB872E-R153-01","status":"NotRun"},{"requirement":"REQ-201413A2C3122AFB872E-R153-02","test":"TEST-201413A2C3122AFB872E-R153-02","status":"NotRun"},{"requirement":"REQ-201413A2C3122AFB872E-R160-01","test":"TEST-201413A2C3122AFB872E-R160-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/model_descriptor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/model_descriptor.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../docs/implementation/features/F15.md), [F16](../../../docs/implementation/features/F16.md), [F38](../../../docs/implementation/features/F38.md), [F39](../../../docs/implementation/features/F39.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed fields, identity and catalog epoch → qualified descriptor/evolution or projected value

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleSchema or ConstraintViolation before change

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rename preserves identity while incompatible schema/provider refuses silent retyping
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Freeze stable field/access-role IDs, exact type/profile versions, default and constraint revisions, and named conversion edges in one immutable descriptor generation. Reusing printable names or reordering a descriptor cannot carry an old binding onto new IDs. A legacy reader that cannot qualify a required new semantics marker refuses rather than treating it as optional metadata.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-039](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-039), [M08-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-040), [M31-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-001), [M31-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-009), [M31-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-010).

Bind declared hardware component/port or quantum logical-wire descriptor to the shared type ID/version and qualified data-level validator where declared. Descriptor admission checks scoped references and shape, never native compilation, arbitrary callback, gate execution or synthesis. Malformed port/wire references refuse before catalog publication; opaque retention does not give semantic index eligibility.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CheckModelUse takes immutable model descriptor and requested mode, pins exact field/type/context dependencies from one catalog generation and validates their role before creating a use binding. Metadata-only inspection can succeed where trusted interpretation is unsupported; it cannot mint typed geometry, comparison semantics or active provider authority. Fixture a qualified WAVE1 descriptor can be inspected without opening a synthesis path, and an unknown mandatory provenance field prevents an exact typed projection.

## Paired interface R090 · A09

[Integration rule A09](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a09) · [Counterpart](../../../crates/samueldb-model/src/adapter.contract.md).

A09 → crates/samueldb-model/src/adapter.contract.md. BindModelAdapterBasis freezes exact model/schema edition, operation role, stable field identity and covered scope from one authorized descriptor generation before proposing adapter use. Return a qualification basis, not mutation authority. Fixture read-qualified sparse descriptor does not imply exact write/schema conversion eligibility.

## Implementation acceptance R096-MODEL-12

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

A scoped model descriptor may qualify read of registered shape and still deny writes. Build synthetic descriptor with one supported read comparator and absent write validator; read admits exact shape, write refuses before recorder/provider call. Old descriptor fingerprint with same display label but different comparator edition cannot authorize reuse; retain no staging grant for unsupported operation.

## End-to-end schedule R101-N05-1

[Implementation schedule N05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n05) · [Step 2](../../../crates/samueldb-model/src/model.contract.md#end-to-end-schedule-r101-n05-2) · [Step 3](../../../crates/samueldb-model/src/adapter.contract.md#end-to-end-schedule-r101-n05-3). Documentary acceptance only; not executed.

N05 role 1/3 · Freeze qualified typed read descriptor E@g3 with exact comparator and projection authorization. Descending/alternate comparator isn't granted by admission of ascending Text order. Reject comparator/context mismatch or superseded evidence before asking provider for typed rows.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N05 record immutable typed read descriptor E@g3, ascending Text comparator identity and projection scope, matching an independently specified descriptor/effect table. Offer descending comparator or g4 descriptor with the same textual name; observe refusal before provider call and zero returned bound read. Successful metadata parsing cannot qualify comparator substitution.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume trusted catalog/schema basis, stable model identity and declared interpretation role with registered type/comparator evidence. Freeze exact descriptor and bind needed qualification before handing to adapter/operation; inspection must remain possible only under authorized metadata without promising semantic use. Missing child semantics or comparator prevents qualified interpretation, not a fallback to byte order or model-local type registry.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A qualified read comparator and field descriptor define only their pinned operation; same displayed schema under a new edition or unsupported write classifier cannot extend it. Missing mandatory field semantics or changed descriptor evidence refuses before adapter invocation. Drop transient check, preserve eligible metadata inspection where separately allowed, and retry an explicitly authorized binding under the correct descriptor rather than guessing comparator or editing the catalog.

## Master clause reconciliation R120 M09-062

[Pinned master clause M09-062](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L441-L441) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-062). Reviewed-partial; design only, runtime NotRun.

A custom model descriptor must identify its logical record/operations in terms of shared registered TypeID/version, selected model role and authorized catalog scope before a typed adapter can open. It may expose an opaque or inspection-only projection when semantics are unavailable if explicitly qualified, but cannot register a competing transaction/type authority or infer unsupported model operations from a compatible payload shape.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C descriptor authority: authenticated/runtime model extensions are not part of the synthetic typed durable subset. Its exact recovered descriptor generation and allowed operations must match scope and verified catalog proof before interpretation, else refuse and do not infer semantic support from shape. Exit with durable descriptor/read linkage and changed/unknown descriptor controls under [71 d1c catalog records](../../../docs/implementation/71-d1c-catalog-records.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Take authorized catalog/schema descriptor basis, stable identity and shared type-operation evidence from existing allowed edges. Freeze logical model description without becoming a second schema/type register or importing codec/query to infer handlers. An exact read qualification is not a write port. Missing comparator or required type evidence can block semantic use even where narrower metadata inspection remains authorized.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-DESCRIPTOR-OP: fixture read-qualified comparator for a relation field permits exact typed order, not unqualified view writes. Supply same-shaped descriptor with changed comparator edition and assert denied reuse before opening data source. Keep exact typed metadata version and explicitly requested operation, observed provider-call zero on failure, and no read-to-write capability transfer.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-201413A2C3122AFB872E-813FFB0E44 | 12 | requirement_group |
| REQ-201413A2C3122AFB872E-6D2BA34116 | 17 | requirement_group |
| TEST-201413A2C3122AFB872E-A2E94225D0 | 22 | evidence_group |
| TEST-201413A2C3122AFB872E-9FC8F8A341 | 61 | evidence_group |
| TEST-201413A2C3122AFB872E-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: CheckModelUse takes immutable model descriptor and requested mode, pins exact field/type/context dependencies from one catalog generation and validates their role before creating a use binding. Metadata-only inspection can succeed where trusted interpretation is unsupported; it cannot mint typed geometry, comparison semantics or active provider authority. Fixture a qualified WAVE1 descriptor can be inspected without opening a synthesis path, and an unknown mandatory provenance field prevents an  […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision; existing IDs REQ-201413A2C3122AFB872E-813FFB0E44, REQ-201413A2C3122AFB872E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Take authorized catalog/schema descriptor basis, stable identity and shared type-operation evidence from existing allowed edges. Freeze logical model description without becoming a second schema/type register or importing codec/query to infer handlers. An exact read qualification is not a write port. Missing comparator or required type evidence can block semantic use even where narrower metadata inspection remains authorized.; existing IDs TEST-201413A2C3122AFB872E-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: A qualified read comparator and field descriptor define only their pinned operation; same displayed schema under a new edition or unsupported write classifier cannot extend it. Missing mandatory field semantics or changed descriptor evidence refuses before adapter invocation. Drop transient check, preserve eligible metadata inspection where separately allowed, and retry an explicitly authorized binding under the correct descriptor rather than guessing comparator or editing the catalog. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: V134-DESCRIPTOR-OP: fixture read-qualified comparator for a relation field permits exact typed order, not unqualified view writes. Supply same-shaped descriptor with changed comparator edition and assert denied reuse before opening data source. Keep exact typed metadata version and explicitly requested operation, observed provider-call zero on failure, and no read-to-write capability transfer.; existing IDs TEST-201413A2C3122AFB872E-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-201413A2C3122AFB872E-813FFB0E44, REQ-201413A2C3122AFB872E-6D2BA34116 and existing verification identifiers TEST-201413A2C3122AFB872E-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned field/role IDs, type/profile versions and catalog epoch → logical descriptor. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [421-r090-paired-interface-boundary-review.md](../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [adapter.contract.md](adapter.contract.md).

### Normative behaviour and paired acceptance

**REQ-201413A2C3122AFB872E-R153-01.** MUST preserve stable field IDs while refusing unsupported evolution

**TEST-201413A2C3122AFB872E-R153-01 (NotRun; verifies REQ-201413A2C3122AFB872E-R153-01).** Descriptor e1 field F1 Integer renamed under e2; same ID valid, changing type to Text requires qualified evolution not silent reinterpretation. (NotRun).

**REQ-201413A2C3122AFB872E-R153-02.** MUST qualify exact descriptor generation independent of shape equality

**TEST-201413A2C3122AFB872E-R153-02 (NotRun; verifies REQ-201413A2C3122AFB872E-R153-02).** e3 and e4 identical field arrays but different access role edition; e3 proof cannot bind e4 route. (NotRun).

### Applicability and remaining decisions

D1C and later registered descriptors. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish pinned field/role ids, type/profile versions and catalog epoch under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### First-profile descriptor role without a new model identity
The G1-V branch of the selected shared descriptor module consumes the immutable authorized catalog descriptor, exact ObjectID/Relation-or-KV kind, owner scope and coherent root/creation/catalog witness, plus exact type and comparator binding. It projects the same checked representation to the typed model carrier, not an independently registered object, a second descriptor allocator or a new ModelID. The logical model kind is already admitted by the named first profile; similarly shaped foreign kind or different pinned descriptor cannot be substituted. No rename/ALTER/evolution, default inference, additional model registry publication or runtime provider selection is available from this branch. Generic R153 rename/edition fixtures apply only to separately qualified model evolution. Retain the approved relation/table and KV namespace current-scope evidence rather than minting additional identity or test IDs.

Controlling design references: [model_id.contract.md](model_id.contract.md) · [model.contract.md](model.contract.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md) · [schema.contract.md](../../samueldb-schema/src/schema.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-201413A2C3122AFB872E-R160-01.** MUST consume only a descriptor installed by the applicable terminal/catalog authority; privately prepared and reserved descriptors are not visible to relation or KV reads, and coherent readers never bind same-shaped descriptors from a different ID.

**TEST-201413A2C3122AFB872E-R160-01 (NotRun; verifies REQ-201413A2C3122AFB872E-R160-01).** NotRun: Reserve a descriptor for A without terminal proof, keeping it invisible. After a committed descriptor B with the same layout, A lookup cannot resolve B by shape.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
