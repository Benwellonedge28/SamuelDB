---
document_id: "SDB-DOC-DD98DFBC10D954118A98"
title: "Rust contract: crates/samueldb-schema/src/schema.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 164
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/schema.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/schema.contract.md"
implementation_path: "crates/samueldb-schema/src/schema.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DD98DFBC10D954118A98-813FFB0E44","REQ-DD98DFBC10D954118A98-6D2BA34116","REQ-DD98DFBC10D954118A98-R149-01","REQ-DD98DFBC10D954118A98-R149-02","REQ-DD98DFBC10D954118A98-R155-01","REQ-DD98DFBC10D954118A98-R156-01","REQ-DD98DFBC10D954118A98-R161-01","REQ-DD98DFBC10D954118A98-R164-01"]
test_ids: ["TEST-DD98DFBC10D954118A98-A2E94225D0","TEST-DD98DFBC10D954118A98-054E306228","TEST-DD98DFBC10D954118A98-FCECD3959D","TEST-DD98DFBC10D954118A98-R149-01","TEST-DD98DFBC10D954118A98-R149-02","TEST-DD98DFBC10D954118A98-R155-01","TEST-DD98DFBC10D954118A98-R156-01","TEST-DD98DFBC10D954118A98-R161-01","TEST-DD98DFBC10D954118A98-R164-01"]
referenced_requirement_ids: ["F14","F15","F36","P099"]
prior_document_sha256: "b7906e6e2542106600821c81cf7e0d220117d15214943c4b131e5eeb549601c6"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "381697936c3f2f65683758fc89cbdd5e3eee7fdc0e897445b03148b80dc14a83"
paired_requirement_tests: [{"requirement":"REQ-DD98DFBC10D954118A98-R149-01","test":"TEST-DD98DFBC10D954118A98-R149-01","status":"NotRun"},{"requirement":"REQ-DD98DFBC10D954118A98-R149-02","test":"TEST-DD98DFBC10D954118A98-R149-02","status":"NotRun"},{"requirement":"REQ-DD98DFBC10D954118A98-R155-01","test":"TEST-DD98DFBC10D954118A98-R155-01","status":"NotRun"},{"requirement":"REQ-DD98DFBC10D954118A98-R156-01","test":"TEST-DD98DFBC10D954118A98-R156-01","status":"NotRun"},{"requirement":"REQ-DD98DFBC10D954118A98-R161-01","test":"TEST-DD98DFBC10D954118A98-R161-01","status":"NotRun"},{"requirement":"REQ-DD98DFBC10D954118A98-R164-01","test":"TEST-DD98DFBC10D954118A98-R164-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-schema/src/schema.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/schema.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed fields, identity and catalog epoch → qualified descriptor/evolution or projected value

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Pinned catalog and schema compatibility (R080)

Reject duplicate FieldIDs, normalized name collisions and dangling constraint targets before publishing. Reordering presentation slots preserves FieldIDs; duplicates never collapse by ordinary map overwrite.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-122](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-122).

Validate canonical stable IDs, dependencies and descriptor-scoped type bindings before catalog publication. A valid record under an older revision cannot prove this descriptor or approve an implicit conversion. Test dangling target ID with syntactically valid constraint: no mutation plans or visible schema descriptor are emitted.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedObjectDescriptor; output immutable typed slot layout and key role. In the first typed relation profile check exactly one key, selected scalar types and ordered distinct fields before exposing layout. Unsupported features or invalid fields release private layout; never create schema generation as opportunistic repair. Fixture: supported nullable Decimal non-key passes; duplicate field ID refuses.

## Paired interface R093 · Q10

[Integration rule Q10](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q10) · [Counterpart](../../../crates/samueldb-schema/src/schema_id.contract.md).

Q10 consumer of schema_id. Bind descriptor lookup to exact authorized ID and catalog cut, then freeze ordered logical fields and constraint/type dependencies independently of presentation. Fixture: same spelling after drop/recreate is not old shape; wrong ID or cut refuses before slot binding.

## Implementation acceptance R096-QUERY-03

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C03 canonical row order. Qualified G1-V typed relation layout [key: Integer, optional label: Text] produces immutable exact field/ordinal map. Change only descriptor collection iteration order after publication in fixture view; binder must continue using frozen created order and reject inconsistent published layout, not trust map iteration. Verify parser convenience and disabled ALTER profile cannot mutate existing schema on this path.

## End-to-end schedule R101-Q02-3

[Implementation schedule Q02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q02) · [Step 1](../../../crates/samueldb-catalog/src/object_id.contract.md#end-to-end-schedule-r101-q02-1) · [Step 2](../../../crates/samueldb-catalog/src/object.contract.md#end-to-end-schedule-r101-q02-2). Documentary acceptance only; not executed.

Q02 role 3. Derive qualified immutable ordered row schema only from verified coherent descriptor and profile. Fixture typed row k=2,v=Null may use that layout; swapping roles/using old ID under changed epoch refuses before typed row construction. Keep schema attestation separate from successful object-create receipt and release provisional layout on mismatch; only normal transaction owner advances catalog.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Capture ordered logical role list, per-slot descriptors, pinned revision and successful qualified typed layout output. Independently map fixture k:Integer then v:Text nullable and compare exact presence/Null expectation without relying on container iteration order. Swapped roles, wrong schema cut or an inferred default for omitted full-row data cannot pass; any normalization changing protected exact values blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build immutable ordered field/constraint/key layout from exact descriptor supplied under owning catalog cut, interpreting only semantics admitted by schema's type/core/error dependencies. Pass checked layout to typed binder or record validator; do not allocate catalog generation or inspect physical row order. Unsupported declared type/default/version or incompatible slot identity refuses before opening data instead of guessing from stored bytes.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A valid pinned layout yields checked ordered slots and nonnullable qualified key role. Missing required type support, duplicate role or stale descriptor epoch refuses construction without selecting another schema by names, retaining prior valid descriptor. Release layout scratch; retry via qualified exact descriptor/key or explicit authorized rebind, never infer slot types from values or alter an immutable source to make it fit.

## Master clause reconciliation R120 M09-016

[Pinned master clause M09-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L377-L377) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-016). Reviewed-partial; design only, runtime NotRun.

Separate schema validation mode from shape mutability: dynamic document schemas relax declared-field checks only where admitted, and still enforce scoped bounded typed interpretation. Validated model descriptors carry ordered field/type/default semantics at the pinned cut. Switching declared mode is a catalog-owned change with independent compatibility proof, not opportunistic acceptance of an invalid record under a more permissive decoder.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required for the immutable local typed descriptor and ordered slot layout, using D1C logical schema subset without durable wire requirements. Require exact compatible Integer primary key/type role and unsupported-arity/shape controls before row binding. Until runtime closure, no general document/graph/migration or inferred defaults; do not use a broader adaptable schema provider to bypass immutable first-profile rules.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Validate immutable ordered descriptor roles using allowed types/core/error without importing concrete row provider or query parser to guess semantics. Schema defines shape but owning catalog publishes and transaction decides state use. A required revision/constraint capability absent or role ID ambiguity refuses prior to materialization; no shape inferred from provider's byte/column order.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Freeze local descriptor role map for k:Integer nonnull and d:Decimal nullable, then record exact ordered slot interpretation across public typed Put/Read using owner-provided pin. Independent ordered tuple checker distinguishes swapped fields, missing nullable slot, null key and correct explicit Null. Report typed accepted/refused and unchanged prior overlay for failures, plus schema ID/version. Wider schema evolution is an independently gated profile, not implied by shape parity.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-005

**Sparse decimal no type upgrade.**

- **Input and exact expected result:** G1-V exact Decimal field accepts admitted Decimal coefficient 123 and exponent E=10^45 as a typed sparse value without expanding its zeros. Same coefficient and exponent in a required Integer key role cannot be silently materialized as Integer through a schema declaration
- **Scope, failure and reviewer evidence:** If representation/resource policy cannot admit exact canonical value, reject before row effect. Preserve original layout, exact typed pair and actual charged scratch/bytes; no hidden host exponent or decimal-to-key conversion.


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
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/schema.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DD98DFBC10D954118A98-813FFB0E44 | 12 | requirement_group |
| REQ-DD98DFBC10D954118A98-6D2BA34116 | 17 | requirement_group |
| TEST-DD98DFBC10D954118A98-A2E94225D0 | 22 | evidence_group |
| TEST-DD98DFBC10D954118A98-054E306228 | 61 | evidence_group |
| TEST-DD98DFBC10D954118A98-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Validate an owner-supplied immutable relation/KV descriptor under pinned schema ID, descriptor revision, catalog cut and qualified profile; return checked ordered field layout and primary/key role, never stage or publish catalog. Types supplies canonical type identity and comparator eligibility; Catalog owns object/name uniqueness and visible epoch; Transaction publishes.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [field.contract.md](field.contract.md) · [validation.contract.md](validation.contract.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [validation.contract.md](../../samueldb-catalog/src/validation.contract.md).

### Normative behaviour and paired verification

**REQ-DD98DFBC10D954118A98-R149-01.** MUST reject an immutable G1-V relation layout with duplicate field IDs/names, no fields, primary reference absent or duplicated, nullable primary key, or a key role outside Integer/Text/Bytes before returning a checked layout. Names are exact valid UTF-8 with no folding or silent shortening, and order is the descriptor order; display similarity does not alias identities.

**TEST-DD98DFBC10D954118A98-R149-01 (NotRun; verifies REQ-DD98DFBC10D954118A98-R149-01).** NotRun: build descriptor [FieldID 10 named id:Integer nonnullable, FieldID 11 named amount:Decimal nullable] with primary 10 at G1-V cut 1; expect ordered [10,11] and no publication. Change primary to 11 (nullable, Decimal), then duplicate 10 or the exact name id in second field; each refusal yields no layout or epoch effect. With separately valid distinct field IDs and names é versus e+combining acute, retain both exact names.

**REQ-DD98DFBC10D954118A98-R149-02.** MUST validate immutable KV key and value roles as exact admitted types, without treating Null as a type of standalone value or inferring a value type from a supplied row. Unsupported constraints, defaults or ALTER/DROP in G1-V/D1C are explicit refusal before handoff; new qualified descriptors in later profiles require separate evolution authority.

**TEST-DD98DFBC10D954118A98-R149-02 (NotRun; verifies REQ-DD98DFBC10D954118A98-R149-02).** NotRun: G1-V CreateKV spec key Bytes, value Rational yields checked roles; key Boolean or value descriptor Null refuses; attempt ALTER with same existing object ID to change value to Decimal refuses even though Decimal is admitted as another KV value type. Compare owner-supplied catalog generation and effect counters unchanged; accepted validation alone also leaves generation unchanged.

### Applicability and open decisions

No persistent descriptor framing, publication, read authorization, or data mutation; schema uses injected scope/cut evidence and type-owned predicates. D1C physical restoration remains a separately qualified catalog/encoding/transaction concern.

**Open before D4:** Exact Rust immutable layout representation, supported optional descriptor capabilities, compiled type registry, own scratch-resource cleanup evidence and end-to-end owner fixtures remain unverified.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

The G1-V immutable descriptor qualification referred to above covers all three admitted primary-key domains from 73, not only the Integer LV3 example. A Relation has one resolved nonnullable primary field of exactly Integer, Text or Bytes; a KV object has one of those declared key types and one of the six exact scalar value types. Decimal, Rational, Boolean and Null are not key domains. G1-V does not require D1C record framing or durability. Shape validation returns an immutable candidate only, with no epoch/frontier update until owner publication.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md).

**REQ-DD98DFBC10D954118A98-R155-01.** MUST qualify all admitted key domains under the same immutable schema rules, without implicit casts or optional capability activation.

**TEST-DD98DFBC10D954118A98-R155-01 (NotRun; verifies REQ-DD98DFBC10D954118A98-R155-01).** NotRun: validate three single-column G1-V relation descriptors with declared Integer, Text and Bytes primary roles; all produce candidate layouts without epoch changes. Replace each primary with Decimal/Boolean, or make Bytes nullable; reject.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

For G1-V the immutable schema layout is owner-projected from the pinned catalog descriptor (typed logical ObjectID, creation/catalog witness, ordered typed FieldIDs and exact primary FieldID). It neither allocates a second catalog object/field ID nor requires a new independently issued SchemaID merely to qualify this initial descriptor shape. The separate broader SchemaID and schema-version contracts remain separately applicable where their named capabilities require them; do not alias an ObjectID or FieldID into a SchemaID. A checked ordinal is derived from the frozen ordered list, never numeric FieldID bytes. The FieldID domain and allocation are defined in field/catalog object respectively; validate complete unique roles and scope without importing catalog or activating evolution. D1C logical descriptor layout remains unchanged.

Controlling design references: [field.contract.md](field.contract.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [schema_id.contract.md](schema_id.contract.md).

**REQ-DD98DFBC10D954118A98-R156-01.** MUST use the exact frozen field-role map for G1-V layout and avoid minting independent descriptor identity or reinterpreting logical IDs as array ordinals.

**TEST-DD98DFBC10D954118A98-R156-01 (NotRun; verifies REQ-DD98DFBC10D954118A98-R156-01).** NotRun: catalog candidate ordered [FieldID1 v nullable, FieldID2 k primary] yields ordinal map 1→0, 2→1 and primary ordinal 1; injecting same primary number in wrong role/domain, duplicate field or independently fabricated SchemaID cannot bind a new layout. No epoch change or independent allocation occurs in schema.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Synthetic D1C-ID1 mode 3 only. No profile activation, new dependency edge or independent receipt authority. Prior profiles unchanged.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [field.contract.md](field.contract.md).

**REQ-DD98DFBC10D954118A98-R161-01.** MUST derive ordered immutable layout from supplied typed declaration/parent identity and semantic rules through the established schema port, returning a checked private layout or typed refusal. Issue no second SchemaID or schema epoch, import no Catalog dependency, and acquire no reservation or durability through schema.

**TEST-DD98DFBC10D954118A98-R161-01 (NotRun; verifies REQ-DD98DFBC10D954118A98-R161-01).** NotRun: Two definitions with identical column display names but different parent ObjectID scopes each retain separate ordered maps. A foreign parent FieldID yields refusal without changing any global epoch or allocator.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. The descriptor validator MUST provide the exact schema ID and required field/type semantics pinned to the admitted relation; candidate does not deploy schema evolution or implicit coercion. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-DD98DFBC10D954118A98-R164-01.** The descriptor validator MUST provide the exact schema ID and required field/type semantics pinned to the admitted relation; candidate does not deploy schema evolution or implicit coercion.

**TEST-DD98DFBC10D954118A98-R164-01 (NotRun; verifies REQ-DD98DFBC10D954118A98-R164-01).** Request field F with a Float binding against pinned exact Integer metadata; reject before first row and produce no result.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
