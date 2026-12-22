---
document_id: "SDB-DOC-981B130F855C0E9AC047"
title: "Detailed SamuelDB feature specifications"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/features/README"
contract_level: 1
design_path: "docs/implementation/features/README.md"
implementation_path: null
parent_contract: "docs/REQUIREMENTS.md"
parent_basis: "requirement inventory"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F02","F03","F04","F05","F06","F07","F08","F09","F10","F11","F12","F13","F14","F15","F16","F17","F18","F19","F20","F21","F22","F23","F24","F25","F26","F27","F28","F29","F30","F31","F32","F33","F34","F35","F36","F37","F38","F39","F40","F41","F42","F43","F44","F45","F46","F47","F48","F49","F50","F51","F52","F53","F54","F55","F56","F57","F58","F59","F60","F61","F62","F63","F64","F65","F66","F67","F68","F69","F70","F71","F72","F73","F74","F75","F76","F77","F78","F79","F80","F81","F82","F83","F84"]
prior_document_sha256: "157f15f8a61fe6b005a4bea40c018e64fb494ebbf82df7bc5fcb81c840be166a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "11c87ab0da8da8293fd699e2d0e52c31fb03c2f50f9b4ccd3630d09356036f48"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Detailed SamuelDB feature specifications

**Revision 034 supplement:** [F84 multimodal assets](F84.md) adds native media and derived provenance. Earlier IDs are unchanged.

**Revision 023 supplement:** [F83](F83.md) adds the native SDL and shared frontend design; the original 82 detailed dossiers remain unchanged.

**Revision 009:** [Safe Rust policy](../52-safe-rust-and-contract-governance.md) · [531 Rust source/contract pairs](../RUST-CONTRACT-INDEX.md) · [policy reconciliation](../54-safe-rust-policy-reconciliation.md). This is design only; source files remain unimplemented.


> **Revision 009 — [Safe Rust only](../52-safe-rust-and-contract-governance.md).** List C-compatible wire only and evidence-gated storage/media optionality so users cannot read the old promise as active.

 
**Revision 008.** All 82 features have a dedicated implementation dossier. These documents expand earlier umbrella, subsystem, crate and file plans; those prior contracts remain available. The headings cover typed boundaries, functional decisions, safe failures, integration and concrete acceptance scenarios. Implementation remains future work. Use [traceability for the 107-item checklist](../50-detailed-checklist-traceability.md), [cross-feature exercises](../51-cross-feature-acceptance.md), [original register](../FEATURE-REGISTER.md) and [engineering entry point](../00-READ-FIRST.md).
 
