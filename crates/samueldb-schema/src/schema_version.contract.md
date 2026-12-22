---
document_id: "SDB-DOC-594DD0FF6250F0C7781D"
title: "Rust contract: crates/samueldb-schema/src/schema_version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 158
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/schema_version.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/schema_version.contract.md"
implementation_path: "crates/samueldb-schema/src/schema_version.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-594DD0FF6250F0C7781D-813FFB0E44","REQ-594DD0FF6250F0C7781D-6D2BA34116","REQ-594DD0FF6250F0C7781D-R149-01","REQ-594DD0FF6250F0C7781D-R149-02","REQ-594DD0FF6250F0C7781D-R158-01"]
test_ids: ["TEST-594DD0FF6250F0C7781D-A2E94225D0","TEST-594DD0FF6250F0C7781D-1559B87472","TEST-594DD0FF6250F0C7781D-FCECD3959D","TEST-594DD0FF6250F0C7781D-R149-01","TEST-594DD0FF6250F0C7781D-R149-02","TEST-594DD0FF6250F0C7781D-R158-01"]
referenced_requirement_ids: ["F14","F15","F36","P099"]
prior_document_sha256: "cf10f4cbd5fa28c954b52d02de630d04d585497dfe194344fe61f1001d665be6"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f9da6e960940fbcaff32470c23dfe5beaf7034fd2f69a4c11897de30622b7ae5"
paired_requirement_tests: [{"requirement":"REQ-594DD0FF6250F0C7781D-R149-01","test":"TEST-594DD0FF6250F0C7781D-R149-01","status":"NotRun"},{"requirement":"REQ-594DD0FF6250F0C7781D-R149-02","test":"TEST-594DD0FF6250F0C7781D-R149-02","status":"NotRun"},{"requirement":"REQ-594DD0FF6250F0C7781D-R158-01","test":"TEST-594DD0FF6250F0C7781D-R158-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-schema/src/schema_version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/schema_version.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized stable SchemaID, expected schema revision and pinned catalog cut → immutable version witness or refusal.

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep schema revision, descriptor identity and catalog/recorded coordinates distinct; do not substitute the latest descriptor.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or IncompatibleContext on unknowable source type

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Old version stays comparable only through declared conversion
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Compare version coordinates within one admitted SchemaID lineage with checked arithmetic, not wrapping counters. Equal numeric versions for unrelated schemas cannot reuse compatibility or conversion evidence.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-123](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-123).

Qualify explicit predecessor and successor schema identities, validation and compatibility directions independently. Match original prepared dependencies by stable ID, never select a successor by the largest integer version. Require two schemas named alike with equal displayed version to remain unrelated absent an authoritative migration mapping.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input StableSchemaID, CapturedCatalogCut and RequestedQualifiedVersion; output frozen descriptor/version witness. Separate schema revision from recorded transaction position; require exact interpretation rather than greatest available version. Drop provisional handle when uncovered. Fixture: v2 with same shape but newer CHECK is not v1; a read explicitly requiring unavailable v1 refuses rather than interpreting it using v2.

## Paired interface R090 · C05

[Integration rule C05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c05) · [Counterpart](../../../crates/samueldb-catalog/src/metadata.contract.md).

C05 consumer of catalog/metadata. Validate stable SchemaID, revision and cut together, separating revision from commit position or numeric scalar context. Unknown required semantics or mismatched cut refuses before reading data. Fixture: accepted record at cut 12 with schema v3 keeps both numbers distinct; v4 with same shape and changed rule cannot satisfy v3 witness.

## Implementation acceptance R095-QUERY-06

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B06 two clocks in one manifest. Pin independent qualified descriptor revision 3 at catalog cut 12 and validate matching record; request revision 12 by copying the catalog cut into revision slot. Refuse even if v12 exists elsewhere. Record exact version/cut pair on success; no ambient latest fallback or data/provider reservation on refusal.

## End-to-end schedule R102-N02-1

[Implementation schedule N02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n02) · [Step 2](../../../crates/samueldb-schema/src/constraint.contract.md#end-to-end-schedule-r102-n02-2) · [Step 3](../../../examples/relational/src/main.contract.md#end-to-end-schedule-r102-n02-3). Documentary acceptance only; not executed.

N02 role 1/3 · In separately qualified G2 FK profile freeze synthetic descriptors parent(id Integer) and child(id Integer,parent_id Integer) with exact schema/version and comparator editions. Parent keys 2 and 8 are visible; competing descriptor or policy generation invalidates staged FK checks rather than selecting a similar schema. Base descriptor acceptance alone cannot commit an example mutation.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For separately qualified FK fixture measure exact parent/child descriptors, constraint comparator editions and pinned authorized parent keys 2 and 8. Independent membership oracle verifies proposed child referencing 8 under correct declared version, not under same-shaped stale parent witness. Mixed catalog/schema positions, stale parent coverage accepted, or enabling unqualified FK in D1C blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume immutable schema identity and exact catalog link witness from caller plus allowed core/types descriptors; do not discover the current schema by reaching into catalog implementation. Match declared type/rule revisions and expected profile before returning revisioned schema binding. If referenced version/required semantics is missing, refuse rather than using newest descriptor or equating schema revision, catalog epoch and physical storage version.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Qualified catalog witness attaching stable schema v3 to cut 12 enables that precise descriptor interpretation. Using cut 12 as schema version or giving equal-shaped v4 with changed rule refuses before materialization; release temporary resolution state without altering catalog. Retry only with exact requested proof or explicit authorized rebind, not selecting nearest descriptor or interpreting old bytes under new rule.

## Master clause reconciliation R120 M09-020

[Pinned master clause M09-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L381-L381) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-020). Reviewed-partial; design only, runtime NotRun.

For a qualified versioned document, carry exact document-version coordinate separately from schema descriptor version and catalog/recorded cut. Resolving an older document requires the exact applicable schema/evolution evidence and current visibility; a matching printable schema name or newer valid record cannot replace the required version. If mandatory history is unavailable refuse rather than translating to an empty/default image.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Required G1-V subset pins exact immutable descriptor generation with coherent local catalog/root, not general schema transitions. Need LV2 pin-scoped descriptor contrast and LV3 unchanged catalog epoch on row-only update, including reject stale/mixed evidence. Gated later evolution and history cannot be inferred from immutable version support; refuse missing proof without following latest descriptor.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Interpret immutable descriptor identity and semantic revision from caller-supplied exact catalog witness under schema's permitted types/core/error interfaces. No direct catalog query or current-schema fallback; catalog owns visibility, and transaction gates effects. Missing historical role or same-shape incompatible CHECK/type stops schema-based interpretation rather than silently picking newest version.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Pin local reader at catalog epoch 1 with known ordered layout and verify both before and after later row-only commit: layout immutable, committed data frontier can change only for a new read while catalog epoch stays 1. Corrupt fixture mixing new data root and old/incompatible descriptor witness fails owner-scope validation. Record actual API pin pairs and released scratch. No ALTER, migration or D1C checkpoint emission from this test.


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
| Data model | L1: Rust contract: crates/samueldb-schema/src/schema_version.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L1: Rust contract: crates/samueldb-schema/src/schema_version.rs | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-594DD0FF6250F0C7781D-813FFB0E44 | 12 | requirement_group |
| REQ-594DD0FF6250F0C7781D-6D2BA34116 | 17 | requirement_group |
| TEST-594DD0FF6250F0C7781D-A2E94225D0 | 22 | evidence_group |
| TEST-594DD0FF6250F0C7781D-1559B87472 | 61 | evidence_group |
| TEST-594DD0FF6250F0C7781D-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume admitted StableSchemaID lineage, exact requested revision and caller-owned captured catalog/data cut; validate immutable descriptor/version witness and return that precise interpretation or refusal. Schema revision, catalog epoch, committed frontier and version position are different coordinates.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [schema_id.contract.md](schema_id.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [catalog.md](../../../docs/implementation/crates/catalog.md) · [mvcc.md](../../../docs/implementation/crates/mvcc.md).

### Normative behaviour and paired verification

**REQ-594DD0FF6250F0C7781D-R149-01.** MUST match the requested semantic revision and qualified descriptor identity to the exact admitted lineage and catalog cut, using checked version arithmetic without wrap or substitution of latest/equal-shaped layout. Distinct lineage IDs with the same numeric version do not share compatibility/conversion proof.

**TEST-594DD0FF6250F0C7781D-R149-01 (NotRun; verifies REQ-594DD0FF6250F0C7781D-R149-01).** NotRun: pinned SchemaID S revision 3 supplied at cut 12; request S revision 3 yields witness; substitute unrelated ID T version 3 or latest S version 4 with same shape and changed CHECK, or use cut 12 as revision number. All refuse; caller can only rebind through approved exact evidence.

**REQ-594DD0FF6250F0C7781D-R149-02.** MUST preserve immutable descriptor interpretation across G1-V row-only commits that advance data frontier but leave catalog epoch untouched. Existing read pin remains bound to original coherent owner snapshot; reject mismatched root/descriptor/epoch evidence. For later qualified historical versions, no nearest-version fallback on absent witness.

**TEST-594DD0FF6250F0C7781D-R149-02 (NotRun; verifies REQ-594DD0FF6250F0C7781D-R149-02).** NotRun: owner creates relation at epoch/frontier 1/1; reader pins layout; writer publishes row-only update at frontier 2 with same epoch 1. New reader sees epoch 1/frontier 2 while old reader sees original; both interpret same descriptor revision. Supply a corrupted cut pairing root from unrelated schema or missing proof; schema refuses without selecting latest.

### Applicability and open decisions

No catalog epoch generation, persistent version allocator, MVCC pin lifecycle, restore or transaction authority. Validation checks immutable supplied witness, not current catalog lookup.

**Open before D4:** Exact owner snapshot/version witness schema and checked counter representation are subject to selected profile; runtime pin/overflow and later historical proof tests remain NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### First G1-V immutable layout witness without a second version counter
The generic R149 SchemaID/revision API belongs to separately qualified schema lineage capability. For the selected first-profile branch, consume the exact immutable owner descriptor projection (catalog-issued ObjectID/kind, ordered FieldIDs, creation/catalog witness and the current admitted coherent pin). Validate its identity and unchanged layout; no independent SchemaID or schema version issuer, or conversion of data frontier/catalog epoch into a schema revision. A row-only commit advances frontier but keeps the exact layout unchanged; an unrelated newly created object increments catalog epoch and cannot change the existing object's immutable layout. A new authorized reader may therefore have a newer root/catalog epoch but the same originally issued descriptor/creation evidence; older authorized pin retains its own frozen mapping and current grant gate. Never substitute same-shaped descriptor from another ObjectID or edition. Existing R149-02 fixture remains applicable to G1-V; extend its distinct unrelated-create observation without schema allocation or migration. R149-01 standalone SchemaID/semantic-revision fixture remains optional later lineage.

Controlling design references: [schema.contract.md](schema.contract.md) · [schema_id.contract.md](schema_id.contract.md) · [version.contract.md](../../samueldb-catalog/src/version.contract.md) · [catalog.contract.md](../../samueldb-catalog/src/catalog.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-594DD0FF6250F0C7781D-R158-01.** MUST preserve the exact existing immutable layout across a later unrelated G1-V catalog create without fabricating an independent schema version or rebinding the prior reader.

**TEST-594DD0FF6250F0C7781D-R158-01 (NotRun; verifies REQ-594DD0FF6250F0C7781D-R158-01).** NotRun: create relation A at frontier/epoch 1/1, pin R; commit unrelated KV B at 2/2. New reader resolves A with same catalog-issued parent/creation/ordered FieldIDs, while R remains at 1/1 and cannot resolve B. No SchemaID/version allocation or replacement of A occurs; same-shaped descriptor labeled B cannot substitute for A. Verify both observed pins and native refusal before typed cell access.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
