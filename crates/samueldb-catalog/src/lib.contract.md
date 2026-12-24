---
document_id: "SDB-DOC-E10A3AA942722D0D8870"
title: "Rust contract: crates/samueldb-catalog/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 251
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/lib.contract.md"
implementation_path: "crates/samueldb-catalog/src/lib.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E10A3AA942722D0D8870-813FFB0E44","REQ-E10A3AA942722D0D8870-6D2BA34116","REQ-E10A3AA942722D0D8870-R149-01","REQ-E10A3AA942722D0D8870-R149-02","REQ-E10A3AA942722D0D8870-R223-01","REQ-E10A3AA942722D0D8870-R225-01","REQ-E10A3AA942722D0D8870-R226-01","REQ-E10A3AA942722D0D8870-R227-01","REQ-E10A3AA942722D0D8870-R251-01"]
test_ids: ["TEST-E10A3AA942722D0D8870-A2E94225D0","TEST-E10A3AA942722D0D8870-E3641F06A0","TEST-E10A3AA942722D0D8870-765BC025D7","TEST-E10A3AA942722D0D8870-R149-01","TEST-E10A3AA942722D0D8870-R149-02","TEST-E10A3AA942722D0D8870-R223-01","TEST-E10A3AA942722D0D8870-R225-01","TEST-E10A3AA942722D0D8870-R226-01","TEST-E10A3AA942722D0D8870-R227-01","TEST-E10A3AA942722D0D8870-R251-01"]
referenced_requirement_ids: ["F14","F73"]
prior_document_sha256: "ec2051f654498ad33b8057b0cebf0e119e301f04ce9b5cf84ae8138f4df53f24"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7290d275e5d1514fb7e2a20bdf0f9448c131b51d605ba882debc0f342d45786b"
paired_requirement_tests: [{"requirement":"REQ-E10A3AA942722D0D8870-R149-01","test":"TEST-E10A3AA942722D0D8870-R149-01","status":"NotRun"},{"requirement":"REQ-E10A3AA942722D0D8870-R149-02","test":"TEST-E10A3AA942722D0D8870-R149-02","status":"NotRun"},{"requirement":"REQ-E10A3AA942722D0D8870-R223-01","test":"TEST-E10A3AA942722D0D8870-R223-01","status":"NotRun"},{"requirement":"REQ-E10A3AA942722D0D8870-R225-01","test":"TEST-E10A3AA942722D0D8870-R225-01","status":"NotRun"},{"requirement":"REQ-E10A3AA942722D0D8870-R226-01","test":"TEST-E10A3AA942722D0D8870-R226-01","status":"NotRun"},{"requirement":"REQ-E10A3AA942722D0D8870-R227-01","test":"TEST-E10A3AA942722D0D8870-R227-01","status":"NotRun"},{"requirement":"REQ-E10A3AA942722D0D8870-R251-01","test":"TEST-E10A3AA942722D0D8870-R251-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/lib.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for catalog; bind declared sibling modules (catalog, dependency, metadata, namespace, object, object_id, transaction, validation, version), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Catalog façade provenance (R082)

Expose read descriptors and opaque scoped handles independently of the authority that can publish mutations. A detached descriptor can describe an ObjectID and generation, but possession proves neither current access nor an eligible source for a compare-and-publish. Mutation admission accepts only a coordinator-issued opaque context sealed to the expected scope and generation. Verify the façade denies a caller attempting to reuse a read descriptor or manually supplied generation as a write grant; imports and read-only discovery do not open storage or install providers.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedCatalogView or explicit owner mutation port; output scoped descriptor read or staged catalog request through separate APIs. Verify mode and opaque view before exposing descriptors; importing façade cannot initialize store, register an object or accept raw state as current. Fixture: read pin can resolve an approved schema but cannot be upgraded to publish catalog changes.

## Paired interface R093 · Q12

[Integration rule Q12](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q12) · [Counterpart](../../../crates/samueldb-schema/src/lib.contract.md).

Q12 producer of authorized catalog view for schema façade. Permit exact pinned descriptor access through opaque owner handles only; no view permission by implicit name lookup. Fixture: scoped read witness can fetch schema; immutable old-view access cannot replace current grant on an evolution mutation.

## Implementation acceptance R097-QUERY-05

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D05 opaque catalog read vs state change. Qualified local reader can resolve known descriptor at captured catalog epoch; log descriptor generation and unchanged frontier. Use same reader handle at creation interface, expect typed mode refusal without replay reservation, system-target effect or barrier. Release owned lookup state and leave caller pin under its ownership.

## End-to-end schedule R102-T02-2

[Implementation schedule T02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t02) · [Step 1](../../../crates/samueldb-core/src/lib.contract.md#end-to-end-schedule-r102-t02-1) · [Step 3](../../../crates/samueldb-mvcc/src/lib.contract.md#end-to-end-schedule-r102-t02-3). Documentary acceptance only; not executed.

T02 · Step 2 of 3. Under the admitted exact relational path capture the authoritative catalog view bound to c0. Positive resolves the stable declared fields against that view. Negative injects a different catalog proof even though displayed table/field labels match; reject before decoding values or publishing a row. No parallel catalog is created in the facade.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Record coherent authorized reader root/frontier/catalog witness at c0 and resolved stable fields, with independent descriptor map lookup at same cut. A different catalog proof with identical displayed names cannot bind that read; a read witness cannot stage creation. Any source-authority bypass, borrowed pin retired by another owner's failure, or descriptor exposure on denied scope blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Expose immutable catalog views and scoped staged descriptor proposals over permitted core/schema/types/error edges. Caller-supplied authority and root pin precede lookups; owner-provided decisions precede visible epoch change. Keep metadata readers and correction proposals disjoint, no coordinator/storage implementation dependency. Missing root or unproved decision refuses without creating descriptor state or current cut by fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A coherent typed read view with matching owner cut can resolve authorized descriptor without data effect. If otherwise matching name arrives with a mixed root/epoch or the requester has only a read role at a create surface, refuse and drop lookup/candidate scratch without releasing caller pin. Retry via freshly authorized exact view or independently admitted create request, never mode escalation or live-root substitution.

## Master clause reconciliation R120 M39-119

[Pinned master clause M39-119](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2618-L2618) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-119). Reviewed-partial; design only, runtime NotRun.

Expose one coherent catalog view under exact pinned identity to all supported consumers, preserving different responsibilities for authoritative metadata read, staged proposal and known publication. Same table display names or copied descriptors do not allow a catalog witness from a different coherent root; owner independently verifies actual scope before issuing any publishable view. Refuse unmatched proof and preserve the original authority.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

G1-V-cut relevance is the small coherent typed catalog façade backed by synthetic principal, explicit in-process mode and validated owner publication. Require executable LV2 old/new view and LV8 fresh-incarnation handle refusal evidence; checked planning docs are not runtime proof. While gated, do not expose a fabricated live catalog, infer storage durability or activate administration/namespace extensions.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Publish scoped core/schema/types-based metadata view and owner-staged descriptor contracts with typed catalog errors; no catalog backedge to query compiler, WAL or storage-native provider. Direct caller proof is required for each root/cut and actual serialized publication comes from its owner. Missing committed decision or stale view refuses readiness rather than constructing a side catalog or guessing latest.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

First typed volatile authority worksheet: qualified catalog read at captured root c0 resolves declared authorized identity, then a syntactically valid alternate root witness with identical display names is injected. Independent captured-view table resolves only c0 and predicts zero writer/catalog mutation from lookup. Preserve observed opaque handle/cut witness, old/new visibility disposition, owner-release result and runtime effect counters, not raw lookup secret.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E10A3AA942722D0D8870-813FFB0E44 | 12 | requirement_group |
| REQ-E10A3AA942722D0D8870-6D2BA34116 | 17 | requirement_group |
| TEST-E10A3AA942722D0D8870-A2E94225D0 | 22 | evidence_group |
| TEST-E10A3AA942722D0D8870-E3641F06A0 | 55 | evidence_group |
| TEST-E10A3AA942722D0D8870-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Catalog public façade exposes only declared CatalogSnapshot, ObjectDescriptor, CatalogDelta, SchemaEpoch and narrow qualified read/proposal surfaces over catalog, dependency, metadata, namespace, object, object_id, transaction, validation and version siblings. It accepts scoped owner evidence through admitted boundary, not coordinator implementation imports or broad unchecked helper re-exports.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [catalog.contract.md](catalog.contract.md) · [transaction.contract.md](transaction.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-E10A3AA942722D0D8870-R149-01.** MUST keep the declared narrow root surface and direct internal dependency ceiling core/schema/types/error. Importing or constructing the façade cannot initialize storage, allocate an admitted writer, register an object or publish a catalog root. Reject any unqualified feature without runtime fallback.

**TEST-E10A3AA942722D0D8870-R149-01 (NotRun; verifies REQ-E10A3AA942722D0D8870-R149-01).** NotRun: inspect locked minimal target closure and public export snapshot; compiling a caller with imported catalog root and no admitted owner evidence produces zero writer/store/registration events. In compile-negative fixture a hidden helper or unreviewed transaction dependency cannot bypass admitted public surface.

**REQ-E10A3AA942722D0D8870-R149-02.** MUST preserve separation of read authority, authorized candidate preparation and decision consumption. A coherent read token is not a mutation token; identical visible names or equal bytes cannot mint an admitted cut or receipt. Preserve typed refusal and release tentative resources only.

**TEST-E10A3AA942722D0D8870-R149-02 (NotRun; verifies REQ-E10A3AA942722D0D8870-R149-02).** NotRun: provide valid read-only catalog view then attempt CreateKV through public entry; refuse before private ID reservation. Provide owner-authorized writer candidate but omit decision proof; no public view switches. Repeat authorized read to verify still-valid root and no leaked subleases.

### Applicability and open decisions

No on-import I/O, persistence, independent policy/type semantics, transaction decision or storage provider. Activated compile and runtime target evidence require owner and P-SAFE checks.

**Open before D4:** Open: exact public visibility/type signatures, admitted build tuples and locked closure witnesses; current contracts are design-only.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `catalog.rs`, `dependency.rs`, `lib.rs`, `metadata.rs`, `namespace.rs`, `object.rs`, `object_id.rs`, `transaction.rs`, `validation.rs`, `version.rs`. There are no other existing planned source companions in this crate to select. Immutable namespace and object map, version and staged single DDL; dependency checks confined to admitted descriptor requirements, no rename/drop/online migration/other model support. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [catalog.md](../../../docs/implementation/crates/catalog.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [catalog.contract.md](catalog.contract.md) · [dependency.contract.md](dependency.contract.md) · [metadata.contract.md](metadata.contract.md) · [namespace.contract.md](namespace.contract.md) · [object.contract.md](object.contract.md) · [object_id.contract.md](object_id.contract.md) · [transaction.contract.md](transaction.contract.md) · [validation.contract.md](validation.contract.md) · [version.contract.md](version.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `catalog.rs`, `dependency.rs`, `lib.rs`, `metadata.rs`, `namespace.rs`, `object.rs`, `object_id.rs`, `transaction.rs`, `validation.rs`, `version.rs`. Exclude from this cell: none within this src owner tree. Role: Own durable logical identity candidate H+1, whole immutable descriptor, pure role validation, reservation evidence and coherent one-epoch publication, no WAL or provider ownership. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [catalog.contract.md](catalog.contract.md) · [dependency.contract.md](dependency.contract.md) · [metadata.contract.md](metadata.contract.md) · [namespace.contract.md](namespace.contract.md) · [object.contract.md](object.contract.md) · [object_id.contract.md](object_id.contract.md) · [transaction.contract.md](transaction.contract.md) · [validation.contract.md](validation.contract.md) · [version.contract.md](version.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-E10A3AA942722D0D8870-R223-01.** Expose only the exact existing R160 source role set through the new distinct selector. Shared native structural algorithms reuse existing source; volatile-specific methods require original volatile owner permits which must not be issued by the mode3 cell, and neither the compiled module set nor those methods establish mode3 durable authority. The new mode3-only owner interfaces are scoped structural/proposal roles, not recovered root admission.

**TEST-E10A3AA942722D0D8870-R223-01 (verifies REQ-E10A3AA942722D0D8870-R223-01).** Independent d1c-id1 and original G1-V build/test, exact compiled role audit; real mode3 logical mutation, provider and recovery remain NotRun. Actual integrated evidence is recorded separately.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-E10A3AA942722D0D8870-R225-01: Expose only selected durable catalog preflight and immutable private shape. No public committed descriptor, positive membership, reservation or installation proof is manufactured by this crate.

TEST-E10A3AA942722D0D8870-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.


## Rev226 — private typed descriptor projection

**REQ-E10A3AA942722D0D8870-R226-01.** Export only selected mode3 private descriptor projection; no Encoding dependency or installed descriptor capability.

**TEST-E10A3AA942722D0D8870-R226-01 (NotRun in design; verifies REQ-E10A3AA942722D0D8870-R226-01).** Confirm selected and volatile profiles compile separately and projection is absent from volatile-only export. Actual local verification separately registered.


## Rev227 — private original custody and historical candidate inventory

**REQ-E10A3AA942722D0D8870-R227-01.** Export separately selected mode3 privately staged append, historical candidate, and candidate inventory types only; no public durable committed descriptor or root proof. No dependency additions.

**TEST-E10A3AA942722D0D8870-R227-01 (NotRun in design; verifies REQ-E10A3AA942722D0D8870-R227-01).** Check default-off and previous G1-V independent profiles remain unchanged; use actual private owner linked fixture for historical cut. Actual scoped local verification separately registered.


## R251 Inert Catalog mapping interface

**REQ-E10A3AA942722D0D8870-R251-01.** Export only selected inert mapping inputs, completed validated charged object and field outputs and `validate_import_mapping` when explicitly selected. A completed map says only that independently supplied selected inventories and exact labels form a total typed bijection; it does not prove actual archive/source completeness, target fresh identity allocation, authority, current security/governance, a committed row or receipt. Opaque private result construction and explicit charge release; no ordinary import method.

**TEST-E10A3AA942722D0D8870-R251-01 (NotRun; verifies REQ-E10A3AA942722D0D8870-R251-01).** Compile-fail direct construction of ValidatedImportMapping, owner-linked selected validation, canonical ordering and rejection controls. Actual selected local source evidence recorded separately.

## R261 — recovered private owner surface
**REQ-E10A3AA942722D0D8870-R261-01.** Export the selected recovered fixed Catalog and neutral descriptor/field input projections. The neutral constructor is exclusively a trusted static replay owner seam; caller metadata alone is not physical proof. No ordinary DurableAttempt, writer, public receipt, read authorization or subsequent stage.