| Feature | Candidate gate | Detailed specification |
|---|---|---|
| F01 | G1 | [Database lifecycle and capabilities](F01.md) |
| F02 | G1 | [Budgeted admission and cancellation](F02.md) |
| F03 | G1 | [Platform and volatile reference](F03.md) |
| F04 | G1 | [Error identity, replay windows and digest](F04.md) |
| F05 | G1 | [Big integer](F05.md) |
| F06 | G1 | [Exact decimal, scale and rounding](F06.md) |
| F07 | G1 | [Reduced rational and conversion](F07.md) |
| F08 | G1 | [Canonical typed codec and key ordering](F08.md) |
| F09 | G2 | [Native F1 files and authority slots](F09.md) |
| F10 | G2 | [Chunked large values](F10.md) |
| F11 | G2 | [WAL and replay decisions](F11.md) |
| F12 | G2 | [MVCC, retained versions and savepoints](F12.md) |
| F13 | G2 | [Serializable constraints and conflict](F13.md) |
| F14 | G2 | [Catalog, schema and DDL](F14.md) |
| F15 | G2 | [Relational rows and integrity](F15.md) |
| F16 | G2 | [KV and conditional effects](F16.md) |
| F17 | G2 | [SQL binder/evaluator/optimizer](F17.md) |
| F18 | G2 | [B-tree/hash derived exact index](F18.md) |
| F19 | G2 | [Local backup and PITR](F19.md) |
| F20 | G2 | [Embedded and air-gapped deployment](F20.md) |
| F21 | G3 | [Principal identity and tenant scopes](F21.md) |
| F22 | G3 | [At-rest envelope and key rotation](F22.md) |
| F23 | G3 | [RBAC/ABAC, masking and revocation](F23.md) |
| F24 | G3 | [Server W1, TLS and streaming credits](F24.md) |
| F25 | G3 | [Rust SDK and typed REST adapter](F25.md) |
| F26 | G3 | [Standalone readiness, support and audit](F26.md) |
| F27 | G3 | [Schema/import migration and Vimbai parity](F27.md) |
| F28 | G3 | [Retention, classification and audit evidence](F28.md) |
| F29 | G4 | [Replication log and quorum](F29.md) |
| F30 | G4 | [Peer votes, membership and snapshots](F30.md) |
| F31 | G4 | [Strong and stale read profiles](F31.md) |
| F32 | G5 | [Shard routing epoch and region move](F32.md) |
| F33 | G5 | [Distributed atomic decision and isolation](F33.md) |
| F34 | G5 | [CDC, outbox and backpressure](F34.md) |
| F35 | G5 | [Offline synchronization and scoped merge](F35.md) |
| F36 | G5 | [Bulk/stream ingestion and quality](F36.md) |
| F37 | G5 | [Lineage, metadata, transform provenance](F37.md) |
| F38 | G6 | [Document operations and query](F38.md) |
| F39 | G6 | [Graph and relationship semantics](F39.md) |
| F40 | G6 | [Time series, streaming windows and bitemporal](F40.md) |
| F41 | G6 | [Spatial values and queries](F41.md) |
| F42 | G6 | [Vector, ANN and retrieval](F42.md) |
| F43 | G6 | [Tensor, scientific and specialty profiles](F43.md) |
| F44 | G6 | [BigFloat, interval and complex](F44.md) |
| F45 | G6 | [Symbolic, units, precision and AD](F45.md) |
| F46 | G6 | [Composite/bitmap/full-text indexes](F46.md) |
| F47 | G6 | [Analytics, materialized views and columnar exchange](F47.md) |
| F48 | G6 | [B-tree page and LSM storage](F48.md) |
| F49 | G6 | [Object tiers, compression, dedup and erasure](F49.md) |
| F50 | G6 | [Alternate host and accelerators](F50.md) |
| F51 | G6 | [Merkle proofs and immutable integrity](F51.md) |
| F52 | G6 | [Adaptive intelligence coordination](F52.md) |
| F53 | G6 | [Extension sandbox, provider registry and custom host](F53.md) |
| F54 | G6 | [C-compatible wire and Python, JavaScript, Java, Go interoperability](F54.md) |
| F55 | G6 | [Studio, schema designer, query and observation workbench](F55.md) |
| F56 | G0+ | [Compatibility, CI and evidence register](F56.md) |
| F57 | G6 | [Quantum, HDL, event/spike and robotics data](F57.md) |
| F58 | G3+ | [Packaging, upgrade, version and disaster recovery](F58.md) |
| F59 | G6 | [Cross-model typed queries and joins](F59.md) |
| F60 | G6 | [Alternative wire transports and extended query families](F60.md) |
| F61 | G3 | [Lossless typed interchange](F61.md) |
| F62 | G6 | [Source-aware read-only federation](F62.md) |
| F63 | G6 | [Portable deterministic validators and transforms](F63.md) |
| F64 | G3 | [Independent offline archive verification and import](F64.md) |
| F65 | G6 (optional until qualified) | [Branchable what-if workspaces](F65.md) |
| F66 | G6 (optional until qualified) | [Query and calculation reproducibility receipts](F66.md) |
| F67 | G6 (optional until qualified) | [Durable jobs and compensated workflows](F67.md) |
| F68 | G6 (optional until qualified) | [Temporal, calendar and measurement contexts](F68.md) |
| F69 | G6 (optional until qualified) | [Incremental exact reports and views](F69.md) |
| F70 | G6 (optional until qualified) | [Governed sharing and revocable read access](F70.md) |
| F71 | G6 (optional until qualified) | [Privacy-preserving aggregate releases](F71.md) |
| F72 | G6 | [Native AI data and semantic retrieval](F72.md) |
| F73 | G6 | [Temporal relationship, dependency and recursive engine](F73.md) |
| F74 | G6 | [Specialized adaptive controllers](F74.md) |
| F75 | G4/G6 | [Continuous integrity scrub, verified repair and regional DR](F75.md) |
| F76 | G6 | [Pessimistic transactions, closed nesting and deadlock response](F76.md) |
| F77 | G6 | [Automatic sharding, elasticity and distributed query](F77.md) |
| F78 | G6 | [Geospatial topology and spatial joins](F78.md) |
| F79 | G6 | [Mapped, resident, spill and persistent-memory providers](F79.md) |
| F80 | G6 | [Durable event sourcing and digital-twin state](F80.md) |
| F81 | G6 | [Ecosystem delivery and deterministic documentation generation](F81.md) |
| F82 | G0–G3+ | [Defensive assurance and foundation gate coverage](F82.md) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L10: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L10: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L10: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L10: literal candidate | Review context |
| Serialization | L10: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L10: literal candidate | Review context |
| Interoperability | L10: literal candidate | Review context |
| Compliance | L10: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Detailed SamuelDB feature specifications | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L10: literal candidate | Review context |
| Revision history | L10: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/REQUIREMENTS.md](../../REQUIREMENTS.md). Existing parent precedence and qualification remain controlling.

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
