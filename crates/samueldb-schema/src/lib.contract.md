---
document_id: "SDB-DOC-BF30D4ED37B03773E165"
title: "Rust contract: crates/samueldb-schema/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/lib.contract.md"
implementation_path: "crates/samueldb-schema/src/lib.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BF30D4ED37B03773E165-813FFB0E44","REQ-BF30D4ED37B03773E165-6D2BA34116","REQ-BF30D4ED37B03773E165-R149-01","REQ-BF30D4ED37B03773E165-R149-02","REQ-BF30D4ED37B03773E165-R196-01","REQ-BF30D4ED37B03773E165-R223-01"]
test_ids: ["TEST-BF30D4ED37B03773E165-A2E94225D0","TEST-BF30D4ED37B03773E165-E3641F06A0","TEST-BF30D4ED37B03773E165-83E15902D6","TEST-BF30D4ED37B03773E165-R149-01","TEST-BF30D4ED37B03773E165-R149-02","TEST-BF30D4ED37B03773E165-R196-01","TEST-BF30D4ED37B03773E165-R223-01"]
referenced_requirement_ids: ["F14","F15","F36"]
prior_document_sha256: "63bd3ea395ac30464b9342a6b926fa8cc8dbc94fa8bdcfda0f5395601f731140"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "836fb0eab514f30cb712679ecb1e78450932af0bbab8ead6b68e50bb378fbe25"
paired_requirement_tests: [{"requirement":"REQ-BF30D4ED37B03773E165-R149-01","test":"TEST-BF30D4ED37B03773E165-R149-01","status":"NotRun"},{"requirement":"REQ-BF30D4ED37B03773E165-R149-02","test":"TEST-BF30D4ED37B03773E165-R149-02","status":"NotRun"},{"requirement":"REQ-BF30D4ED37B03773E165-R196-01","test":"TEST-BF30D4ED37B03773E165-R196-01","status":"NotRun"},{"requirement":"REQ-BF30D4ED37B03773E165-R223-01","test":"TEST-BF30D4ED37B03773E165-R223-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
---

# Rust contract: crates/samueldb-schema/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/lib.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for schema; bind declared sibling modules (compatibility, constraint, evolution, field, migration, schema, schema_id, schema_version, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Export checked descriptors and inert evolution candidates, not catalog publication or implicit constructors for validated rows. A schema revision passed as a text ID cannot substitute for bound descriptor evidence. Parsing valid syntax while using a stale catalog generation must still fail the catalog-changing route.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedSchemaDescriptor and optional qualified action; output read-only validation/facade or isolated evolution proposal. Resolve exact profile and descriptor, then route activation solely to catalog/transaction owner. No storage or migration runs on import. Fixture: validating a local schema requires no durable effects; successful validation cannot replay as activation authority.

## Paired interface R093 · Q12

[Integration rule Q12](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q12) · [Counterpart](../../../crates/samueldb-catalog/src/lib.contract.md).

Q12 consumer of catalog façade evidence. Operate on frozen catalog scope and pure schema validation/evolution preconditions only; any activation returns to owning transaction/cutover boundary. Fixture: validated descriptor can be used as read input; validation immunity against later mutation or generation change is not granted.

## Implementation acceptance R097-QUERY-08

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D08 pure schema validation. Pass authorized frozen synthetic D1C descriptor with valid exact primary-key role to validation façade; receive pure validated shape without mutating catalog. Control attempt to use that witness as authorized migration/ALTER under immutable mode; refuse before allocating work or changing version. Evidence includes profile, descriptor ID/revision and effect count zero in both paths.

## End-to-end schedule R099-Q03-3

[Implementation schedule Q03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q03) · [Step 1](../../../crates/samueldb-schema/src/evolution.contract.md#end-to-end-schedule-r099-q03-1) · [Step 2](../../../crates/samueldb-schema/src/migration.contract.md#end-to-end-schedule-r099-q03-2). Documentary acceptance only; not executed.

Q03/3 qualified output. Public façade returns scoped pure validation/proposal outcome only, or hands it explicitly to independently admitted migration owner. Demonstrate successful preflight leaves source v1 active and no provider writes; denied actual cutover cannot be retried as setup behind user-facing success. Record preflight/runtime effect labels distinctly.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Record captured source descriptor v1, authorized pure compatibility/migration proposal result, downstream worker/storage/cutover calls and unchanged catalog generation. Independent reference checks success means preflight only; control disallowed actual switch stays refused and v1 active, without background work. Any effect activation keyed solely to preflight witness or ambiguous status about v1 blocks signoff.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Expose pure typed descriptor-check and explicitly qualified evolution-proposal surfaces through allowed schema dependencies on core/types/error, accepting frozen catalog-scoped inputs rather than discovering current state. Deliver checked evidence to row/schema or migration/catalog owner without opening provider, reserving commit or starting backfill. Unsupported conversion/current version or unavailable semantics stops handoff; successful validation is neither activation nor a new schema authority.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Authorized pure descriptor validation can return typed checked result without data mutation. A caller presenting that witness as permission to migrate, or a request for an unsupported semantic transition, fails before any job or new catalog generation. Release private validation state; retry only through independently enabled migration and owner cutover gates, not escalating validation into activation.

## Master clause reconciliation R120 M39-122

[Pinned master clause M39-122](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2621-L2621) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-122). Reviewed-partial; design only, runtime NotRun.

Export pure immutable schema role lookup, typed validation and proposal surfaces, keeping authoritative source scope provided by catalog and effects with existing owners. Implement first admitted exact descriptor rules such that read shape does not imply evolution support. Requesting unqualified properties must refuse before allocating publication/replay state, and validation result cannot serialize a hidden mutation permission.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

G1-V-relevant only for approved exact typed layout and explicit local record validation under immutable first-profile descriptors. Gate until supported shape plus invalid full-row/type controls demonstrate no provider or catalog effects before valid ownership, and distinguish runtime result from fixture. Pure migration proposals and new default/constraint roles stay separately gated; unsupported schema capability refuses, never enabling generic evolution.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Expose pure immutable schema validation and versioned transition obligations via planned types/core/error interfaces. Catalog and transaction own actual scope/generation/publication, and an admitted migration executor owns work rather than schema importing it. Unsupported semantics or absent descriptor evidence returns checked refusal before any mutation, with no hidden provider call or alternate source inference.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Using separately qualified pure migration preflight, propose permitted exact field mapping by stable identity from descriptor v1 to v2 and observe typed checked proposal while v1 remains visible. Independent descriptor-role checker and job/cutover counters expect zero backfill or catalog switch—even on successful validation. Reissue same proposal through an immutable synthetic D1C scope or with unproved exact conversion; refuse before scheduling, retain source/target immutable contract and typed mode/refusal evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/lib.rs | Review section |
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
| Serialization | L77: literal candidate | Review context |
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
| REQ-BF30D4ED37B03773E165-813FFB0E44 | 12 | requirement_group |
| REQ-BF30D4ED37B03773E165-6D2BA34116 | 17 | requirement_group |
| TEST-BF30D4ED37B03773E165-A2E94225D0 | 22 | evidence_group |
| TEST-BF30D4ED37B03773E165-E3641F06A0 | 55 | evidence_group |
| TEST-BF30D4ED37B03773E165-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Own the planned library namespace/facade, expose scoped immutable schema validation, checked field/constraint declarations and inert compatibility/migration obligations. Schema uses only core/types/error candidate dependencies; runtime ownership remains Catalog/Transaction/Migration.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [schema.contract.md](schema.contract.md) · [validation.contract.md](validation.contract.md) · [migration.contract.md](migration.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired verification

**REQ-BF30D4ED37B03773E165-R149-01.** MUST expose only bounded pure checked APIs reachable from the declared sibling modules; no hidden provider, raw mutable descriptor or publication interface, and import performs no storage access or activation. Unqualified migration/evolution/constraint capabilities remain disabled, not reachable via accidental default features.

**TEST-BF30D4ED37B03773E165-R149-01 (NotRun; verifies REQ-BF30D4ED37B03773E165-R149-01).** NotRun: compile selected minimal G1-V schema target, inspect export/feature/closure evidence and instantiate a validated immutable relation descriptor with owner-supplied scope. Verify no catalog/transaction/storage/migration provider dependency or job/epoch change. Attempt unsupported DDL via facade, explicit refusal rather than implicit downstream execution.

**REQ-BF30D4ED37B03773E165-R149-02.** MUST preserve typed error, profile and scope boundaries between local validation, compatibility classification and migration preflight; a successful checked result cannot confer writer grant, activation or durable receipt. Return owner-specific refusal without choosing a substitute profile and release transient state.

**TEST-BF30D4ED37B03773E165-R149-02 (NotRun; verifies REQ-BF30D4ED37B03773E165-R149-02).** NotRun: independently qualified later proposal returns inert stable-ID compatibility witness. A caller presents that witness as publication proof without current cutover grant: façade exposes no publication path, owner remains unchanged. Reissue with immutable G1-V request, Unsupported before scheduling; compare zero job/writer effects.

### Applicability and open decisions

No network, database engine initialization, direct resource provider, persistent schema storage or policy evaluation; qualified scope and budget come from caller/owning interfaces.

**Open before D4:** Actual Rust export paths/types, feature selectors, minimal compilation and effect-free runtime evidence remain unapproved/NotRun; manifest remains a design.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `compatibility.rs`, `constraint.rs`, `field.rs`, `lib.rs`, `schema.rs`, `schema_id.rs`, `schema_version.rs`, `validation.rs`. Exclude from this cell: `evolution.rs`, `migration.rs`. First-profile new relation/KV exact descriptor, one admitted PK and nullability/full-row validation; compatibility checks descriptor identity only, no evolution/migration or broad constraints. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [schema.md](../../../docs/implementation/crates/schema.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [compatibility.contract.md](compatibility.contract.md) · [constraint.contract.md](constraint.contract.md) · [field.contract.md](field.contract.md) · [schema.contract.md](schema.contract.md) · [schema_id.contract.md](schema_id.contract.md) · [schema_version.contract.md](schema_version.contract.md) · [validation.contract.md](validation.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `compatibility.rs`, `constraint.rs`, `field.rs`, `lib.rs`, `schema.rs`, `schema_id.rs`, `schema_version.rs`, `validation.rs`. Exclude from this cell: `evolution.rs`, `migration.rs`. Role: Immutable approved first typed descriptor layout, scoped field/primary/nullability validation, no ALTER/migration/evolution or independent schema ID issuance. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [constraint.contract.md](constraint.contract.md) · [field.contract.md](field.contract.md) · [schema.contract.md](schema.contract.md) · [schema_id.contract.md](schema_id.contract.md) · [schema_version.contract.md](schema_version.contract.md) · [validation.contract.md](validation.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Private fixture facade receives descriptors and exposes pure compatibility/recipe under admitted selector only. SCHEMA-DRAFT1 default-off proposed selector schema-draft1, existing schema g1-v baseline eight roles compatibility,constraint,field,lib,schema,schema_id,schema_version,validation plus exactly evolution,migration. Schema→Types,Core,Error, all existing g1-v defaults off; inherited base55 exact roles and Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. 65 exact source roles; native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external edge or Catalog import. Private draft operations only, no DDL/cutover/backend. Input immutable admitted old/new relation descriptor, expected catalog epoch, independent complete fixture dependency/consumer list with per-consumer versioned requirements. FieldIDs owner-supplied exact identities, no allocation or by-name equality. Scope/profile/stop/grant before inspection, original resource through Core narrow reexport; copies checked measured and charged, complete result once, partial failure cleanup before refund. Validate full field list duplicate IDs/names and exact current typed descriptor. Local class supports same relation, unchanged primary key/constraint/comparator, identical existing field type/nullability/default. New field only nullable/no default, old relational rows use explicit read-Null, not document Missing. Same-ID rename needs matching name-bound consumer alias to same ID and type, stable-ID consumers preserve ordered declared projection. Exact existing normalized names pinned; no new normalization. Closed dependency roster required; unknown not no dependencies. Complete draft stores old/new identity and epoch, field IDs/ordinals, required consumers, no-change alternative, proof obligations. Aggregate strongest class Identity/MetadataRename/RelationalNullableReadDefault/RequiresSeparateTransition. No effect authorization, implicit cast, actual backfill or new rule registry.

Controlling design references: [schema.md](../../../docs/implementation/crates/schema.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [evolution.contract.md](evolution.contract.md) · [migration.contract.md](migration.contract.md).

**REQ-BF30D4ED37B03773E165-R196-01.** Schema facade MUST return no DDL/migration executor or publication capability.

**TEST-BF30D4ED37B03773E165-R196-01 (NotRun; verifies REQ-BF30D4ED37B03773E165-R196-01).** SGL01 admitted positive rename draft, baseline g1-v DDL/nullable-add operation disabled, no writer. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-BF30D4ED37B03773E165-R223-01.** Expose only the exact existing R160 source role set through the new distinct selector. Shared native structural algorithms reuse existing source; volatile-specific methods require original volatile owner permits which must not be issued by the mode3 cell, and neither the compiled module set nor those methods establish mode3 durable authority. The new mode3-only owner interfaces are scoped structural/proposal roles, not recovered root admission.

**TEST-BF30D4ED37B03773E165-R223-01 (verifies REQ-BF30D4ED37B03773E165-R223-01).** Independent d1c-id1 and original G1-V build/test, exact compiled role audit; real mode3 logical mutation, provider and recovery remain NotRun. Actual integrated evidence is recorded separately.


## Revision 235 — Local workspace integration

The previously tested exact schema-draft1 owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides private schema draft and recipe only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.
