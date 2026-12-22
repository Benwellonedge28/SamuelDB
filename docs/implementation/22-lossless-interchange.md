---
document_id: "SDB-DOC-8B569FD50E58E89F0003"
title: "Lossless interchange and exact type mappings"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/22-lossless-interchange"
contract_level: 3
design_path: "docs/implementation/22-lossless-interchange.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F61"]
prior_document_sha256: "f0120c47e160b3e82ba11d85246efa76543c20ccfcc21168a818703245e0eb8d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7faf58414852bf9d92e0091d06c2efe06515794ad439e6fae60b41134af1810e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Lossless interchange and exact type mappings

**Revision 058:** [Scoped design refinement](392-r058-sync-status-contract.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](371-r055-transfer-tool-contract.md); applies only to the named candidate profiles.
**Feature F61. Gate G3 after qualified exact types, catalog/export snapshots, and verified import.** Read [core API](02-core-api-identities.md), [numeric algorithms](05-numeric-algorithms.md), [schema](06-catalog-schema-and-constraints.md), and [archive verification](25-independent-archive-reader.md). Encoding, catalog/schema and migration retain their respective authorities. An adapter is not allowed to create a new equality rule, transaction engine or implicit cast.

## Modes and adapter obligations

| Mode | Rule |
|---|---|
| ExactLogical (default) | Preserve supported logical values, schema and declared metadata. Abort on a mapping gap before publication. |
| ExactWithCompanion | When the primary carrier cannot express a typed value, preserve exact type/bytes and metadata in a cryptographically bound companion. Only claim lossless for the verified *pair*, never for the main file alone. |
| ExplicitConversion | Require an approved conversion plan with exactness markers, scope, intended rounding and reject report. Label resulting artifacts converted and not strict-round-trip. |
| Inspection | Read schemas/manifests and report legal capability gaps without publishing data or evaluating untrusted extensions. |

Adapter surface: Describe(source_version, feature_set) → MappingCapabilities; Plan(source_schema, destination_capabilities, mode) → MappingPlan{scope, version, exact fields, required companions, gaps, limits, digest}; Export(approved_plan,pinned_snapshot,destination) → ExportReceipt; DryRunImport(candidate, expected_plan_digest) → ValidationReport; Apply(validated_plan, destination, scoped operation key) → ImportReceipt; Compare(left_manifest,right_manifest,mapping_version) → scoped equivalence report or explicit incomparable. The mapping plan binds canonical codec, schema fingerprints, exactness mode, codec/comparator versions, source/dest authorities and supported data transformations. Writers cannot treat representation conversion as authorization. Do not automatically contact an external destination; user/operator approval supplies connector scope, target and credentials.

## Mapping requirements

- Integers, decimals and rational values: intact digits, type identity and explicit precision context. A numeric equality test alone does not verify equivalence. Carry decimal coefficient/exponent plus declared or record-specific presentation scale when part of schema/value contract. Never encode through host double. An exact 1/3 stays a typed numerator/denominator, not a truncated decimal.
- Time: transmit instant, precision and timezone identifier when part of source contract; carry actual offset and disambiguation/fold where needed, along with version of interpreted rules where recorded. An offset alone is not a timezone identity. If only offset/UTC can be conveyed, use exact companion or reject. Do not infer timezone from host location.
- Preserve null vs absent, empty bytes vs empty text, custom type/version/codec fingerprint, collation/comparator version, stable object/field identities, checked constraints, ordered relationships and explicit audit/history coverage. External DDL that lacks a constraint class must not be reported equivalent just because it stored rows. Derived indexes are rebuildable, not compared as data.
- Document logical mapping and invalid values per carrier. [Arrow ADBC](https://arrow.apache.org/adbc/current/faq.html) can carry typed columnar values through adapters; ordinary fixed-precision decimals or stripped extension metadata cannot prove exactness for wide decimals/rationals. CSV and ordinary JSON are convenience carriers only unless a verified companion/typed envelope supplies every missing semantic. Never present “looks the same in a spreadsheet” as proof.
- Spooled companions index stable scope/object/field/key+revision, digest over source canonical row and exact typed field bytes. Names derived from ordinals or exact manifest IDs. Reject duplicate row/field IDs, stale or mismatched companion, missing required columns and unauthorized extra scope. Bind mandatory metadata, plan and companions into the archive manifest; do not trust comments/metadata from a remote adapter as instructions.

## Phase and failure behavior
Pin repeatable source or explicitly declare limited inspection; export schema/coverage first, traverse stable identity order, stage and verify every object, compare final digests and atomically publish complete export manifest. Import stages into a new qualified target namespace/incarnation, validates consistent mapping, a full graph of referenced data and final protection scopes, then publishes or aborts as one documented cut. A previously published destination is never overwritten by a failed round trip. Precommit failures include UnsupportedMapping, Inexact, MissingCompanion, Tampered/Corrupt, InvalidSchema, PolicyDenied and BudgetExceeded; return proof of any committed cut only after authoritative result. Replay same scoped key/digest safely; changed bytes refuse. For an incomparable scope or missing history, certificate cannot report equal.

**Acceptance U-61:** export and import exact 1/3, 12.30 with scale 2, >2^53 integer, a timezone fold, explicit null and absent field, a referential constraint and unknown optional custom type. Test lost sidecar, lossy mapping refused and unauthorized scope. Verified import must preserve the authorized canonical logical digest and report any semantic difference before publish.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L17: literal candidate | Review context |
| Requirements | L19: Mapping requirements | Review section |
| Invariants | L21: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L27: Phase and failure behavior | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L17: literal candidate | Review context |
| Resource safety | L28: literal candidate | Review context |
| Security | L17: literal candidate | Review context |
| Errors | L27: Phase and failure behavior | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L6: literal candidate | Review context |
| Compatibility | L17: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L21: literal candidate | Review context |
| Acceptance criteria | L30: literal candidate | Review context |
| Traceability | L17: literal candidate | Review context |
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
| Failure/recovery | L28–33, Phase and failure behavior; L29: Pin repeatable source or explicitly declare limited inspection; export schema/coverage first, traverse stable identity order, stage and verify every object, compare final digests and atomically publish complete export manifest. Import stages into a new qualified target namespace/incarnation, validates consistent mapping, a full graph of referenced data and final protection scopes, then publishes or aborts as one documented cut. A previously published destination is never overwritten by a failed  […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
