---
document_id: "SDB-DOC-BEE7EE9494988D0DD506"
title: "Typed query profiles and derived indexes"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/30-query-and-index-profiles"
contract_level: 1
design_path: "docs/design/30-query-and-index-profiles.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BEE7EE9494988D0DD506-R166-01"]
test_ids: ["TEST-BEE7EE9494988D0DD506-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "b51717613a4867028a3017be8000661c31bd1a6ac624dc7ba6ab095e0193adb5"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "85968d524c365742c335c5747d216ba04ad50a1428bf108e6078b154c618fffd"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-BEE7EE9494988D0DD506-R166-01","test":"TEST-BEE7EE9494988D0DD506-R166-01","status":"NotRun"}]
---

# Typed query profiles and derived indexes
**Status: proposed.** Typed IR remains a shared contract across relational, graph, documents, vector/tensor and stream queries; support depends on declared profiles.
 
Each compiled plan binds a catalog snapshot, caller scope, type/comparator versions and exactness class. A mixed row→graph traversal→vector filter remains one authorized plan and result snapshot when declared supported. Graph traversal declares cycle and recursive step semantics. Document operators distinguish missing, JSON-style null and unset. Stream operators expose event-time watermark and late-output policy, ordered commit evidence and replay. Adaptive rewrites may not change errors, privacy or numerical flags. Absent ORDER BY, result order is not promised. Distributed result requires a qualified coherent frontier or explicitly partition-scoped labels.
 
| Provider | Special requirement |
|---|---|
| B-tree/B+ and hash | Declared byte order/comparator; hash collision validated against canonical key equality. |
| LSM and composites | Per-component collation, tie order and tombstone visibility, regardless of compaction. |
| Bitmap | Bind dictionary/generation and snapshot, so stale code assignment cannot become a different predicate. |
| Inverted/full text | Analyzer version and language configuration are part of index identity; stop words, stemming, token positions and scoring documented. |
| Spatial | Candidate bounds qualified per CRS/topology; exact refine where required. |
| Vector | ANN labels recall/metric/profile; exact reference path and policy-safe filtering. |
| Graph and temporal | Snapshot-consistent adjacency, valid/recorded-time scope and direction; verify against authoritative edges/intervals. |
 
Build online via snapshot + change catch-up + transactional catalog cutover. Keep derived data re-creatable; refusal to qualify a provider falls back to an exact compatible scan or explicit unsupported error. Test authorization-safe statistics, full-text changes during rebuild, predicate equivalence, bitmap/catalog stale states and recall parity against exact search. For columnar interchange compare the [Arrow columnar format](https://arrow.apache.org/docs/format/Columnar.html) but declare exact custom types that do not fit fixed-width columns.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Scope | L1: Typed query profiles and derived indexes | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: literal candidate | Review context |
| Interfaces | L4: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L16: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L4: literal candidate | Review context |
| Concurrency | L4: literal candidate | Review context |
| Scalability | L4: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L4: literal candidate | Review context |
| Privacy | L4: literal candidate | Review context |
| Errors | L16: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L4: literal candidate | Review context |
| Serialization | L16: literal candidate | Review context |
| Compatibility | L16: literal candidate | Review context |
| Extensibility | L16: literal candidate | Review context |
| Configuration | L1: Typed query profiles and derived indexes | Review section |
| Observability | L4: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L4: literal candidate | Review context |
| Testing | L16: literal candidate | Review context |
| Implementation plan | L16: literal candidate | Review context |
| Acceptance criteria | L16: literal candidate | Review context |
| Traceability | L1: Typed query profiles and derived indexes | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L16: literal candidate | Review context |
| References | L16: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [361-r053-query-implementation-handoff.md](../implementation/361-r053-query-implementation-handoff.md) · [DEPENDENCY_RULES.md](../architecture/DEPENDENCY_RULES.md).

**REQ-BEE7EE9494988D0DD506-R166-01.** MUST keep typed G1-V reference reads independent of SQL/SDL and index provider activation, and bind optional advice to original comparator/scope/cut without changing the reference semantics or admitting spill.

**TEST-BEE7EE9494988D0DD506-R166-01 (NotRun; verifies REQ-BEE7EE9494988D0DD506-R166-01).** NotRun: Inject an index suggestion from a stale cut for a nullable exact typed filter. The already admitted reference path produces its independently expected output without building/opening any index.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
