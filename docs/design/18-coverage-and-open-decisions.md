---
document_id: "SDB-DOC-162CA2F59D60AAA6CC2A"
title: "Source baseline, coverage and decisions still open"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/18-coverage-and-open-decisions"
contract_level: 1
design_path: "docs/design/18-coverage-and-open-decisions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "57018bef99099a476ad893cb148e0c50fddfa09e36035089bb179f4644ada7cd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99c66ea07d87a307be6d5fffcf84749851905be91f99ef9818051cdfa6999b5c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Source baseline, coverage and decisions still open

> **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Close as explicitly prohibited, including optional/development/test features; record absence as unsupported and use qualified safe or wire-only substitute.

 
## What was reviewed
[SamuelDB main at 7f3fa817](https://github.com/Benwellonedge28/SamuelDB/tree/7f3fa81720bb4f64adade9c1f4fef7de55958b6e) contained three files:
 
| File | Git blob at baseline | Treatment |
|---|---|---|
| README.md | a5d0a44333a820b638525191531165f13cbe63be | Kept; docs index is additive. |
| LICENSE | 0ad25db4bd1d86c452db3f9602ccdbe172438f52 | GNU AGPL v3 text; untouched. No licensing or repository visibility change is authorized by the documentation task. |
| SAMUELDB-DESIGN.md | 90ea102a5aa79b43906f08d915d2b5142e4158e8 | Existing 88,921-byte parent design; retrieved in full and verified by Git blob hash. Kept in place. |
 
No Rust workspace, build/test evidence or existing implementation was found on that pinned tree. This package adds Markdown specifications under docs and security and a formal-methods design note. It does not modify existing files. The operating scope remains universal, arbitrary-precision and native Rust. The section-35 path register preserves the blueprint, including later and optional capabilities; its rows do not claim those paths exist. The archive index is navigable without the repository.
 
## Reconciliation
| Existing umbrella design | Detailed coverage |
|---|---|
| I–II vision and architecture | foundations, authorities, deployment profiles, resource policy |
| III–IV models and numeric | type/collation, model interoperability, exact and approximate contexts |
| V–VII storage and query | formats, WAL/recovery, MVCC, optimizer/index providers, durable qualification |
| VIII–IX adaptation/distributed | guarded adaptation, local/cluster/sync/shard boundaries, CDC/ingestion |
| X–XII security/ops/ecosystem | policy, keys, backup/restore, tenant, SDK/API/extension compatibility |
| XIII–XIV hardware/future/correctness | hardware qualification, non-classical data profiles, deterministic reference, formal and failure evidence |
| XV–XX workspace, testing, production | path register, authority owners, ADRs, conformance milestones and verification |
| XXI–XXIV Vimbai, product and decisions | consumer-only integration, funding-neutral capability staging, independent profiles, no changed license or commercialization commitment |
 
Native provider first is a proposed narrowing of the initial release, not removal of B-tree, LSM or columnar providers. Arbitrary precision does not override budget limits. Long-term universal profiles do not imply compute implementations for quantum, HDL or AI, automatic physical portability, unlimited capacity, zero-loss promotion, exactly-once external effects, or a single worldwide release.
 
## Blocking decisions before implementation freeze
- Approve exact file-format fields, required feature flags, magic/tag registry, integrity and AEAD suite/nonce coordination; maintain compatibility vectors.
- Certify initial OS/filesystem/drive combinations and approved compliant crypto profiles. Native FFI remains prohibited; use Safe Rust alternatives or leave unsupported profiles disabled.
- Define license/distribution policy for consumer bindings with the currently selected license left intact here; choose public compatibility/deprecation windows and what is supported at G2/G3.
- Approve issue-sized feature profiles and business requirements. Benchmark thresholds, hardware bounds and RPO/RTO must be selected with operators, then measured.
- Validate repository visibility separately before any PR if privacy remains the objective; this archive records no external action.
 
## Primary references used as design inputs
- [On the design and assumptions of atomic commit, SQLite](https://www.sqlite.org/atomiccommit.html): reference for why filesystem sync, media and crash assumptions must be explicit. SamuelDB does not adopt SQLite's file format.
- [Write-Ahead Logging, SQLite](https://www.sqlite.org/wal.html): reference for the distinction between durability modes, checkpointing and provider-specific operating constraints.
- [In Search of an Understandable Consensus Algorithm, Ongaro and Ousterhout](https://www.usenix.org/conference/atc14/technical-sessions/presentation/ongaro): replicated log/membership reference; not a proof for SamuelDB.
- [RFC 8949](https://www.rfc-editor.org/info/rfc8949/): deterministic format considerations motivate an explicit numeric representation; no CBOR compatibility claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Scope | L3: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L32: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L36: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L34: literal candidate | Review context |
| Concurrency | L31: Blocking decisions before implementation freeze | Review section |
| Scalability | L29: literal candidate | Review context |
| Performance | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L29: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | L36: literal candidate | Review context |
| Errors | L3: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Extensibility | L3: literal candidate | Review context |
| Configuration | L34: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Interoperability | L3: literal candidate | Review context |
| Compliance | L3: literal candidate | Review context |
| Testing | L3: literal candidate | Review context |
| Implementation plan | L15: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Source baseline, coverage and decisions still open | Review section |
| Design decisions | L17: Reconciliation | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L3: literal candidate | Review context |
| References | L1: Source baseline, coverage and decisions still open | Review section |
| Revision history | L3: literal candidate | Review context |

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
