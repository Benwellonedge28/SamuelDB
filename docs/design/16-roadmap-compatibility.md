---
document_id: "SDB-DOC-6CAC57F3AF0D5E63DBE7"
title: "Roadmap, interfaces and capability gates"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/16-roadmap-compatibility"
contract_level: 1
design_path: "docs/design/16-roadmap-compatibility.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "bdfa2c19b46bfc9c18a83592b3c12d2a5cff218b1150035c8115e77493b4a1eb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f21ed757d6549a2da5c4bd0ede5259e51b46ab14e69f6d247802ed0f053005be"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Roadmap, interfaces and capability gates

> **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Freeze no-FFI policy at G0; validate every admitted target/dependency/build path before claiming later feature qualification.

**Status: proposed.** The universal vision is the architecture; “supported” is an evidence-backed per-profile promise.
 
| Gate | Scope | Exit evidence |
|---|---|---|
| G0 | Design | Approve ADRs, authority and profiles; freeze magic/tags/checksums, clock/nonce rules and review license and Safe Rust-only dependency/target policy. |
| G1 | Reference engine | Checked numeric core, canonical data, explicit budgets and deterministic model fixtures. |
| G2 | Durable embedded | Native provider, WAL/MVCC/serial validation, checkpoint/recovery, backup, relational/KV, Rust API and SQL subset. |
| G3 | Standalone | Auth/tenant isolation, TLS, restore, compatibility/export, documented platform support; Vimbai synthetic shadow after gates. |
| G4 | Replicated single shard | Consensus/linearizability evidence, members/shard fencing and operational failover. |
| G5 | Shards, offline, streaming | Epoch moves, geography and bounded CDC, ingest and edge conflict resolution. Gate cross-shard transactions independently. |
| G6 | Expanded platform | Models, accelerator/storage providers, broader bindings, scientific/hybrid profiles and controlled adaptation. |
 
Version file, wire, exported schema, query semantics and extension ABI independently. Avoid arbitrary semantic ceilings while setting finite-resource admission profiles and wire bounds. Declare tested operating systems, file systems and providers, known unsupported outputs and public deprecation windows before publication. Keep logical export as portability and upgrade exit path. Export/restore configuration must identify snapshots, cryptographic format suite and exact numeric policies.
 
Gate decisions require evidence linked to immutable revisions and distinct review of availability, durability, consistency and semantics. Do not claim compatibility beyond a supported range or unlimited operation on finite hardware. No implementation work is contained in this package.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L19: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L17: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L3: literal candidate | Review context |
| Data model | L17: literal candidate | Review context |
| Interfaces | L1: Roadmap, interfaces and capability gates | Review section |
| Behaviour | L3: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L17: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L17: literal candidate | Review context |
| Compatibility | L17: literal candidate | Review context |
| Extensibility | L17: literal candidate | Review context |
| Configuration | L3: literal candidate | Review context |
| Observability | L19: literal candidate | Review context |
| Interoperability | L1: Roadmap, interfaces and capability gates | Review section |
| Compliance | L3: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | L1: Roadmap, interfaces and capability gates | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L19: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L17: literal candidate | Review context |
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
| Scope/interface | L2–22, Roadmap, interfaces and capability gates; L4: > **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Freeze no-FFI policy at G0; validate every admitted target/dependency/build path before claiming later feature qualification. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
