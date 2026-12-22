---
document_id: "SDB-DOC-2A119F37C5BC006053A6"
title: "Catalog, schema DDL, bitemporal identity and constraints"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/06-catalog-schema-and-constraints"
contract_level: 3
design_path: "docs/implementation/06-catalog-schema-and-constraints.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "bc559e1518f45a8c0243bd077a05bd656ae937fb94f1781a021dba52235ad166"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a3614c33828fcaa0567cb7fc9ccb0d9d56f33bd68e0f5ed7068fb804f429e36f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Catalog, schema DDL, bitemporal identity and constraints

**Revision 082:** [Catalog façade provenance](../../crates/samueldb-catalog/src/lib.contract.md) keeps readable descriptors separate from mutation authorization and commit authority.

**Revision 080:** [Pinned catalog identity](../../crates/samueldb-catalog/src/catalog.contract.md), [schema evolution](../../crates/samueldb-schema/src/evolution.contract.md) and [fenced rollback](../../crates/samueldb-migration/src/rollback.contract.md) separate names, identities, proof and publication.

**Revision 050:** [Scoped design refinement](338-r050-model-operator-contract.md); this takes precedence for its named first profiles only.
**Owners:** catalog/schema/transaction/model. **G2 first:** relational and KV. Use single transactional catalog, no DDL outside commit path.

CatalogSnapshot maps tenant → namespace → named object → stable object/field IDs and descriptors. Canonical name policy for G2: valid UTF-8, byte-sensitive quoted identifiers; unquoted SQL identifiers ASCII-fold to lowercase. Preserve display metadata, not new identity. Resolve normalized uniqueness within namespace. Descriptor contains kind, fields/type IDs/defaults, nullability, primary and unique comparator definitions, constraint IDs, dependency objects, schema epoch and access-policy link. Unknown type/comparator blocks bind. User object IDs are independent of storage object IDs and never recycled.
 
DDL proposes CatalogDelta(expected_epoch, affected objects, new descriptors, dependency constraints, compatibility). Validator checks authorized DDL, old/new type compatibility, dependencies and existing values under authoritative snapshot, then write coordinator revalidates dependencies. Create and metadata-only rename commit atomically; rename preserves IDs. Add nullable field without default returns NULL for missing old relational rows; old document missing stays missing. Add required field with default either eagerly validates and backfills before activation, or publishes a constant checked read default version as declared. Drop is RESTRICT default; optional cascading publishes enumerated affected object changes in one decision. Constraint rename and index rebuild do not change semantic types. Range/column changes requiring rewrite build shadow representation, validate, cut over at catalog CAS, retain old for readers.
 
Non-null and type check staged rows before commit. Unique index is derived assistance: verify authoritative constraints against committed and staged effects with coordinator held; SQL unique nulls are distinct for G2 unless exact mode explicitly enabled. FK check both parent existence and affected reverse references, capture predicates for concurrent deletes. Primary keys not null. Match-simple composite FK skips if any input NULL; RESTRICT default. Named CHECK predicates are deterministic under bound context, evaluated as SQL CHECK (FALSE fails, UNKNOWN passes). DDL and writes use the same transaction and WAL epoch. Schema evolution across bindings never silently interprets a type as another type.
 
Bitemporal profile G6 stores valid interval [start,end) with explicit positive infinity, and recorded coordinate + supersession from commit frontier. Reads declare both or use current snapshot for recorded time. Same logical key can have nonoverlapping valid intervals; overlap only if profile explicitly permits and sort/tie semantics are named. A correction appends a superseding version, does not erase audit history. Enforce retention and current authorization even when reading an old catalog.

## Required tests
Rename/read stale bound plan must reject or rebind; two concurrent unique writers and parent-delete vs child-insert cannot both violate invariants; ALTER requiring rewrite survives midway; no implicit cascade; valid-time boundary matches start not end; changing collation invalidates old plans/index and refuses unavailable provider.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L10: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | L10: literal candidate | Review context |
| Data model | L1: Catalog, schema DDL, bitemporal identity and constraints | Review section |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L12: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L12: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L18: Required tests | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
