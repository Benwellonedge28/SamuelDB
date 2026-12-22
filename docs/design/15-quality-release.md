---
document_id: "SDB-DOC-DE00AF25B198BDA2C4A2"
title: "Correctness, verification and production release criteria"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/15-quality-release"
contract_level: 1
design_path: "docs/design/15-quality-release.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "2bc9b3e11baa44bbaa55953f7a73af329182b25f93b11c37362361bd83f477e3"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "df55a2257763a7e717abb16669f08661c2320ad29a5fd1cf26199036b8c791b1"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Correctness, verification and production release criteria

> **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Record absence across effective release/test/build closure; reject unsafe/FFI or unknown/unverified scope, gate on validated manifests and artifact evidence.

**Status: proposed; no executable conformance evidence.** Certify per profile, not as one universal production-ready claim.
 
- Foundations: independent numeric oracle, resource properties, comparator/encoding golden bytes, scalar/vector equivalence and checked bounds.
- Durable local: history oracle for requested isolation, process/OS/power-cut cases, injected partial writes/rename/sync faults, replay equivalence, isolation failures and actual restore. Specify the OS, filesystem and drive settings for evidence.
- Interfaces: differential semantics, parser and wire fuzzing, upgrade/rollback, ACL/tenant tests behind every path including backup, CDC and extension denial. Corpus and failed seeds are reproducible; CI keeps skip distinct from pass.
- Distributed: small formal models for commit/replay and replication/reconfiguration, randomized history checking under partitions, restore and stale leader fencing. Benchmark with same consistency and durability across options.
- Release: immutable artifact digest/source commit, signed provenance, dependency pin/lock, SBOM, capability matrices, operational playbook, incident owner, residency settings and recovery drill evidence. Approval of repository documentation does not satisfy a runtime gate. Independent review before production financial or protected workloads.
 
Measure workload metadata, precision lengths, result digest, count, p50/p95/p99, resource/cost footprint and recovery time. Publish measured deployment bounds and false/unsupported claims explicitly. Candidate Rust dependencies must be reviewed for maintenance, supply chain, license and Safe Rust-only closure and no native FFI; no dependency version chosen without a lock and review. Model invariants in a separate verification workspace, retaining the approved assumptions alongside counterexample seeds.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Scope | L3: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L11: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L3: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | L10: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L3: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Persistence | L8: literal candidate | Review context |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L9: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Interoperability | L9: literal candidate | Review context |
| Compliance | L3: literal candidate | Review context |
| Testing | L1: Correctness, verification and production release criteria | Review section |
| Implementation plan | L3: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L3: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L3: literal candidate | Review context |
| Open issues | L13: literal candidate | Review context |
| References | L3: literal candidate | Review context |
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
| Acceptance evidence | L2–16, Correctness, verification and production release criteria; L4: > **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Record absence across effective release/test/build closure; reject unsafe/FFI or unknown/unverified scope, gate on validated manifests and artifact evidence. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
