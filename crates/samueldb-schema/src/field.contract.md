---
document_id: "SDB-DOC-4841F2A394E463AF2770"
title: "Rust contract: crates/samueldb-schema/src/field.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 172
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/field.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/field.contract.md"
implementation_path: "crates/samueldb-schema/src/field.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4841F2A394E463AF2770-813FFB0E44","REQ-4841F2A394E463AF2770-6D2BA34116","REQ-4841F2A394E463AF2770-R149-01","REQ-4841F2A394E463AF2770-R149-02","REQ-4841F2A394E463AF2770-R156-01","REQ-4841F2A394E463AF2770-R160-01","REQ-4841F2A394E463AF2770-R171-01","REQ-4841F2A394E463AF2770-R172-01"]
test_ids: ["TEST-4841F2A394E463AF2770-A2E94225D0","TEST-4841F2A394E463AF2770-E3641F06A0","TEST-4841F2A394E463AF2770-3C46EDE415","TEST-4841F2A394E463AF2770-R149-01","TEST-4841F2A394E463AF2770-R149-02","TEST-4841F2A394E463AF2770-R156-01","TEST-4841F2A394E463AF2770-R160-01","TEST-4841F2A394E463AF2770-R171-01","TEST-4841F2A394E463AF2770-R172-01"]
referenced_requirement_ids: ["F14","F15","F36"]
prior_document_sha256: "977d409395fa29b20599bac3fc56f9fd7880a11eb97751a0f412e27fde45a99f"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "eeb5c63002df69f0b84edcec7c6b637732f4a3500b314ef6350cd6c7ca66e4a4"
paired_requirement_tests: [{"requirement":"REQ-4841F2A394E463AF2770-R149-01","test":"TEST-4841F2A394E463AF2770-R149-01","status":"NotRun"},{"requirement":"REQ-4841F2A394E463AF2770-R149-02","test":"TEST-4841F2A394E463AF2770-R149-02","status":"NotRun"},{"requirement":"REQ-4841F2A394E463AF2770-R156-01","test":"TEST-4841F2A394E463AF2770-R156-01","status":"NotRun"},{"requirement":"REQ-4841F2A394E463AF2770-R160-01","test":"TEST-4841F2A394E463AF2770-R160-01","status":"NotRun"},{"requirement":"REQ-4841F2A394E463AF2770-R171-01","test":"TEST-4841F2A394E463AF2770-R171-01","status":"NotRun"},{"requirement":"REQ-4841F2A394E463AF2770-R172-01","test":"TEST-4841F2A394E463AF2770-R172-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-schema/src/field.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/field.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed field declaration and stable FieldID → versioned field metadata with type, nullability, default and display name.

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind defaults to the named type/context and keep omission distinct from an explicitly supplied NULL throughout validation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject unsupported defaults or unknown types before rows are staged, without replacing invalid values by default.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Omitting required amount with a verified constant default of 7 produces 7, while explicitly supplying NULL refuses the write.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Authorize each constant default under the descriptor at its introduction, and apply only to a qualifying omitted field. Explicit NULL, invalid type and omitted are distinct; do not default historical or document missing values outside their profiles.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input PinnedRelationLayout, ColumnID and TypedInputCell; output ordinal and qualified cell value. Resolve stable ID, check exact type/nullability, and reject omitted slot for first full-row G1-V/D1C. No default inference or implicit cast. Drop tentative cell on failure. Fixture: nullable Decimal accepts explicit Null; omitted cell fails even though the field permits Null.

## Paired interface R090 · C07

[Integration rule C07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c07) · [Counterpart](../../../crates/samueldb-query/src/parameter.contract.md).

C07 controlling descriptor producer for query/parameter. Provide exact immutable type/nullability/context per declared field to the shared binder; distinguish omission from explicitly typed NULL before any permitted default materialization. Field descriptors alone confer no policy grant. Fixture: nullable Decimal field admits a typed Null path; an absent required field or wrong parameter type is not equivalent.

## Implementation acceptance R094-QUERY-04

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A04 exact full-row slot. Bind a qualified local descriptor (id: Integer nonnull, price: Decimal nullable); submit row for id 2 with typed Null in price, then same row missing the price slot. First can stage and retain Null in canonical row evidence; second fails arity/presence before modifying existing overlay. Compare staged generation and held reservations before/after refused mutation.

## End-to-end schedule R099-Q02-2

[Implementation schedule Q02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q02) · [Step 1](../../../crates/samueldb-catalog/src/version.contract.md#end-to-end-schedule-r099-q02-1) · [Step 3](../../../crates/samueldb-catalog/src/transaction.contract.md#end-to-end-schedule-r099-q02-3). Documentary acceptance only; not executed.

Q02/2 canonical typed layout. Validate same proposed relation with ordered k:Integer nonnull, d:Decimal nullable under qualified initial descriptor rules. Candidate layout binds stable roles and original version; no default inference. Control make k nullable or duplicate FieldID: release tentative descriptor buffers and no create batch/receipt by schema stage. No ALTER or extra constraint gate activated.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Observe immutable layouts for k:Integer nonnull,d:Decimal nullable, ordered stable FieldIDs and qualified explicit Null versus omission before staging. Independent full-row reference permits typed Null d but not absent required slot or nullable primary key. Auto-filling omitted d, accepting duplicate field ID or issuing catalog mutation during field validation blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Use owning immutable schema and exact domain/type metadata to validate each stable field role, including explicit Null, omission and already qualified default semantics. Keep staged normalized cell private and return only checked field evidence to row/descriptor owner. Unsupported default or missing required full-row field fails before any effect; do not infer target type from serialized value or request a default via network/extension.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Explicit typed Null in a declared nullable qualified row slot passes presence and type validation; omitted required full-row slot or Null primary key does not. Discard invalid tentative cell without touching earlier valid staging, leaving durable disposition to transaction owner. Retry with complete exact values under still-qualified descriptor; never apply implicit default conversion to an omitted slot outside the selected profile.

## Master clause reconciliation R118 M09-004

[Pinned master clause M09-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L362-L362) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-004). Reviewed-partial; design only, runtime NotRun.

Retain logical stable ColumnID and immutable role/type/null/default revisions separate from presentation ordinal and physical placement. Under first full-row G1-V/D1C shape, supplied omitted fields cannot become typed Null or newer qualified default; a descriptor lookup returning current same-name field cannot satisfy pinned old ID. The field binder supplies shape/evidence only, never authoritative validation of mutated row after authority moved.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required for typed full-row materialization with explicit Nullable slots, ordered stable fields and zero implicit type fitting. Require LV3 wide 9007199254740993 key and exact normalized Decimal witness, plus explicit Null versus missing slot refusal. Retain typed Null only under approved nullable descriptor; absence is not default fill. Dynamic typing/evolved fields remain unsupported until separately qualified.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use authoritative immutable schema descriptor and exact qualified canonical type roles from existing schema dependencies; return only pure scoped validation or checked cell/default declaration. Row staging and persisted field evolution remain with transaction/catalog, not lookup of runtime defaults via network/extension from schema. Unsupported explicit null/default role or omission stops exact binding rather than requesting provider-dependent repair.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Start from approved nullable Decimal field role and immutable primary key binding; test input Value(Decimal 12.30), explicit Null, omitted and incorrectly supplied Integer 12. Independent typed oracle expects exact normalized 12.3 without stored presentation scale, accepted Null and refusals of invalid slots. Capture actual row-state/owner scope and zero effect for rejected input, not just formatter output or passing type name.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-003

**Typed full row null not omitted.**

- **Input and exact expected result:** G1-V descriptor k:Integer nonnull, d:Decimal nullable. Complete k=2^60+1,d=NULL qualifies allowed value, while supplied Decimal coefficient 1230 exponent −2 normalizes exactly to coefficient 123 exponent −1 (12.3). Omitted d is not explicit Null
- **Scope, failure and reviewer evidence:** Omitted required slot, typed Decimal substituted as key, or narrowing assumption refuses before staging. Record ordered field receipt, prior overlay unchanged and exact values independent of JSON numbers.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-009 · Primitive Nullable field qualifier](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-009)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/field.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L110: literal candidate | Review context |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4841F2A394E463AF2770-813FFB0E44 | 12 | requirement_group |
| REQ-4841F2A394E463AF2770-6D2BA34116 | 17 | requirement_group |
| TEST-4841F2A394E463AF2770-A2E94225D0 | 22 | evidence_group |
| TEST-4841F2A394E463AF2770-E3641F06A0 | 55 | evidence_group |
| TEST-4841F2A394E463AF2770-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Take a stable FieldID and field declaration from a pinned descriptor, supplied slot role and value/presence evidence; return immutable ordinal/type/nullability/default declaration and validated cell qualification. The types crate owns value normalization; the caller owns full-row staging and any supported default application.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [221-p053-restricted-sql-constraints-dml.md](../../../docs/implementation/221-p053-restricted-sql-constraints-dml.md) · [schema.contract.md](schema.contract.md) · [optional.contract.md](../../samueldb-types/src/optional.contract.md) · [record.contract.md](../../samueldb-types/src/record.contract.md).

### Normative behaviour and paired verification

**REQ-4841F2A394E463AF2770-R149-01.** MUST locate field by stable identity in the exact pinned object and descriptor revision, not display name or input index. For G1-V/D1C full rows require one explicitly supplied validated cell for each descriptor position and reject omission even where nullable; explicit Null only in a declared nullable non-key slot, with no default or implicit cross-type conversion.

**TEST-4841F2A394E463AF2770-R149-01 (NotRun; verifies REQ-4841F2A394E463AF2770-R149-01).** NotRun: descriptor order [ID 21 key Integer, ID 32 nullable Decimal] with row cells [Integer(8), Null] qualifies. Omit second cell, substitute Integer(0) for typed Decimal, supply Null key, then inject stale same-named ID 32 from unrelated object: all refuse; previous staged row unchanged. Decimal 0 stays distinct from explicit Null.

**REQ-4841F2A394E463AF2770-R149-02.** MUST record defaults only as qualified typed declarations, pinned introduction revision and allowed omission role. An optional later SQL/schema profile may apply an explicitly permitted constant to an omitted slot, but cannot replace explicit null or invalid typed input or interpret historical absence outside that profile. P053 and G1-V absent default inference remain unsupported.

**TEST-4841F2A394E463AF2770-R149-02 (NotRun; verifies REQ-4841F2A394E463AF2770-R149-02).** NotRun: in explicitly qualified later constant-default profile (not P053/G1-V/D1C), required Integer amount with checked constant 7 and admitted omission resolves 7; explicit Null, malformed input, wrong-domain Decimal(7), or unapproved function default refuses. Repeat omitted input against same layout in G1-V and P053: no implicit insertion, zero stage effects.

### Applicability and open decisions

Schema owns field declarations and local role validation, not canonical encoded bytes, catalog rename/ID assignment, or default execution with external providers. No production default profile assumed.

**Open before D4:** Exact immutable field handle/ordinal interface, qualified constant-default profile (if any), and owner-specific stage evidence require implementation review; no new symbolic IDs or name policy introduced.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### G1-V immutable FieldID and checked ordinal

FieldID is the noninterchangeable typed field role with exactly 16 nonzero payload octets; its structural value carrier has private fields and an exact checked byte constructor used for inert declarations/evidence, not a handle issuance or allocator operation. The same payload bytes may be present in different parents; identity includes exact parent catalog ObjectID and owner's admitted scope. FieldID ...01 is valid because the reserved value ...01 belongs exclusively to the ObjectID system-target domain, not field roles. Catalog issues FieldIDs in declaration order for the allocated parent as specified by the catalog object contract; schema's existing types/core/error interfaces consume the owner's frozen descriptor and scoped witness, validate duplicate/nonzero FieldID, type/nullability and primary reference, and derive an ordinal from that descriptor. They do not call catalog to allocate ID values; there is no new dependency edge, independent schema allocator or count-based reinterpretation.

A raw 16-byte FieldID value cannot resolve a cell; only a scoped checked field reference under the exact object and catalog cut can bind the immutable ordinal (e.g., the first field's numeric allocation value 1 is not a zero-based index or authority). Validate scope/incarnation and known descriptor first; malformed ID or duplicate role refuses before row staging. Cross-object equal field bytes have no authority to access the other object. No defaults/evolution in G1-V; D1C logical field validation and representation preserve existing semantics.

Controlling design references: [object.contract.md](../../samueldb-catalog/src/object.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [schema.contract.md](schema.contract.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-4841F2A394E463AF2770-R156-01.** MUST validate exact typed nonzero FieldID under its issued parent and coherent descriptor before using the ordered field slot; raw bytes, display names and numeric ordinal cannot mint authority.

**TEST-4841F2A394E463AF2770-R156-01 (NotRun; verifies REQ-4841F2A394E463AF2770-R156-01).** NotRun: two G1-V relations have FieldID 1 by per-parent allocator; in relation A bind valid scoped field reference to its declared ordinal 0. Present B reference with same bytes, or malformed zero FieldID under A, or raw numeric 1 as handle; refuse before cell read. A FieldID 1 remains valid and not reserved as system target.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-4841F2A394E463AF2770-R160-01.** MUST assign ordered mode 3 field identifiers privately from 1 within the proposed parent ObjectID and use existing opaque 16-byte typed representation, completing schema preflight before reservation. Do not add a persistent field allocator, treat field ID as authority, or apply the ObjectID-only reserve to field ...01.

**TEST-4841F2A394E463AF2770-R160-01 (NotRun; verifies REQ-4841F2A394E463AF2770-R160-01).** NotRun: Create two valid relations with field ...01 under distinct reserved parents; each resolves only in its parent. Reject a cross-parent field reference even though byte patterns agree.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [logical_plan.contract.md](../../samueldb-query/src/logical_plan.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-4841F2A394E463AF2770-R171-01.** MUST preserve declared source-field types and identity independently of output measure nullability. An Integer non-null input still yields nullable Integer SUM output in the empty admitted set; no result column mints a Catalog FieldID or schema epoch.

**TEST-4841F2A394E463AF2770-R171-01 (NotRun; verifies REQ-4841F2A394E463AF2770-R171-01).** NotRun: Aggregate a zero-row cut over non-null Integer field; project typed Integer Null under result descriptor while original stored field remains non-null and retains the same FieldID.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [logical_plan.contract.md](../../samueldb-query/src/logical_plan.contract.md).

**REQ-4841F2A394E463AF2770-R172-01.** MUST keep group key output descriptor and reducer synthetic positions separate from source field identity. Preserve group key’s exact Integer and source-declared nullability independently of observed keys, and preserve notified reducer output type/nullability for an empty result.

**TEST-4841F2A394E463AF2770-R172-01 (NotRun; verifies REQ-4841F2A394E463AF2770-R172-01).** NotRun: On a nullable Integer group column with only non-null observed keys, output still declares nullable Integer key; an empty source produces zero groups, not a fabricated Null-key row or changed descriptor.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
