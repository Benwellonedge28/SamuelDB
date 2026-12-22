---
document_id: "SDB-DOC-AA4950516269DA7B6161"
title: "Research and Project reconciliation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/26-research-and-project-reconciliation"
contract_level: 1
design_path: "docs/design/26-research-and-project-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "cdafda8d2ac77d2cb5e84affc7d07b27d892c1daafb285a7033a4802d8389837"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "27196e8f314dd3648bc048d6f1ad970d0027eae2514414981977216b9935ad92"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Research and Project reconciliation
**Status: source review and proposed design disposition.** Revision 003 is cumulative. Its research and design are not executable proof.
 
## Source coverage
- [Original scope decision](https://chatgpt.com/c/6af88428-03a4-83ea-85a6-b1833a92aa34?messageId=bbb214d3-23b8-4868-9e97-b59613ff84e9): universal scope, arbitrary numerical capability, native implementation; include architecture, Rust workspace and file plan, interfaces, dependencies, testing and completion criteria.
- [SamuelDB repository at 7f3fa817](https://github.com/Benwellonedge28/SamuelDB/tree/7f3fa81720bb4f64adade9c1f4fef7de55958b6e): recursive inventory rechecked; three files. The full umbrella design matched Git blob 90ea102a5aa79b43906f08d915d2b5142e4158e8. No implementation present at the pin.
- [SamuelDB design discussion](https://chatgpt.com/c/6af88428-03a4-83ea-85a6-b1833a92aa34?messageId=1d524bc3-c90a-49fd-9e25-9877a73f042b): prior VUAD proposal reviewed for candidate features and mapped to single owners; use the final SamuelDB name. Conversation proposals are not approved release guarantees.
- [SamuelDB Project](https://chatgpt.com/g/g-p-6af8902cf71c81918862cee05f56ddb9/project): Project located by title; browser redirected to sign-in. Project-only files, instructions and chat inventory could not be verified. This is not evidence they do not exist. Use the accessible design discussion and verified repository as the basis; reconcile additional Project sources when access becomes possible.
 
## Research and resulting choices
| Primary source | What the reference informs | SamuelDB design choice, not a claim about the source |
|---|---|---|
| [SQLite atomic commit](https://www.sqlite.org/atomiccommit.html) and [file format](https://www.sqlite.org/fileformat.html) | Crash safety depends on storage behavior, journaling and ordering assumptions. | Qualify each provider; pin authoritative manifest and fence generations. Do not adopt SQLite files. |
| [PostgreSQL isolation](https://www.postgresql.org/docs/current/transaction-iso.html) | Snapshot implementation and serializable guarantees are distinct; retry behavior must be explicit. | Declare transaction profile and predicate-validation coverage, not a PostgreSQL compatibility guarantee. |
| [PostgreSQL logical decoding](https://www.postgresql.org/docs/current/logicaldecoding-explanation.html) | A durable cursor may cause repeated messages after a crash, and retention slots can hold WAL. | Bound CDC leases/retention, record cursor frontiers, advertise at-least-once and require repeat handling. |
| [Raft extended paper](https://web.stanford.edu/~ouster/cgi-bin/papers/raft-extended.pdf) | Replicated log, membership transitions and snapshot boundaries. | Qualify one group first, use epochs and majority-backed authority before adding relocation/shared decisions. |
| [Spanner paper](https://research.google/pubs/spanner-googles-globally-distributed-database/) | External consistency has dedicated coordination and time assumptions. | Do not claim Spanner-style real-time guarantees from a timestamp, Raft group or 2PC alone. |
| [FoundationDB paper](https://www.foundationdb.org/files/fdb-paper.pdf) | Deterministic simulation can expose faults in an unbundled database. | Design a scheduler and replayable seeded failures, but still require physical power-cut and restore qualification. |
| [RFC 5116](https://www.rfc-editor.org/info/rfc5116/) | Authenticated encryption interface and nonce requirements. | Bind immutable scope and ensure nonce uniqueness across retries, fork and restore before protected-profile approval. |
| [RFC 8878](https://www.rfc-editor.org/info/rfc8878/) and [Arrow columnar format](https://arrow.apache.org/docs/format/Columnar.html) | Versioned compression framing and bounded interoperable columnar data. | Consider optional codecs/analytics interchange; Arrow decimal types do not replace arbitrary-precision native numeric authority. |
 
## Former VUAD concepts mapped to the current workspace
| Candidate feature group | Proposed owner in SamuelDB | Detailed specification |
|---|---|---|
| Schema discovery, data quality, duplicates, lineage | Ingestion; catalog owns accepted schemas, governance owns classification/retention | [27](27-schema-quality-lineage.md) |
| Automatic differentiation, precision propagation, mathematical provenance | Numeric and typed query operators | [28](28-advanced-numerical-profiles.md) |
| Storage tiers, erasure coding, compression, object stores, dedup | Storage API/provider and governance | [29](29-storage-tiers-and-large-values.md) |
| Full-text, bitmap, temporal, graph and multi-model index | Index providers/query; never independent sources of truth | [30](30-query-and-index-profiles.md) |
| Studio, Schema Designer, Query Workbench, Observability Studio | Tool clients over public CLI/protocol/security APIs | [37](37-studio-and-developer-tooling.md) |
| Neuromorphic, robotics, quantum, HDL and hybrid | Registered types/model/interchange profiles; no new compute engine | [38](38-future-computing-profiles.md) |
| Portability/compatibility, lifecycle, tenant and centralized policy | Current codec/catalog/transaction/security/governance authorities | [31](31-wire-and-capability-profile.md), [36](36-key-custody-and-data-lifecycle.md) |
 
No proposed VUAD name implies a new crate. Fold candidate lineage, quality, policy, tenant, lifecycle, analytics and compatibility modules into the owners above until a measured boundary justifies splitting them.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L33: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L33: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L33: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L33: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L4: Source coverage | Review section |
| Design decisions | L1: Research and Project reconciliation | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L4: Source coverage | Review section |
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
