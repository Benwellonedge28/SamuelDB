---
document_id: "SDB-DOC-C11035803D848008A4AA"
title: "Rust contract: crates/samueldb-schema/src/evolution.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/evolution.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/evolution.contract.md"
implementation_path: "crates/samueldb-schema/src/evolution.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C11035803D848008A4AA-813FFB0E44","REQ-C11035803D848008A4AA-6D2BA34116","REQ-C11035803D848008A4AA-R149-01","REQ-C11035803D848008A4AA-R149-02","REQ-C11035803D848008A4AA-R165-01","REQ-C11035803D848008A4AA-R193-01","REQ-C11035803D848008A4AA-R196-01","REQ-C11035803D848008A4AA-R197-01"]
test_ids: ["TEST-C11035803D848008A4AA-A2E94225D0","TEST-C11035803D848008A4AA-BD8C88C062","TEST-C11035803D848008A4AA-765BC025D7","TEST-C11035803D848008A4AA-R149-01","TEST-C11035803D848008A4AA-R149-02","TEST-C11035803D848008A4AA-R165-01","TEST-C11035803D848008A4AA-R193-01","TEST-C11035803D848008A4AA-R196-01","TEST-C11035803D848008A4AA-R197-01"]
referenced_requirement_ids: ["F14","F15","F36"]
prior_document_sha256: "c4c2272f172382ac821a4ff18f55a7a438ded4e3c09ff059fbe301a726e2a637"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4feca3ef542bfee03656e75b484a03d49393aac85ba7c0ea7e5b42e4bb83445c"
paired_requirement_tests: [{"requirement":"REQ-C11035803D848008A4AA-R149-01","test":"TEST-C11035803D848008A4AA-R149-01","status":"NotRun"},{"requirement":"REQ-C11035803D848008A4AA-R149-02","test":"TEST-C11035803D848008A4AA-R149-02","status":"NotRun"},{"requirement":"REQ-C11035803D848008A4AA-R165-01","test":"TEST-C11035803D848008A4AA-R165-01","status":"NotRun"},{"requirement":"REQ-C11035803D848008A4AA-R193-01","test":"TEST-C11035803D848008A4AA-R193-01","status":"NotRun"},{"requirement":"REQ-C11035803D848008A4AA-R196-01","test":"TEST-C11035803D848008A4AA-R196-01","status":"NotRun"},{"requirement":"REQ-C11035803D848008A4AA-R197-01","test":"TEST-C11035803D848008A4AA-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve complete evolution class matrix including nullability/default/index changes and exact staged dependency closure."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["SCHEMA-DRAFT1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-schema/src/evolution.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/evolution.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Old descriptor, proposed descriptor and compatibility policy → classified metadata-only, read-default or shadow-rewrite change.

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve stable field identity and require an explicit typed transition when comparator or representation meaning changes.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported conversion leaves the original schema in force rather than inferring rounding or a hidden default.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A metadata-only rename preserves FieldID while a change of comparator requires new qualification and invalidates stale bound plans.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Distinguish rename by stable FieldID from a reuse of the name with a new ID. A comparator edition change needs authorized validation and dependent rebuild evidence even when value serialization is unchanged.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input PinnedOldSchema, candidate descriptor and explicit evolution profile; output compatibility/dependency proposal, not active catalog. Compare stable IDs and semantic revisions before projections/conversions; reject unsupported required semantics without updating objects. Fixture: retained-field rename may preserve ID under a qualified profile, while dropping and recreating with same name cannot preserve old bindings.

## Paired interface R092 · Q08

[Integration rule Q08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q08) · [Counterpart](../../../crates/samueldb-schema/src/migration.contract.md).

Q08 producer for schema migration mapping. Produce version-pinned compatibility and dependency proposal only where selected profile admits evolution; identify stable unchanged IDs and explicit separately admissible conversions. Fixture: qualified rename retaining same ID can propose a mapping; drop/recreate with same name does not imply historical compatibility.

## Implementation acceptance R096-QUERY-05

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C05 same visible shape permission boundary. In separately enabled proposal-only evolution profile bind admitted rename retaining stable field F and old version as a reviewed transition. Reuse same target name with fresh field ID plus no explicit conversion/default proof; refuse inferred rename and do not launch executor or catalog commit. Capture descriptor pair and classified proposal or refusal; neither path activates evolution in D1C.

## End-to-end schedule R099-Q03-1

[Implementation schedule Q03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q03) · [Step 2](../../../crates/samueldb-schema/src/migration.contract.md#end-to-end-schedule-r099-q03-2) · [Step 3](../../../crates/samueldb-schema/src/lib.contract.md#end-to-end-schedule-r099-q03-3). Documentary acceptance only; not executed.

Q03/1 compatibility proposal. Under separately qualified proposal-only profile compare source v1 containing field f to v2 retaining f with new display name; preserve stable identity and annotate unchanged value semantics. Control same display name reused under different fresh ID is not a rename; require explicit mapping/qualification. No effect from pure proposal, D1C gate unchanged.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Before accepting proposal-only evolution capture old/new stable identity, descriptor revision deltas and worker/catalog effect counters. Independently classify qualified rename retaining f versus drop/recreate under same display label and unproven mapping. Treating same name as identity, implicit conversion, or any actual cutover/worker launch from the pure proposal blocks signoff; immutable G1-V/D1C unaffected.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use scoped old/proposed layout and qualified compatibility proof from caller to build a private semantic change classification. Preserve stable IDs, distinguish explicit migration from metadata-only proposal, and pass obligations to appropriate migration/catalog owner, not provider executor. Unknown exact conversion, unchanged-name replacement ID or unqualified evolution in immutable mode stops before work dispatch or new descriptor visibility.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A separately approved metadata rename retaining stable field ID may produce immutable compatible proposal. Reusing display name with a fresh ID or changing exact comparator without qualified conversion cannot preserve prior bindings. Drop candidate layout and leave current descriptor unaffected. Retry via explicit checked mapping and owner authority on exact source/target versions, never silencing incompatible change or rewriting old rows implicitly.

## Master clause reconciliation R119 M09-008

[Pinned master clause M09-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L366-L366) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-008). Reviewed-partial; design only, runtime NotRun.

Classify changed CHECK expression, operation dependencies or SQL truth contract as semantic change even if descriptors' display shape matches. A pure compatibility report cannot mark existing rows newly valid without separate qualified validation cover and owner cutover; no reinterpretation of older descriptors by replacing the rule name.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit schema-evolution/migration profiles, not G1-V or first synthetic D1C ALTER/DROP. Block activation until complete exact mapping, legacy descriptor semantics, shadow validation and transaction/catalog expected-generation cutover are independently shown. Read-only pure compatibility proposal may exist separately but cannot change live schema; while gated retain immutable descriptor and reject altered mode.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Produce pure compatibility classification and explicit conversion prerequisites over allowed core/types/error inputs and scoped old/new descriptors. Separate schema analysis from owning migration execution and catalog cutover; no direct worker/storage/cutover dependency to fix failing proposal. Unsupported exact transform or refused scope leaves original descriptor active with no staged backfill by this layer.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under proposal-only authorized later evolution, compare rename preserving stable f to same name reused with new f2. Independent stable-ID mapping classifies former metadata-compatible if otherwise qualified, latter needs separate explicit change proof. Retain source/target manifest and proposal trace, prove catalog generation and worker counters unchanged; immutable G1-V or first D1C cannot use this result as ALTER activation.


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
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/evolution.rs | Review section |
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
| Serialization | L29: literal candidate | Review context |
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
| REQ-C11035803D848008A4AA-813FFB0E44 | 12 | requirement_group |
| REQ-C11035803D848008A4AA-6D2BA34116 | 17 | requirement_group |
| TEST-C11035803D848008A4AA-A2E94225D0 | 22 | evidence_group |
| TEST-C11035803D848008A4AA-BD8C88C062 | 55 | evidence_group |
| TEST-C11035803D848008A4AA-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Inspect pinned old/candidate schema descriptors, approved evolution operation and dependent semantic witnesses, classify metadata-only, admitted read-default or rewrite-required obligations. Return an inert proposal to migration/catalog authority. No direct staging, background job or publication.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [260-p060-sdl-schema-migration-dsl.md](../../../docs/implementation/260-p060-sdl-schema-migration-dsl.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [compatibility.contract.md](compatibility.contract.md) · [migration.contract.md](migration.contract.md) · [schema_version.contract.md](schema_version.contract.md) · [migration.md](../../../docs/implementation/crates/migration.md).

### Normative behaviour and paired verification

**REQ-C11035803D848008A4AA-R149-01.** MUST classify changes by stable IDs and exact qualified prior/successor roles, not display label or field count. Under separately admitted metadata rename, retaining FieldID may preserve unchanged ID-based bindings but name-based dependencies require separate proof; remove and recreate same spelling with a new ID is an explicit identity change. G1-V/D1C creation-only mode does not admit evolution.

**TEST-C11035803D848008A4AA-R149-01 (NotRun; verifies REQ-C11035803D848008A4AA-R149-01).** NotRun: later rename ID 51 label total→subtotal preserves stable ID; compare candidate displayed subtotal with unrelated new ID 91, which cannot reuse old binding. Add name consumer still referring total with no alias; accepted ID projection does not certify old name projection. Repeat both proposals on G1-V and observe Unsupported before scheduling.

**REQ-C11035803D848008A4AA-R149-02.** MUST classify collation/comparator/default/type/rule changes requiring semantic transition, and emit exact revalidation, dependency/index rebuild or rewrite requirements where the selected profile supports them; no implicit widening, rounding, backfill or old-row mutation. Nullable additions in SDL-MIG1 do not retroactively rewrite earlier missing state; full-record compatibility remains independent.

**TEST-C11035803D848008A4AA-R149-02 (NotRun; verifies REQ-C11035803D848008A4AA-R149-02).** NotRun: separately qualified SDL-MIG1 add nullable field ID 64 Text; historical row lacks 64 and remains missing under old version; a strict new full-record decode is not automatically valid. Same-version proposal changing comparator version or retyping existing field is not metadata-only and SDL-MIG1 rejects unsupported retype before work. Catalog epoch unchanged even for valid inert ADD proposal.

### Applicability and open decisions

No persistent history edits, source-row reading, shadow rewrite execution, or direct activation; type conversion and consumer compatibility evidence are external inputs. Runtime and migration authority remain separate.

**Open before D4:** Per-profile eligible transition table and explicit consumer compatibility/mapping contracts still require reviewer approval; all shadow/epoch evidence remains NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [217-p033-document-schema-evolution.md](../../../docs/implementation/217-p033-document-schema-evolution.md) · [260-p060-sdl-schema-migration-dsl.md](../../../docs/implementation/260-p060-sdl-schema-migration-dsl.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-C11035803D848008A4AA-R165-01.** Evolution MUST distinguish metadata-only rename (preserve stable FieldID and semantics) from changed typed semantics, then enumerate exact affected versioned indexes, expressions and bound plans for owning cutover; unknown dependency closure blocks qualifying proposal.

**TEST-C11035803D848008A4AA-R165-01 (NotRun; verifies REQ-C11035803D848008A4AA-R165-01).** NotRun: Rename price display key and preserve FieldID; then change comparator while one path-dependent materialized binding is unresolved; no compatible cutover proposal.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Classify one immutable old/new descriptor pair with a stable FieldID correspondence table. A same-ID rename remains metadata-only only when every relevant typed shape/predicate stays invariant and registered name-bound obligations continue resolving to that ID or an approved staged alias. Add/drop, changed comparator, nullability, default and type each remain independently classified; mixed changes cannot inherit the least restrictive class. List exact affected consumers and generation, with unresolved dependency explicitly blocking readiness.

Controlling design references: [schema.md](../../../docs/implementation/crates/schema.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-C11035803D848008A4AA-R193-01.** Evolution MUST classify the strongest required transition for the whole proposed delta and distinguish stable-ID compatibility from legacy-name compatibility.

**TEST-C11035803D848008A4AA-R193-01 (NotRun; verifies REQ-C11035803D848008A4AA-R193-01).** A rename total→amount retains F12/Integer, but tightens another field F13 nullable→nonnullable. The full delta cannot be certified metadata-only. With a registered legacy total alias to F27, even rename-only fails that consumer obligation; alias F12 with unchanged shape may satisfy it.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve complete evolution class matrix including nullability/default/index changes and exact staged dependency closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

SCHEMA-DRAFT1 default-off proposed selector schema-draft1, existing schema g1-v baseline eight roles compatibility,constraint,field,lib,schema,schema_id,schema_version,validation plus exactly evolution,migration. Schema→Types,Core,Error, all existing g1-v defaults off; inherited base55 exact roles and Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. 65 exact source roles; native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external edge or Catalog import. Private draft operations only, no DDL/cutover/backend. Input immutable admitted old/new relation descriptor, expected catalog epoch, independent complete fixture dependency/consumer list with per-consumer versioned requirements. FieldIDs owner-supplied exact identities, no allocation or by-name equality. Scope/profile/stop/grant before inspection, original resource through Core narrow reexport; copies checked measured and charged, complete result once, partial failure cleanup before refund. Validate full field list duplicate IDs/names and exact current typed descriptor. Local class supports same relation, unchanged primary key/constraint/comparator, identical existing field type/nullability/default. New field only nullable/no default, old relational rows use explicit read-Null, not document Missing. Same-ID rename needs matching name-bound consumer alias to same ID and type, stable-ID consumers preserve ordered declared projection. Exact existing normalized names pinned; no new normalization. Closed dependency roster required; unknown not no dependencies. Complete draft stores old/new identity and epoch, field IDs/ordinals, required consumers, no-change alternative, proof obligations. Aggregate strongest class Identity/MetadataRename/RelationalNullableReadDefault/RequiresSeparateTransition. No effect authorization, implicit cast, actual backfill or new rule registry. Classify exact stable FieldID correspondence (new field, retained, removed). Existing reorder only when registered ordered projection intact by explicit ordinal mapping; unknown consumer alias/compatibility blocks positive result. Same-ID unchanged semantics and qualified alias allows rename; nullable new field admits read-default; type/comparator/default/constraint/drop change RequiresSeparateTransition. Return complete classifications ordered target fields plus removed IDs old order; no new catalog generation.

Controlling design references: [schema.md](../../../docs/implementation/crates/schema.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [migration.contract.md](migration.contract.md).

**REQ-C11035803D848008A4AA-R196-01.** Evolution MUST classify full descriptor delta and preserve complete old consumer obligations.

**TEST-C11035803D848008A4AA-R196-01 (NotRun; verifies REQ-C11035803D848008A4AA-R196-01).** SE01 old total F1 Int, new amount F1 Int and F2 nullable Text; alias total→F1 qualifies nullable read-default draft. Alias F9 fails; changed comparator needs separate transition. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-schema/src/evolution.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SCHEMA-DRAFT1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [schema.md](../../../docs/implementation/crates/schema.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C11035803D848008A4AA-R197-01.** Preserve exact approved role crates/samueldb-schema/src/evolution.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C11035803D848008A4AA-R197-01 (NotRun; verifies REQ-C11035803D848008A4AA-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-schema/src/evolution.contract.md membership and scope SCHEMA-DRAFT1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Selected isolated implementation candidate

SCHEMA-DRAFT1 isolated typed descriptor classification uses existing FieldDeclaration/FieldId/DeclaredType owners, charged aggregate input/work, full uniqueness and primary check, exact independently supplied complete consumer roster/ordered target mappings and same-ID legacy alias. Strongest transition class, old-order removals and complete target-ordered retained/added bindings are charged, cancellation/refusal checked. Actual separate host supplies original Resource grant; SE01 positive rename+nullable and wrong alias/comparator/stale/cancel/short-grant negatives passed, strict selected Clippy and previous Schema tests passed. Scope is synthetic draft, no live catalog/DDL/consumer enrollment.

Actual candidate evidence is recorded separately. All earlier approved roles and full production NotRun status are preserved. The scratch selector and build evidence remain separately recorded, not active workspace or runtime admission.
