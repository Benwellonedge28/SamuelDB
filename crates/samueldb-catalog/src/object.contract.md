---
document_id: "SDB-DOC-0D6C8024DD31BCA346BD"
title: "Rust contract: crates/samueldb-catalog/src/object.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/object.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/object.contract.md"
implementation_path: "crates/samueldb-catalog/src/object.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0D6C8024DD31BCA346BD-813FFB0E44","REQ-0D6C8024DD31BCA346BD-6D2BA34116","REQ-0D6C8024DD31BCA346BD-R149-01","REQ-0D6C8024DD31BCA346BD-R149-02","REQ-0D6C8024DD31BCA346BD-R156-01","REQ-0D6C8024DD31BCA346BD-R157-01","REQ-0D6C8024DD31BCA346BD-R160-01"]
test_ids: ["TEST-0D6C8024DD31BCA346BD-A2E94225D0","TEST-0D6C8024DD31BCA346BD-BD8C88C062","TEST-0D6C8024DD31BCA346BD-3C46EDE415","TEST-0D6C8024DD31BCA346BD-R149-01","TEST-0D6C8024DD31BCA346BD-R149-02","TEST-0D6C8024DD31BCA346BD-R156-01","TEST-0D6C8024DD31BCA346BD-R157-01","TEST-0D6C8024DD31BCA346BD-R160-01"]
referenced_requirement_ids: ["F14","F73"]
prior_document_sha256: "3c6d66ac5b21b177bacd060c17fa0551d97ceea9fa470d50a3be9746209fc602"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "100d21559feb13539909e85f0d8bdf926ed68b886a3f14942b67de13298bcfa4"
paired_requirement_tests: [{"requirement":"REQ-0D6C8024DD31BCA346BD-R149-01","test":"TEST-0D6C8024DD31BCA346BD-R149-01","status":"NotRun"},{"requirement":"REQ-0D6C8024DD31BCA346BD-R149-02","test":"TEST-0D6C8024DD31BCA346BD-R149-02","status":"NotRun"},{"requirement":"REQ-0D6C8024DD31BCA346BD-R156-01","test":"TEST-0D6C8024DD31BCA346BD-R156-01","status":"NotRun"},{"requirement":"REQ-0D6C8024DD31BCA346BD-R157-01","test":"TEST-0D6C8024DD31BCA346BD-R157-01","status":"NotRun"},{"requirement":"REQ-0D6C8024DD31BCA346BD-R160-01","test":"TEST-0D6C8024DD31BCA346BD-R160-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/object.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/object.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Stable ObjectID and pinned catalog epoch → typed object descriptor with field, index, comparator and policy references.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply metadata changes by replacing descriptor generation, never by recycling identity or confusing logical IDs with provider paths.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject stale or incompatible descriptor generations and avoid accessing unqualified storage metadata.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rename a table while a reader holds epoch 8 and verify identical ObjectID and field IDs with distinct old and new display names.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Keep immutable predecessors and successors addressable by exact eligible cut, logical ID and semantic dependencies. An import reassigning IDs needs qualified identity translation; a reused provider path does not establish continuity.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input PinnedCatalogScope and ProposedDescriptor; output FrozenTypedDescriptor for current CreateRelation or CreateKV. Check tenant and qualified kind, ordered shape, exact field IDs/names, type and primary key before encoding the candidate; pass only authority-owned descriptor to staging. Failure discards frozen bytes, leaves catalog unchanged. Fixture: one non-null Integer key succeeds; nullable primary key refuses.

## Paired interface R089 · Q04

[Integration rule Q04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q04) · [Counterpart](../../../crates/samueldb-schema/src/validation.contract.md).

Q04 · Producer for schema validation. Return a frozen authorized descriptor identified by stable object and ordered field IDs plus catalog epoch. Release provisional lookup if scope or descriptor identity mismatches. Do not imply row validity at descriptor admission. Fixture: accepted Relation(id: Integer nonnull,value: Decimal nullable) descriptor supplies role order; swapped row values cannot be accepted at this step.

## Implementation acceptance R096-QUERY-01

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C01 immutable role order. At qualified synthetic D1C create relation R with ordered fields (k Integer not null,amount Rational nullable). Accept exactly that typed layout, capture descriptor role/body digest and published epoch only after known commit. Control flip only k nullable or replace stable role with duplicate FieldID before freeze; refuse without a descriptor, new epoch or provider effect. Both requests remain under the same synthetic writer grant.

## End-to-end schedule R101-Q02-2

[Implementation schedule Q02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q02) · [Step 1](../../../crates/samueldb-catalog/src/object_id.contract.md#end-to-end-schedule-r101-q02-1) · [Step 3](../../../crates/samueldb-schema/src/schema.contract.md#end-to-end-schedule-r101-q02-3). Documentary acceptance only; not executed.

Q02 role 2. Attach Q02 exact identity to frozen authorized relation descriptor R with ordered (k Integer nonnull, v Text nullable) and expected catalog epoch. Check every slot ID, type and key role before emitting pure descriptor witness; control replacing O with same-name object descriptor does not preserve witness. On refusal discard staged descriptor bytes, no catalog publication from validation.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Measure immutable logical object/ordered field IDs, catalog epoch, declared key role and count of staged descriptor effects. An independent descriptor checker verifies R(k Integer nonnull,v Text nullable), unique field IDs and exact fixture scope. Accepting same-name replacement identity, altered slot ordinal or nullable primary role as qualified D1C metadata blocks signoff even if bytes decode.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Receive authorized typed object identity, frozen catalog epoch and bound schema/field-role evidence before preparing one immutable descriptor proposal. Validate distinct stable field IDs, exact key role and profile restrictions, emit private descriptor to catalog transaction owner, and resolve visible descriptor only against a validated pinned view. Missing schema semantics or incoherent identity refuses instead of interpreting object from row bytes or active provider layout.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Qualified immutable ordered fields and exact nonnullable primary key may yield staged CreateRelation descriptor. Duplicate FieldID, wrong role/type or stale epoch invalidates the candidate before a publishable result; drop descriptor bytes and release only its provisional slots. Retry by staging a valid coherently scoped request, not repairing a decided descriptor or combining DDL and row changes in D1C.

## Master clause reconciliation R119 M09-002

[Pinned master clause M09-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L360-L360) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-002). Reviewed-partial; design only, runtime NotRun.

For first synthetic D1C table creation reserve descriptor object ID and name in one private typed proposal under a captured epoch. A name collision may not leave an owner-visible ID-only table or partially installed descriptor when ID validation already succeeded. Lookup consumes only the committed coherent descriptor; tentative construction yields no TableID usable for row staging before create decision.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required logical immutable CreateRelation/CreateKV descriptors of first typed subset. Verify unique ordered field IDs, exact non-null admitted key, one scoped catalog candidate with no attached rows, and failure before visible publication for malformed descriptor. Only reserved qualified local semantics are required; D1C record bytes, non-primary constraints, ALTER and secondary index roles stay gated on independent profiles.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Catalog builds immutable descriptor from scoped ID and passed schema/types witness via allowed edges; only coordinator decision can activate. No direct WAL/provider or query compiler dependency to construct catalog meaning from frame bytes or syntax. Denied shape/epoch or absent independent activation evidence leaves descriptor private or refuses, never enabling provider writes on construction.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For first local typed table stage one descriptor ordered k:Integer nonnull, v:Decimal nullable; record frozen stable IDs and field role order, descriptor placement in staged owner state, and subsequent visible access only after known volatile publication. Independent schema checker must reject duplicate ID or nullable PK with unchanged active root and no additional descriptor effects. Keep compile/profile identity and exact typed descriptor evidence separate from optional D1C bytes.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-001

**Wide key typed descriptor.**

- **Input and exact expected result:** G1-V CreateRelation items with ordered id:Integer nonnull, amount:Decimal nullable admits typed descriptor; later permitted row id=9007199254740993 remains that exact Integer, distinct from 9007199254740992 by one, while separate Decimal amount 12.30 normalizes to 12.3 without changing field role
- **Scope, failure and reviewer evidence:** Constructor yields tentative schema only; field-role/type swap or unsupported extra index metadata fails before owner publication. Retain descriptor role map and exact pinned new-reader observation, not host float display or durable receipt.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0D6C8024DD31BCA346BD-813FFB0E44 | 12 | requirement_group |
| REQ-0D6C8024DD31BCA346BD-6D2BA34116 | 17 | requirement_group |
| TEST-0D6C8024DD31BCA346BD-A2E94225D0 | 22 | evidence_group |
| TEST-0D6C8024DD31BCA346BD-BD8C88C062 | 55 | evidence_group |
| TEST-0D6C8024DD31BCA346BD-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: authorized pinned catalog scope and ProposedDescriptor for a supported object kind with scoped stable ID and schema/types witness; output: frozen typed descriptor for private staged CreateRelation/CreateKV or refusal. Catalog owns descriptor identity/version and ordered field bindings, while schema/types validate logical domains and transaction owner decides publication.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [validation.contract.md](validation.contract.md) · [object_id.contract.md](object_id.contract.md) · [transaction.contract.md](transaction.contract.md) · [constraint.contract.md](../../samueldb-schema/src/constraint.contract.md).

### Normative behaviour and paired verification

**REQ-0D6C8024DD31BCA346BD-R149-01.** MUST preserve exact qualified object kind, unique field IDs/names in creation order, stable non-recycled ObjectID and one resolved nonnullable primary field of admitted Integer/Text/Bytes key type for Relation, with at least one field. KV key/value roles must be exact admitted types; Null is not a standalone value. Candidate validation must not make it visible.

**TEST-0D6C8024DD31BCA346BD-R149-01 (NotRun; verifies REQ-0D6C8024DD31BCA346BD-R149-01).** NotRun: stage relation with k=Integer nonnullable primary and v=Decimal nullable in that creation order; independent ordered role table matches frozen descriptor. Duplicate FieldID, duplicate field bytes, primary reference not among fields and nullable primary each refuse, leaving committed root and earlier admissible state intact.

**REQ-0D6C8024DD31BCA346BD-R149-02.** MUST keep descriptor revisions immutable at their admitted root. Only matching coordinator decision may install candidate; no provider path, alternate same-name object or changed comparator can replace identity. In D1C mode 2 descriptor v1 and exact qualified five-slot shape are required on encoding; G1-V uses logical subset only and emits no D1C frame.

**TEST-0D6C8024DD31BCA346BD-R149-02 (NotRun; verifies REQ-0D6C8024DD31BCA346BD-R149-02).** NotRun: freeze candidate O at epoch e; before owner publication another read cannot bind it. Inject unknown mandatory descriptor edition or mismatched owner decision scope; no installation or provider write. D1C separately decode descriptor with one extra top-level slot and refuse; exact five-slot valid descriptor earns only candidate semantics until authority confirms result.

### Applicability and open decisions

Typed G1-V/D1C immutable creates only; later metadata evolution changes descriptors only at a coherent owner commit, not through these first-profile immutable rules. Physical encoding delegated to qualified encoding/recovery boundary.

**Open before D4:** Open: concrete Rust descriptor representation and memory ownership, exact approved provider schema witness, D1C format/receipt qualification; all target tests NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### G1-V descriptor construction and field identity allocation

Only the catalog owner constructs the immutable CreateRelation/CreateKV candidate with the issued logical ObjectID from object_id's G1-V allocation boundary. The public typed CreationSpec supplies exact object name, ordered field declarations (relation) or declared key/value domains (KV); it does not supply authoritative raw ObjectID/FieldID. Select the relation primary field by its validated declaration role in this exact ordered spec before allocation. Validate names, unique declaration roles, one supported nonnullable primary, declared type domains and no unsupported constraints before reserving identity bookkeeping. The full logical 16-octet ID domain applies to both ObjectID and FieldID; only ObjectID excludes the catalog target ...01. Catalog issues relation FieldIDs in creation order using a per-parent checked nonzero unsigned 128-bit sequence beginning at 1, represented as exactly 16 bytes big-endian. The FieldID allocation domain is scoped by the already-issued ObjectID and typed FieldID role. A field with bytes ...01 is valid, but the same bytes cannot become a user ObjectID or grant authority. Every field ID is consumed when allocated even if its descriptor is discarded; checked exhaustion refuses before wrapping or producing a partial candidate. The create-only profile does not add fields later. Since an aborted parent ObjectID remains burned and an immutable descriptor cannot receive additional fields, no allocator state for a retired unpublished field list is needed to reuse that parent (reuse is prohibited). Retain the object allocation cursor for the entire instance; old roots never own rewind authority.

Return the privately frozen candidate with that object, immutable field ID/order map, primary FieldID, exact declared types/nullability and provisional successor catalog coordinate to its owning transaction coordinator. A schema validation witness cannot choose an alternative identity. Candidate discard releases only memory/grant reservations, not logical identity consumption. No creation order, name reuse or allocation counter equates to publication or epoch. D1C existing supplied logical descriptor identity and reserved physical target contracts are unchanged.

Controlling design references: [object_id.contract.md](object_id.contract.md) · [field.contract.md](../../samueldb-schema/src/field.contract.md) · [schema.contract.md](../../samueldb-schema/src/schema.contract.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](transaction.contract.md).

**REQ-0D6C8024DD31BCA346BD-R156-01.** MUST assign FieldIDs only through catalog descriptor construction in declaration order under the allocated parent ObjectID, with typed role separation, and reject partial allocation visibility.

**TEST-0D6C8024DD31BCA346BD-R156-01 (NotRun; verifies REQ-0D6C8024DD31BCA346BD-R156-01).** NotRun: valid G1-V relation declaration [z:Bytes nullable, a:Text primary nonnullable] receives immutable FieldIDs 1 and 2 in declaration order and primary reference 2; another admitted new relation may also use its own FieldID 1 but cannot resolve first relation field via that ID. Abort first allocated descriptor; next valid relation receives different ObjectID and no retired field handle resolves.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### One-shot parent candidate and partial field issuance (R157)
R156 per-object FieldID sequence starts at 1 only for a newly catalog-issued provisional parent. No second field sequence is ever started for that same parent after discarded construction. If resource exhaustion, cancellation or later descriptor validation fails after parent issue and partial field construction, discard the entire private candidate, all temporary field storage and any private name reservation. Keep parent allocation burned independently of the materialized catalog root. Retry of a failed, discarded create requires a fresh admitted create and a newly issued parent ObjectID; only then does its own field sequence begin at 1. Existing still-valid frozen candidate may remain private until the owner decides, not be reconstituted via a second allocation. No public field handle, ordinal lookup, schema callback or row staging may expose a partially built parent. Consequently equal field byte values across fresh parent IDs are lawful but cannot alias their retired parent or foreign scope. This is an application of existing R156 nonreuse rather than a new allocator.

Controlling design references: [object_id.contract.md](object_id.contract.md) · [field.contract.md](../../samueldb-schema/src/field.contract.md) · [schema.contract.md](../../samueldb-schema/src/schema.contract.md) · [transaction.contract.md](transaction.contract.md).

**REQ-0D6C8024DD31BCA346BD-R157-01.** MUST discard an incompletely constructed descriptor as a whole without reissuing FieldIDs against the same discarded parent, while keeping the parent ID consumed.

**TEST-0D6C8024DD31BCA346BD-R157-01 (NotRun; verifies REQ-0D6C8024DD31BCA346BD-R157-01).** NotRun: first create receives parent ObjectID 5; field 1 is staged privately, inject denial before field 2's retention. Assert no parent or field handle/visible descriptor survives, allocator Next(6). Fresh authorized same-name create receives ObjectID 6 with FieldIDs 1 and 2; same numeric field bytes under 5 cannot resolve under 6. No previous root or catalog epoch changed by discarded parent.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-0D6C8024DD31BCA346BD-R160-01.** MUST fully validate private descriptor before submitting reservation and bind its candidate ObjectID to the exact scoped frozen request. If descriptor preparation fails before any possible submission no issuance occurred; after accepted reservation, descriptor rejection or later abort does not unburn the ID.

**TEST-0D6C8024DD31BCA346BD-R160-01 (NotRun; verifies REQ-0D6C8024DD31BCA346BD-R160-01).** NotRun: Refuse a duplicate field name with no reservation. Separately qualify ...02 with valid layout, then abort; a later create must use ...03 and cannot publish the rejected descriptor.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
