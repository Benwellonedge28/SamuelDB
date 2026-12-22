---
document_id: "SDB-DOC-884B9052E9D0D5C90000"
title: "Rust contract: crates/samueldb-model/src/relational/column.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 172
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/relational/column.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/relational/column.contract.md"
implementation_path: "crates/samueldb-model/src/relational/column.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-884B9052E9D0D5C90000-813FFB0E44","REQ-884B9052E9D0D5C90000-6D2BA34116","REQ-884B9052E9D0D5C90000-R153-01","REQ-884B9052E9D0D5C90000-R153-02","REQ-884B9052E9D0D5C90000-R171-01","REQ-884B9052E9D0D5C90000-R172-01"]
test_ids: ["TEST-884B9052E9D0D5C90000-A2E94225D0","TEST-884B9052E9D0D5C90000-1559B87472","TEST-884B9052E9D0D5C90000-462CB555EF","TEST-884B9052E9D0D5C90000-R153-01","TEST-884B9052E9D0D5C90000-R153-02","TEST-884B9052E9D0D5C90000-R171-01","TEST-884B9052E9D0D5C90000-R172-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "4ced7f3689ff5063d9882e4cc598dcd428af9de505469edb0280485cc669f6b7"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "aed64427102c55a8394dbe5f0481355de5ded2521b55527f78e80f3a038c18a4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-884B9052E9D0D5C90000-813FFB0E44","REQ-884B9052E9D0D5C90000-6D2BA34116"],"dependency":["TEST-884B9052E9D0D5C90000-462CB555EF"],"verification":["TEST-884B9052E9D0D5C90000-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-884B9052E9D0D5C90000-R153-01","test":"TEST-884B9052E9D0D5C90000-R153-01","status":"NotRun"},{"requirement":"REQ-884B9052E9D0D5C90000-R153-02","test":"TEST-884B9052E9D0D5C90000-R153-02","status":"NotRun"},{"requirement":"REQ-884B9052E9D0D5C90000-R171-01","test":"TEST-884B9052E9D0D5C90000-R171-01","status":"NotRun"},{"requirement":"REQ-884B9052E9D0D5C90000-R172-01","test":"TEST-884B9052E9D0D5C90000-R172-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/relational/column.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/relational/column.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned table and column descriptor → logical column binding or scoped refusal.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve ColumnID, type/layout-independent semantics, nullability and default under the admitted catalog revision.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject invalid scope, unknown column or stale catalog without selecting a replacement by position.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Drop and recreate the same column name: a binding to the old ColumnID fails.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Define a logical stable ColumnID, owning TableID and pinned type/nullability/default descriptor, not columnar storage byte layout. Renaming column c1 changes its display binding without making it c2; dropping c1 and creating c2 with the same name must instead invalidate a prepared binding to c1. Logical column order or a storage ordinal cannot stand in for role identity.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-004](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-004).

Separate nullable column state from a field missing in the pre-materialized request. Only a descriptor with an admitted default can fill omission; mappings use stable ID, not projected ordinal. Under the first local relational profile, swap selected output columns and prove validation still associates their independent type/default descriptors correctly.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ReadColumnCell takes pinned relation descriptor, validated row and stable FieldID. Check exact schema and authorized field binding before obtaining physical ordinal, then preserve explicit Null as typed cell and fail missing required/full-row slot. Fixture a presentation rename preserving FieldID gives the same logical field, whereas same display spelling mapped to another ID does not authorize the original row ordinal.

## Paired interface R090 · A11

[Integration rule A11](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a11) · [Counterpart](../../../../crates/samueldb-model/src/relational/table.contract.md).

A11 ← crates/samueldb-model/src/relational/table.contract.md. ExtractBoundColumn requires checked row descriptor and scoped stable FieldID from the same pinned table generation, then obtains ordinal and emits exact typed cell. Fixture old ordinal cannot be reused after reorder/drop-and-recreate; simply observing the same spelling or cell type does not justify new binding. Missing required/full-row slot fails instead of fabricating Null.

## Implementation acceptance R096-MODEL-08

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

At descriptor generation 4, ordinal map [amount ID9, memo ID2] yields memo from field ID2. Generation 5 reorders to [ID2,ID9]; an old ordinal extracted under g4 cannot be reused against g5 even when both values are Text. Verify matched binding returns its exact field and stale binding fails before exposing any field; neither path modifies source row or consumes its retained charge.

## End-to-end schedule R101-N04-2

