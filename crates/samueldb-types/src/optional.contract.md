---
document_id: "SDB-DOC-D53DEBEFEBCC436A26D9"
title: "Rust contract: crates/samueldb-types/src/optional.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/optional.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/optional.contract.md"
implementation_path: "crates/samueldb-types/src/optional.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D53DEBEFEBCC436A26D9-813FFB0E44","REQ-D53DEBEFEBCC436A26D9-6D2BA34116","REQ-D53DEBEFEBCC436A26D9-R148-01","REQ-D53DEBEFEBCC436A26D9-R148-02"]
test_ids: ["TEST-D53DEBEFEBCC436A26D9-A2E94225D0","TEST-D53DEBEFEBCC436A26D9-045C4D0ACB","TEST-D53DEBEFEBCC436A26D9-FCECD3959D","TEST-D53DEBEFEBCC436A26D9-R148-01","TEST-D53DEBEFEBCC436A26D9-R148-02"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "2cc1f8ca65be3ce6bef9fb088475154659d453bfb6550688fff3e05ec9d25c37"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3b006b802ea6544760fba9a1396a720288ccb8c9376acc6bf8f6c8337fcae1cb"
paired_requirement_tests: [{"requirement":"REQ-D53DEBEFEBCC436A26D9-R148-01","test":"TEST-D53DEBEFEBCC436A26D9-R148-01","status":"NotRun"},{"requirement":"REQ-D53DEBEFEBCC436A26D9-R148-02","test":"TEST-D53DEBEFEBCC436A26D9-R148-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-types/src/optional.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/optional.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Field declaration and presence token yield Missing, Null or Present typed value as permitted by the schema.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use structural absence for Missing, a supported Null value for explicit null, and validate any Present payload against field type.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Missing required or Null in a nonnullable field fails validation rather than creating default zero or a tombstone.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A missing optional field and an explicit allowed Null survive import separately and do not become identical records.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Model Missing as absent slot and Null as an explicit admitted tagged value; enforce policy independently from what an enclosing operation does with these states. In G1-V descriptor-bound full rows a missing nullable slot is invalid; in qualified document profiles, Missing can survive lookup without synthesizing Null. Fixture: deleting an optional document key and setting it to Null have different read outcomes and neither operation gains defaults from the type module.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-016](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-016), [M11-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-008).

Treat Missing as absence in the enclosing structure, explicit Null as CV1 tag 00 with zero payload, and Present as a qualified typed value. In a descriptor-bound full row, omitted nullable slots remain invalid even though explicit Null qualifies. A nonempty Null payload and a missing required slot must never normalize into a valid slot.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CheckCellPresence takes destination descriptor/nullability and row/standalone slot kind; return admitted ExplicitNull or checked Present scalar, or a typed refusal without inventing omission defaults. D1C full row permits Null only at a nullable field; inline typed KV and keys never admit it. Fixture two CV1 bytes 00 00 pass a nullable row field but fail KV and cannot fill an omitted row field.

## Paired interface R089 · N04

[Integration rule N04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n04) · [Counterpart](../../../crates/samueldb-model/src/document/path.contract.md).

N04 → crates/samueldb-model/src/document/path.contract.md. CellPresence reports authorized Missing, explicit typed Null or Present only in the logical context that permits it; Missing is no wire value, and a non-nullable explicit Null is invalid. Fixture a nullable parent cell is Null and remains a tagged value; it does not create a present terminal child or a new CV1 tag.

## Implementation acceptance R094-MODEL-21

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

In D1C nullable Decimal row position, 00 00 means explicit Null; canonical Integer zero 03 01 00 is wrong type, and omitted field is wrong shape even though it has zero input bytes. Confirm exact state classification before overlay or output publication; no failure produces default Decimal(0) or a tombstone.

## End-to-end schedule R100-N04-3

[Implementation schedule N04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n04) · [Step 1](../../../crates/samueldb-model/src/document/mod.contract.md#end-to-end-schedule-r100-n04-1) · [Step 2](../../../crates/samueldb-model/src/document/document.contract.md#end-to-end-schedule-r100-n04-2). Documentary acceptance only; not executed.

N04 role 3/3 · Project admitted n as explicit typed Null and p as authorised Missing, never encoding Missing as CV1 Null or SDK generic default. In a separate current snapshot n=Text("") must remain Present(empty), not either earlier state. If final authorization fails, discard entire pending projection and release private view buffers; no write or evidence of forbidden member existence.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-N04 capture immutable descriptor, scope and explicit state tags: n=Null, omitted p=Missing, subsequent authorized n=Present(Text empty) at another snapshot. Use independently enumerated projections as oracle and forbid merging state into one null/empty sentinel. If final authorization changes, require zero released projection values and closing private view/lookup grant; even one stale component blocks readiness.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Obtain field/slot role, type/nullability from the pinned descriptor and caller-provided typed presence evidence. Decide absent versus explicit Null versus admitted value before projecting to model/caller; no hidden decoder or default source belongs here. G1-V/D1C full rows require every slot and D1C KV rejects Null; a nullable descriptor alone cannot authorize missing-field materialization or schema fallback.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For a descriptor-admitted nullable field, explicit Null may qualify while Missing full-row slot refuses in G1-V/D1C; Missing in a separately qualified document projection remains a distinct outcome. Do not turn denied field reads into Missing or transfer a candidate full row with the slot omitted. Release private assembly on rejection; retry must use a complete authorized field set rather than inventing Null or default.

## Master clause reconciliation R118 M08-016

[Pinned master clause M08-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L303-L303) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m08-016). Reviewed-partial; design only, runtime NotRun.

Use two distinct presence authorities: descriptor nullability admits an explicit typed Null token, while an enclosing operation decides whether omitting a slot is legal. A nullable field in G1-V/D1C full-row write must still be supplied and cannot be inferred from missing input; a qualified document path through a legitimately absent optional parent may return Missing. Binder denies forbidden inference before exposing either state and strict CV1 00 cannot represent Missing.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required for explicitly nullable complete-row fields. A qualified Null slot differs from absence and cannot fill an omitted field; reject missing/invalid full row and keep later document/path Missing semantics out of first scope. Exit after checked complete-row Null/omission and nonnullable-refusal controls prove no unadmitted default or partial overlay, under [g1v embedded api and snapshots](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) and [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Types uses the checked descriptor and core scope/registry identity evidence to distinguish legal Null, admitted structural absence and present typed value. It does not depend on encoding to assign an absent-state tag, or on model/schema to synthesize defaults on demand. Caller declares actual slot role; missing nullable field in a full-row path or unknown qualified presence policy blocks typed transfer rather than filling Null.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-PRESENCE: descriptor [Integer key, nullable Rational] accepts explicit Null in second slot. Independently check omitted second slot is InvalidValue or declared shape refusal, not Null/default, and standalone value role forbidding Null rejects normalized 00 00 despite canonical framing. Evidence includes zero changed overlay and no private candidate ownership after omitted-cell refusal.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-010 · OptionalValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-010)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R112 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D53DEBEFEBCC436A26D9-813FFB0E44 | 12 | requirement_group |
| REQ-D53DEBEFEBCC436A26D9-6D2BA34116 | 17 | requirement_group |
| TEST-D53DEBEFEBCC436A26D9-A2E94225D0 | 22 | evidence_group |
| TEST-D53DEBEFEBCC436A26D9-045C4D0ACB | 61 | evidence_group |
| TEST-D53DEBEFEBCC436A26D9-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume pinned descriptor with field position/presence policy, explicit Null token or typed payload; produce distinguished structural Missing, explicit Null or present exact value iff permitted. Caller provides role and scope.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [record.contract.md](record.contract.md) · [validation.contract.md](validation.contract.md) · [value.contract.md](value.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

### Normative behaviour and paired verification

**REQ-D53DEBEFEBCC436A26D9-R148-01.** MUST distinguish schema-allowed structural absence from explicit Null and present values. A nullable G1-V full-row slot cannot be missing; standalone KV value and key cannot be Null; never infer default value or tombstone.

**TEST-D53DEBEFEBCC436A26D9-R148-01 (NotRun; verifies REQ-D53DEBEFEBCC436A26D9-R148-01).** G1-V relation descriptor [Text primary, nullable Boolean]: full row [Text(x),Null] accepted; omission of second cell rejected; Boolean(false) stays present. Same explicit Null as standalone KV refuses even though canonical Null carrier exists.

**REQ-D53DEBEFEBCC436A26D9-R148-02.** MUST reject Null in nonnullable field and wrong present descriptor before candidate transfer. Delete intent and NotFound are operation-layer states, not values; retry or error must not construct Null for a missing stage.

**TEST-D53DEBEFEBCC436A26D9-R148-02 (NotRun; verifies REQ-D53DEBEFEBCC436A26D9-R148-02).** Validate full row [Integer(1),Null] with nonnullable Integer second field; refusal leaves visible row and original candidate generation unchanged. Separately present Integer(0) succeeds and Delete absent key yields owner NotFound, not a typed Null.

### Applicability and open decisions

General nested optionals only under explicitly qualified descriptor policies. Encoding owns wire identity; catalog/schema owns defaults, MVCC owns tombstones.

**Open before D4:** Exact Rust presence interface and negative full-row integration evidence under G1-V remain open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
