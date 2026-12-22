---
document_id: "SDB-DOC-9CE790458DFB0354B4DB"
title: "Implementation contract: samueldb-schema"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "schema"
contract_level: 2
design_path: "docs/implementation/crates/schema.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["types","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-9CE790458DFB0354B4DB-R149-01","REQ-9CE790458DFB0354B4DB-R149-02","REQ-9CE790458DFB0354B4DB-R196-01"]
test_ids: ["TEST-9CE790458DFB0354B4DB-EFF5EF978D","TEST-9CE790458DFB0354B4DB-R149-01","TEST-9CE790458DFB0354B4DB-R149-02","TEST-9CE790458DFB0354B4DB-R196-01"]
referenced_requirement_ids: ["F14","F15","F36"]
prior_document_sha256: "b27603dd1f3ef2f250dc286cee1bf4da039e688e4436798fd898859ef3fc04d9"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "de0a9f3419d6d4052ae4ced463d1716a96c8e308c839274e6df49f713960aa9d"
paired_requirement_tests: [{"requirement":"REQ-9CE790458DFB0354B4DB-R149-01","test":"TEST-9CE790458DFB0354B4DB-R149-01","status":"NotRun"},{"requirement":"REQ-9CE790458DFB0354B4DB-R149-02","test":"TEST-9CE790458DFB0354B4DB-R149-02","status":"NotRun"},{"requirement":"REQ-9CE790458DFB0354B4DB-R196-01","test":"TEST-9CE790458DFB0354B4DB-R196-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
---

# Implementation contract: samueldb-schema

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** SchemaVersion,FieldDescriptor,Constraint,CompatibilityDelta.
**Behavior:** Validate typed field and constraint definitions and evaluate compatibility; no authority to publish catalog.
**Allowed direct internal dependencies:** [types](types.md), [core](core.md), [error](error.md).
**Feature work:** [F14](../FEATURE-REGISTER.md#f14), [F15](../FEATURE-REGISTER.md#f15), [F36](../FEATURE-REGISTER.md#f36).
**Authority contracts:** [06-catalog-schema-and-constraints](../06-catalog-schema-and-constraints.md).

## Acceptance and failure handling
Null vs missing, checked widening, rename and incompatible collation tests.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-schema/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-schema/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-schema/src/schema.rs` | **schema:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-schema/src/schema_id.rs` | **schema id:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-schema/src/schema_version.rs` | **schema version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-schema/src/field.rs` | **field:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-schema/src/constraint.rs` | **constraint:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-schema/src/evolution.rs` | **evolution:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-schema/src/migration.rs` | **migration:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-schema/src/compatibility.rs` | **compatibility:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-schema/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L1: Implementation contract: samueldb-schema | Review section |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-9CE790458DFB0354B4DB-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Schema is the pure descriptor/field/constraint-definition and directional compatibility authority; consumes typed domain/comparator definitions, scoped core evidence and error contracts. Catalog supplies immutable identity/version/cut and publishes only through Transaction. Migration service alone plans/executes physical backfill/cutover work after admitted inert schema obligations. Owned exports are SchemaVersion, FieldDescriptor, Constraint, CompatibilityDelta under qualified scope.

Controlling and related design paths: [06-catalog-schema-and-constraints.md](../06-catalog-schema-and-constraints.md) · [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../73-d1c-rows-keys-and-reads.md) · [221-p053-restricted-sql-constraints-dml.md](../221-p053-restricted-sql-constraints-dml.md) · [260-p060-sdl-schema-migration-dsl.md](../260-p060-sdl-schema-migration-dsl.md) · [329-r049-schema-and-interchange-contract.md](../329-r049-schema-and-interchange-contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-schema/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-schema/src/lib.contract.md) · [schema.contract.md](../../../crates/samueldb-schema/src/schema.contract.md) · [validation.contract.md](../../../crates/samueldb-schema/src/validation.contract.md) · [constraint.contract.md](../../../crates/samueldb-schema/src/constraint.contract.md) · [migration.contract.md](../../../crates/samueldb-schema/src/migration.contract.md) · [types.md](types.md) · [catalog.md](catalog.md) · [transaction.md](transaction.md).

### Normative behaviour and paired verification

**REQ-9CE790458DFB0354B4DB-R149-01.** MUST enforce initial G1-V/D1C exact creation-only shape and row rules: unique stable fields, exact UTF-8 names, one nonnullable admitted primary key for relation or allowed KV roles, complete ordered values with explicit Null only where nullable, no defaults, ALTER/DROP or extra constraint modes. Validation yields immutable checked metadata/value evidence only; it neither allocates logical IDs nor publishes catalog.

**TEST-9CE790458DFB0354B4DB-R149-01 (NotRun; verifies REQ-9CE790458DFB0354B4DB-R149-01).** NotRun: create relation spec id Integer primary, nullable Decimal note; owner validation qualifies explicit Null row with exact key and rejects omission/wrong key type. Attempt duplicate name or key primary reference not in descriptor; reject before layout. Successful descriptor preflight followed by abort leaves catalog epoch unchanged; compare owner-observed publication counter.

**REQ-9CE790458DFB0354B4DB-R149-02.** MUST keep compatibility/evolution, constraints and migration proof exact to enabled profile, source/target identities, semantic revisions, current scope and owner evidence. Do not silently coerce, change collation, presume FK/unique coverage, or synthesize a default. Additional P053/SDL-MIG1 or broader G2 features require independent gates. Candidate internal edge ceiling remains types/core/error, with scope and resource prerequisites supplied by caller.

**TEST-9CE790458DFB0354B4DB-R149-02 (NotRun; verifies REQ-9CE790458DFB0354B4DB-R149-02).** NotRun: later qualified rename preserves stable field ID but absent required legacy alias blocks name consumer; same-shape comparator change invalidates old ordering proof. Independently test P053 parent-delete versus child-insert serialized decision with no orphan, and stale SDL-MIG1 preflight epoch after another commit refuses cutover. G1-V calls to each optional mode refuse before effects; verify no schema namespace owns publication.

### Applicability and open decisions

No direct dependency on catalog/transaction/model/storage/encoding/migration implementations, no type duplication, no code or format activation. Broader profiles do not inherit success from first-profile shape checks.

**Open before D4:** Concrete interface/feature table, exact active manifest closure, actual independent owner execution evidence, migration and optional predicate/comparator conformance require qualification; D4 remains open.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 196 — Candidate design closure

SCHEMA-DRAFT1 selects local pure descriptor compatibility and concrete field mapping proposal, never cutover. SCHEMA-DRAFT1 default-off proposed selector schema-draft1, existing schema g1-v baseline eight roles compatibility,constraint,field,lib,schema,schema_id,schema_version,validation plus exactly evolution,migration. Schema→Types,Core,Error, all existing g1-v defaults off; inherited base55 exact roles and Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. 65 exact source roles; native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external edge or Catalog import. Private draft operations only, no DDL/cutover/backend. Input immutable admitted old/new relation descriptor, expected catalog epoch, independent complete fixture dependency/consumer list with per-consumer versioned requirements. FieldIDs owner-supplied exact identities, no allocation or by-name equality. Scope/profile/stop/grant before inspection, original resource through Core narrow reexport; copies checked measured and charged, complete result once, partial failure cleanup before refund. Validate full field list duplicate IDs/names and exact current typed descriptor. Local class supports same relation, unchanged primary key/constraint/comparator, identical existing field type/nullability/default. New field only nullable/no default, old relational rows use explicit read-Null, not document Missing. Same-ID rename needs matching name-bound consumer alias to same ID and type, stable-ID consumers preserve ordered declared projection. Exact existing normalized names pinned; no new normalization. Closed dependency roster required; unknown not no dependencies. Complete draft stores old/new identity and epoch, field IDs/ordinals, required consumers, no-change alternative, proof obligations. Aggregate strongest class Identity/MetadataRename/RelationalNullableReadDefault/RequiresSeparateTransition. No effect authorization, implicit cast, actual backfill or new rule registry.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-schema/Cargo.toml.contract.md) · [evolution.contract.md](../../../crates/samueldb-schema/src/evolution.contract.md) · [migration.contract.md](../../../crates/samueldb-schema/src/migration.contract.md).

**REQ-9CE790458DFB0354B4DB-R196-01.** Schema owner MUST keep admitted local planning distinct from DDL and destination activation.

**TEST-9CE790458DFB0354B4DB-R196-01 (NotRun; verifies REQ-9CE790458DFB0354B4DB-R196-01).** SG01 positive identity, rename and nullable read-default, no writer; incompatible dependency proof blocks draft. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