[Implementation schedule N04](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n04) · [Step 1](../../../../crates/samueldb-model/src/relational/table.contract.md#end-to-end-schedule-r101-n04-1) · [Step 3](../../../../crates/samueldb-model/src/relational/constraint.contract.md#end-to-end-schedule-r101-n04-3). Documentary acceptance only; not executed.

N04 role 2/3 · In the constraint-qualified profile, resolve ID9 under same T@g4 and admit explicit Null as nullable; return the typed cell rather than using declaration display order or synthesizing omission. Generation g5 reordering or a cell from another field fails before CHECK using old ordinal. Release private assembly and do not return hidden peer columns.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-N04 record T@g4 stable FieldID9, independently issued descriptor ordinal mapping and explicit typed Null from a complete checked row. Supply g5 from reordered descriptor with same display spelling and insist on refusal before using old ordinal or reading unauthorized neighbor. Physical slot equality or materializing omitted cells as Null cannot qualify stable field resolution.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require authorized immutable table descriptor, stable FieldID/version and pinned row classification; derive ordinal from that descriptor only after identity/permission checks. Hand exact typed cell/nullability state to projection or row checker, not an update or schema binding. Missing full-row slot is invalid in first profiles; absence of descriptor/field qualification prevents position-based guessing.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Within a pinned descriptor, authorized nullable field returns explicit Null or typed value; a missing required/full-row slot is invalid shape, and a denied field is not Missing. Stale descriptor ordinals fail without reading a same-position successor column. Drop private projection and retry with exact scoped descriptor/row basis; no defaults, coercion or hidden neighbor disclosures can satisfy the original operation.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/06-catalog-schema-and-constraints.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind a logical FieldID from exact scoped descriptor before extracting ordinal value, preserving the field's declared type and nullability. A projection-based column rename/alias does not let caller use storage ordinal to address same-typed neighbor after reorder. For G1-V/D1C checked full rows, absent nullable slot is invalid and explicit typed Null stays distinct; schema-qualified defaults require separately admitted profile.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified synthetic D1C row projection: recovered authorized TableID, descriptor edition/stable FieldID and typed ordinal establish admitted projection. Wrong/stale descriptor or valid empty/Null confusion blocks release rather than substituting by name. Exit after typed full-row reopen and scoped projection controls under [71 d1c catalog records](../../../../docs/implementation/71-d1c-catalog-records.md) and [73 d1c rows keys and reads](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md); no ALTER, default-materialization or SQL capability inferred.

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Types/schema/catalog supply exact field identity, immutable descriptor/order and required nullable semantics. Model may map checked logical row cell to a scoped projection, not decode physical row bytes directly via encoding/storage or assign write permission. If row/descriptor generations disagree or field is denied, withhold projection and never infer equivalent ordinal, default or hidden content.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-FIELD-ORDER: authorized descriptor g1 fields [ID8 Text, ID2 Integer] gives ID2 at ordinal one; g2 reverses order. Independently compare known values and correct per-generation positions. A g1 column handle used with g2 row refuses rather than giving ID8 or hidden neighbor, and returns no provisional value; retain descriptor generations and observed cell identities.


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
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L95: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-884B9052E9D0D5C90000-813FFB0E44 | 12 | requirement_group |
| REQ-884B9052E9D0D5C90000-6D2BA34116 | 17 | requirement_group |
| TEST-884B9052E9D0D5C90000-A2E94225D0 | 22 | evidence_group |
| TEST-884B9052E9D0D5C90000-1559B87472 | 61 | evidence_group |
| TEST-884B9052E9D0D5C90000-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: ReadColumnCell takes pinned relation descriptor, validated row and stable FieldID. Check exact schema and authorized field binding before obtaining physical ordinal, then preserve explicit Null as typed cell and fail missing required/full-row slot. Fixture a presentation rename preserving FieldID gives the same logical field, whereas same display spelling mapped to another ID does not authorize the original row ordinal. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Resolve ColumnID, type/layout-independent semantics, nullability and default under the admitted catalog revision.; existing IDs REQ-884B9052E9D0D5C90000-813FFB0E44, REQ-884B9052E9D0D5C90000-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Types/schema/catalog supply exact field identity, immutable descriptor/order and required nullable semantics. Model may map checked logical row cell to a scoped projection, not decode physical row bytes directly via encoding/storage or assign write permission. If row/descriptor generations disagree or field is denied, withhold projection and never infer equivalent ordinal, default or hidden content.; existing IDs TEST-884B9052E9D0D5C90000-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: Within a pinned descriptor, authorized nullable field returns explicit Null or typed value; a missing required/full-row slot is invalid shape, and a denied field is not Missing. Stale descriptor ordinals fail without reading a same-position successor column. Drop private projection and retry with exact scoped descriptor/row basis; no defaults, coercion or hidden neighbor disclosures can satisfy the original operation. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: V134-FIELD-ORDER: authorized descriptor g1 fields [ID8 Text, ID2 Integer] gives ID2 at ordinal one; g2 reverses order. Independently compare known values and correct per-generation positions. A g1 column handle used with g2 row refuses rather than giving ID8 or hidden neighbor, and returns no provisional value; retain descriptor generations and observed cell identities.; existing IDs TEST-884B9052E9D0D5C90000-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-884B9052E9D0D5C90000-813FFB0E44, REQ-884B9052E9D0D5C90000-6D2BA34116 and existing verification identifiers TEST-884B9052E9D0D5C90000-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned field identity, descriptor and typed cell → qualified field/value evidence. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [table.contract.md](table.contract.md).

### Normative behaviour and paired acceptance

**REQ-884B9052E9D0D5C90000-R153-01.** MUST distinguish explicit NULL, missing and typed value under admitted schema

**TEST-884B9052E9D0D5C90000-R153-01 (NotRun; verifies REQ-884B9052E9D0D5C90000-R153-01).** Required nullable field c7: no field refuses, explicit NULL permitted, Text when Integer expected refuses. (NotRun).

**REQ-884B9052E9D0D5C90000-R153-02.** MUST preserve field ID/order and generation independent of names

**TEST-884B9052E9D0D5C90000-R153-02 (NotRun; verifies REQ-884B9052E9D0D5C90000-R153-02).** Two fields have swapped display names across epochs, binding by old FieldID retains old semantics; same label new ID cannot substitute. (NotRun).

### Applicability and remaining decisions

G1-V/D1C and qualified evolution. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish pinned field identity, descriptor and typed cell under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### G1-V relational column role
For the selected first-profile immutable relation schema, ColumnID in this model seam denotes the typed relational use of the catalog-issued nonzero 16-octet FieldID within its exact parent ObjectID and qualified pinned descriptor. It is not another allocated ID, an alias to unrelated raw bytes or a numeric ordinal. The checked ordinal is obtained from the owner-supplied frozen layout, and scope/incarnation and current read authority remain checked before any cell access. An omitted nullable field does not become Null, and default metadata cannot supply missing data in this profile. Separate ColumnID schemes, evolution and provider placement remain independently qualified. Existing schema/field R156 and types/record R157 scope, row order and nullable controls are required evidence; no new redundant fixture.

Controlling design references: [field.contract.md](../../../samueldb-schema/src/field.contract.md) · [schema.contract.md](../../../samueldb-schema/src/schema.contract.md) · [record.contract.md](../../../samueldb-types/src/record.contract.md) · [table.contract.md](table.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](../../../samueldb-query/src/execution/aggregation.contract.md) · [field.contract.md](../../../samueldb-schema/src/field.contract.md) · [logical_plan.contract.md](../../../samueldb-query/src/logical_plan.contract.md).

**REQ-884B9052E9D0D5C90000-R171-01.** MUST preserve exact measured-field column identity and typed count/sum output descriptors as separate roles; output ordinals are derived only from declared measure list and not source FieldID bytes or display-name equality.

**TEST-884B9052E9D0D5C90000-R171-01 (NotRun; verifies REQ-884B9052E9D0D5C90000-R171-01).** NotRun: COUNT(x) and SUM(x) refer to the same source FieldID but two explicit output roles; reverse declaration order and verify both shapes retain their correct type/nullability in the requested order.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](../../../samueldb-query/src/execution/aggregation.contract.md) · [field.contract.md](../../../samueldb-schema/src/field.contract.md) · [logical_plan.contract.md](../../../samueldb-query/src/logical_plan.contract.md).

**REQ-884B9052E9D0D5C90000-R172-01.** MUST resolve a qualified group column through exact parent and frozen field identity then keep synthetic result ordinals disjoint from catalog fields and other role occurrences. Same field may participate both as group key and authorized measure without coalescing roles.

**TEST-884B9052E9D0D5C90000-R172-01 (NotRun; verifies REQ-884B9052E9D0D5C90000-R172-01).** NotRun: Group on x and request SUM(x) twice. Key is first and both SUM slots remain distinct, nullable Integer and separately budgeted; their synthetic ordinals grant no access to source fields.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
