---
document_id: "SDB-DOC-A7C22A19467CCAF8C956"
title: "Rust contract: crates/samueldb-types/src/record.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 161
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/record.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/record.contract.md"
implementation_path: "crates/samueldb-types/src/record.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A7C22A19467CCAF8C956-813FFB0E44","REQ-A7C22A19467CCAF8C956-6D2BA34116","REQ-A7C22A19467CCAF8C956-R148-01","REQ-A7C22A19467CCAF8C956-R148-02","REQ-A7C22A19467CCAF8C956-R157-01","REQ-A7C22A19467CCAF8C956-R158-01","REQ-A7C22A19467CCAF8C956-R161-01"]
test_ids: ["TEST-A7C22A19467CCAF8C956-A2E94225D0","TEST-A7C22A19467CCAF8C956-1865E8E7DD","TEST-A7C22A19467CCAF8C956-7D0995E982","TEST-A7C22A19467CCAF8C956-R148-01","TEST-A7C22A19467CCAF8C956-R148-02","TEST-A7C22A19467CCAF8C956-R157-01","TEST-A7C22A19467CCAF8C956-R158-01","TEST-A7C22A19467CCAF8C956-R161-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "0c67134bf1b692ce47edac987612d0b0d58f5689d0a4fa6fb13cd8ba0a4d64e1"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae1a2cf556109ceb8b2e6fef6f75731a55241d52db2bdc648b62008686967d24"
paired_requirement_tests: [{"requirement":"REQ-A7C22A19467CCAF8C956-R148-01","test":"TEST-A7C22A19467CCAF8C956-R148-01","status":"NotRun"},{"requirement":"REQ-A7C22A19467CCAF8C956-R148-02","test":"TEST-A7C22A19467CCAF8C956-R148-02","status":"NotRun"},{"requirement":"REQ-A7C22A19467CCAF8C956-R157-01","test":"TEST-A7C22A19467CCAF8C956-R157-01","status":"NotRun"},{"requirement":"REQ-A7C22A19467CCAF8C956-R158-01","test":"TEST-A7C22A19467CCAF8C956-R158-01","status":"NotRun"},{"requirement":"REQ-A7C22A19467CCAF8C956-R161-01","test":"TEST-A7C22A19467CCAF8C956-R161-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-types/src/record.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/record.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Catalog field identities, field descriptors and scoped values yield a version-bound typed record.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate required field existence and types by stable field ID, preserving allowed optional absence rather than inventing default values.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Duplicate field IDs, prohibited Null or incompatible schema epoch cannot create a partially valid record.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A field display rename preserving ID leaves intended mapping stable, yet a duplicate instance of that field ID rejects.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V checked full-row constructor (R060)

Conceptual `ValidateFullRow(DescriptorSnapshot, TypedCellsByFieldID, Grant) → ValidatedRow | ShapeError`. Read exact field identity/version; enforce one typed cell per stable field ID, from the declared complete field set. Insert no defaults, and missing nullable is still invalid: caller must explicitly pass typed Null where allowed. Reorder admitted cells into descriptor order for canonical encoding. Output opaque owned row bound to descriptor and scope, not a new authorization. Reject reuse under another descriptor; no coercion or recovery of presentation scale from value bytes. Tests: reversed fields encode identically; repeated ID, dropped nullable field and Integer supplied to Decimal are distinguishable typed failures without advancing overlay.

## Typed values, shape and ownership (R081)

Build an exact record against one immutable descriptor and stable FieldID mapping. In G1-V full-row decoding, use descriptor ordinals to associate IDs because sequence bytes carry no field identity; keep descriptor generation with the result. Fixture: old descriptor [A,B] and new descriptor [B,A] contain the same types; an already validated old row must not be reinterpreted as new by reusing raw position order, despite objectively valid CV1 bytes.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-022](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-022), [M11-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-005).

On construction detect duplicate stable field IDs before projecting into descriptor order in G1-V; semantic schema revision and physical encoded ordinals are not interchangeable. Test reversed input mapping gives identical qualified bytes while two values for the same FieldID reject without partial record. Compatibility across reorderings requires the versioned descriptor mapping, not row bytes alone.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BuildFullRow takes pinned field set/order and caller entries keyed by FieldID. Admit exactly one value for every field, validate exact central descriptor and explicit nullable Null policy, then materialize in descriptor order under owned result grant. Fixture authorized inputs for fields 9 then 3 normalize to declared [3,9] order; duplicate 3, wrong type for 9 or omission of nullable 9 returns no row.

## Paired interface R089 · N03

[Integration rule N03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n03) · [Counterpart](../../../crates/samueldb-encoding/src/composite_encoding.contract.md).

N03 → crates/samueldb-encoding/src/composite_encoding.contract.md. OrderFullRow(pinnedDescriptor,currentGrant,cellsByFieldID) detects missing/duplicate IDs and exact types against one descriptor, then emits descriptor ordinals retained with its generation. Fixture field IDs [9,3] in the descriptor are encoded in that declared order even when inputs arrive [3,9]; sorting by numeric ID is not a replacement.

## Implementation acceptance R094-MODEL-19

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

For known descriptor field order [17,2,8] and scoped output grant, caller entries for [8,17,2] reconstruct [17,2,8] independent of ID spelling or input order. Repeated 17 with identical content still fails; missing 8 is not repaired based on nullable/display metadata in G1-V/D1C. Retain charge for exactly one checked row and leave original overlay unchanged on refusal.

## End-to-end schedule R098-N02-1

[Implementation schedule N02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n02) · [Step 2](../../../crates/samueldb-encoding/src/composite_encoding.contract.md#end-to-end-schedule-r098-n02-2) · [Step 3](../../../crates/samueldb-model/src/relational/row.contract.md#end-to-end-schedule-r098-n02-3). Documentary acceptance only; not executed.

N02 role 1/3 · Freeze D1C N02 descriptor generation g with field order [ID9 Text key, ID3 nullable Decimal]. Input (ID3 explicit Null, ID9 Text("a")) validates and reorders to [9,3] under g; omission of ID3 fails even though it is nullable. Return one qualified full row under owned grant or no row; never infer key identity from reordered caller list.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record the pinned R098-N02 descriptor field sequence [9,3], supplied order [3,9] and observed validated output order [9,3] with Text("a") and typed Null. Compare using an independent ID-to-ordinal fixture mapping; missing nullable ID3 or duplicate ID9, even with identical value, must leave no owned full row and no changed overlay. Success against a different descriptor generation cannot substitute.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume the frozen descriptor FieldID order and checked scoped cells from the owning model operation. Require complete unique matches and nullable-position rules before assembling a private immutable row in descriptor order; then hand typed row to the caller/qualified encoder without reaching into encoding or storage. G1-V/D1C default omission repair is out of cut; a missing, duplicate, wrong-type or stale scoped field blocks row construction.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A complete descriptor-bound row may contain explicit nullable Null, but omission, duplicate FieldID or present value from wrong descriptor generation blocks complete row validation under G1-V/D1C. Discard all candidate cells/assembly on failed check and leave writer overlay intact. Retry from the current authorized descriptor and complete input, not default filling or shuffling old physical positions.

## Master clause reconciliation R117 M11-005

[Pinned master clause M11-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L583-L583) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m11-005). Reviewed-partial; design only, runtime NotRun.

Root field representation in a pinned descriptor's declared order, not the numeric sort of FieldIDs or input map order. For descriptor [9,3] the same-typed row values cannot travel as [3,9] solely because both sequence frames decode. An exact adaptation verifies old-to-new stable FieldID mapping under both descriptor versions before constructing a new row; descriptor-bound G1-V/D1C no longer resolve by display name or by reused ordinal after schema change.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: full-row construction from the pinned declared field set/order is the basis for typed overlay writes. Missing nullable slot is invalid just like duplicate or wrong domain, and returned record is not authority. Keep first write unavailable until exact complete-row fixture and scope/cleanup failure controls qualify; no defaults/implicit retyping. See [g1v embedded api and snapshots](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) and [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Types consumes a qualified immutable descriptor and authorized FieldID-to-cell data delivered by the caller; it owns exact row-shape/value checks, while model/schema/catalog own layout binding at their layers and encoding owns byte ordinals. No direct types→schema/catalog/encoding edge. Descriptor mismatch or incomplete full-row shape withholds logical row ownership rather than calling catalog for a new version or decoding old positions as current fields.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-FIELDS: descriptor order [FieldID 8 Text key, FieldID 2 nullable Integer]; supply ID2 explicitly Null then ID8 Text("x") and verify validated order [8,2] from independently declared mapping. Same ID repeated, extra ID or altered same-shaped descriptor releases no complete row. Record scoped descriptor digest, expected full rows before/after stage and transferred/dropped buffer counts.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-023 · CurrencyAmountRecord](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-023)
- [TYPE-STR-008 · NamedTypedRecord](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-008)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L4: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R122 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A7C22A19467CCAF8C956-813FFB0E44 | 12 | requirement_group |
| REQ-A7C22A19467CCAF8C956-6D2BA34116 | 17 | requirement_group |
| TEST-A7C22A19467CCAF8C956-A2E94225D0 | 22 | evidence_group |
| TEST-A7C22A19467CCAF8C956-1865E8E7DD | 65 | evidence_group |
| TEST-A7C22A19467CCAF8C956-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume a qualified immutable record descriptor and version, caller-scoped FieldID/value inputs, and optional separate key proof. Return complete typed row in descriptor order or refusal; logical validation only, no catalog writes or key codec ownership.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [optional.contract.md](optional.contract.md) · [validation.contract.md](validation.contract.md) · [scalar.contract.md](scalar.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md).

### Normative behaviour and paired verification

**REQ-A7C22A19467CCAF8C956-R148-01.** MUST bind by stable FieldID and the exact descriptor version, reject duplicate, extra, missing or wrong-domain slots, and produce descriptor order, never input-order or sorted FieldID order. Rename under permitted migration does not redefine stored IDs.

**TEST-A7C22A19467CCAF8C956-R148-01 (NotRun; verifies REQ-A7C22A19467CCAF8C956-R148-01).** Use ordered fields [ID9 Integer primary, ID1 nullable Text, ID4 Boolean] and inputs [ID4 true, ID9 6, ID1 Null]. Result ordered [9,1,4]. Replace ID1 with duplicate ID9 or omit ID1: no complete row and no stage callback.

**REQ-A7C22A19467CCAF8C956-R148-02.** MUST validate independently supplied primary key against exact primary cell within declared key domain before transfer, leaving canonical frame identity to encoding. Wrong version/scope or zero/extra slot cannot stage even if all other values are valid.

**TEST-A7C22A19467CCAF8C956-R148-02 (NotRun; verifies REQ-A7C22A19467CCAF8C956-R148-02).** Row primary Text(aa), separate Text(z) rejects; separate Bytes([61,61]) rejects despite payload octets; same Text(aa) with authorized descriptor and exact primary field accepted. For mismatch preserve prior overlay and zero stage calls.

### Applicability and open decisions

G1-V fixed full rows and D1C typed descriptor logical rules apply only as named. Types does not own online schema migration, catalog mutation or row commit.

**Open before D4:** Public row construction interface, authoritative descriptor proof shape, scoped integration and complete CV1 byte validation remain separate evidence.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Actual G1-V-issued descriptor versus isolated mapping fixture (R157)
Preserve V131-FIELDS and REQ-A7C22A19467CCAF8C956-R148-01/02 and their test IDs as mapping/negative-control evidence. The arbitrary [8,2] or [9,1,4] field-ID orders demonstrate isolated checked binder order under supplied descriptor evidence, not actual first G1-V catalog creation. Under R156, an admitted G1-V relation issued by the catalog uses nonzero 16-octet FieldIDs 1,2,... in declaration order within its own issued ObjectID. For the actual volatile relation witness choose declaration order Text primary (ID1), nullable Integer (ID2) and caller-input order ID2 explicit Null, then ID1 Text(x). Types checks the authorized parent scope and exact frozen descriptor, produces ordered [Text(x),Null] and key identity Text(x) without using raw FieldID numeric value as ordinal or grant. Qualified binder still must handle generic mapping by exact immutable order rather than a sorted numeric-ID assumption; isolated arbitrary-order witnesses remain useful for that invariant and separately admitted D1C as governed, not for counterfeit G1-V descriptor creation. Zero, missing/duplicate, wrong parent, wrong type or wrong key refuses without stage transfer. Catalog creates actual identities, types only validates and orders.

Controlling design references: [object.contract.md](../../samueldb-catalog/src/object.contract.md) · [field.contract.md](../../samueldb-schema/src/field.contract.md) · [schema.contract.md](../../samueldb-schema/src/schema.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-A7C22A19467CCAF8C956-R157-01.** MUST distinguish actual catalog-issued G1-V descriptors from isolated arbitrary-order binder test metadata and validate complete row fields under exact issued parent and descriptor.

**TEST-A7C22A19467CCAF8C956-R157-01 (NotRun; verifies REQ-A7C22A19467CCAF8C956-R157-01).** NotRun: admit owner-created relation R with FieldID 1 Text nonnullable primary, 2 nullable Integer; input map supplies (2,Null) then (1,Text(x)). Ordered row bytes are 08050601780000 and separate key 060178. Present isolated [8,2] field mapping as claimed live G1-V creation output or substitute field reference 2 bound to a second relation with identical typed fields: reject authority/descriptor handoff before row staging. Within legitimate R, omit 2 or replace key with 070178: refuse, no partial overlay.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

The selected full-row carrier is an owned immutable checked Record with exact admitted owner-projected layout identity (scope/incarnation, logical parent ObjectID role and pinned descriptor/epoch witness) plus complete ordered ChargedBuffer<Vec<FieldValue>> entries using canonical scalar Value. Raw field/object [u8;16] payloads in inert projected layout describe roles, never issue live handles; existing catalog/model/schema owner supplies exact scoped descriptor witness through caller boundary. Types must not import Catalog/Schema or mint FieldID. Structural validator receives frozen ordered role/type/nullability entries and caller cells keyed by supplied scoped FieldID role. Match each exactly once using bounded checked reference search or privately reserved mapping; reject duplicate/extra/missing/foreign role before ownership transfer; assemble in declared descriptor order. Null is explicit admitted nullable field only, no omission default/general arbitrary sequence. Match separate typed key to exact primary cell; encoding independently checks full canonical frame identity. Result is complete typed shape, not permission, mutation or commit. Types owns the Vec backing and must preflight fallible allocation with original resource-owned RequestGrant/RetainedTicket via Core's narrow re-export; ChargedBuffer<Vec<FieldValue>> envelopes exact backing and ticket, not allocator. Move child Value and its existing ticket once, no duplicate charge, hidden allocating Clone, exposed mutable data or refund before disposal. Model retains original permit and owner descriptor evidence and routes stage through transaction.

Controlling design references: [value.contract.md](value.contract.md) · [optional.contract.md](optional.contract.md) · [validation.contract.md](validation.contract.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md) · [field.contract.md](../../samueldb-schema/src/field.contract.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md) · [row.contract.md](../../samueldb-model/src/relational/row.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-A7C22A19467CCAF8C956-R158-01.** MUST construct a complete immutable charge-owned Record only from exact caller-bound descriptor and unique scoped FieldID roles without granting independent authority.

**TEST-A7C22A19467CCAF8C956-R158-01 (NotRun; verifies REQ-A7C22A19467CCAF8C956-R158-01).** NotRun: admitted layout parent 2, fields 1=Text primary, 2 nullable Integer; supply explicit Null then Text("x"). Record ordered [1,2], one accounted result. Substitute parent 3 role 2 or fail final buffer reserve; no partial record or owner mutation, no independent duplicate ticket.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

A bound logical descriptor and field role remain the only record-typing inputs. Record construction may not clone children merely to check allocation proof; unchanged Field IDs remain per-object.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [value.contract.md](value.contract.md).

**REQ-A7C22A19467CCAF8C956-R161-01.** Record assembly MUST borrow descriptor and inspect declared fields before moving charge-owned values once; the allocation ledger is not accepted as row contents or evidence of a valid field descriptor.

**TEST-A7C22A19467CCAF8C956-R161-01 (NotRun; verifies REQ-A7C22A19467CCAF8C956-R161-01).** NotRun: Fail the final field type after the other values validate: original caller-held inputs remain owned, no published record or cloned retained children; metadata referring to the object cannot establish completeness.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
