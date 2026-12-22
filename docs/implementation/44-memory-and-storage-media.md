---
document_id: "SDB-DOC-41BBB3667BDA6FDA6C14"
title: "Memory-resident workloads, mapped storage and persistent-memory providers"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/44-memory-and-storage-media"
contract_level: 3
design_path: "docs/implementation/44-memory-and-storage-media.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F03","F49","F50","F79"]
prior_document_sha256: "29a92fe39ec6917897fec2581e9e8be295de487f28a182e419f8c99a19796412"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1e832e702eba64a0c9ab31e36b09f7a7942c801bdd49afbf86d048f905659202"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Memory-resident workloads, mapped storage and persistent-memory providers

**Revision 078:** [Memory backing qualification](../../crates/samueldb-platform/src/memory_provider.contract.md) distinguishes immutable lifetime guards from durability.

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Use owned bounded buffers and staged publication for active safe profile. No internal unsafe shim; optional hardware remains unsupported without end-to-end Safe Rust and physical persistence proof.

**F79; G6 extension of F03/F49/F50.** Support memory-resident compute, cache, mmap, spill and persistent-memory adapters without duplicating durability/transaction authority. Adopt proof obligations in [provider qualification](14-storage-provider-qualification.md) and [host qualification](17-hardware-and-deployment-automation.md).
 
MemoryGrant = owning tenant/scope/profile, allocator/provider identity, unit/capacity class, lifetime pin, max retention and allowed spill media. Use checked reserve/allocate/commit/release or explicit resource error; effective runtime bound must be inspectable. Memory-only DB advertises volatile and never durable ACK. In-memory caches are rebuildable, snapshot/policy aware and bounded, never a hidden persistence promise. Pluggable memory providers can be default host allocator, approved device/shared buffer or trusted isolated allocation interface; require zeroization/classification policy where relevant, no arbitrary file/physical mapping or secrets spread.
 
Memory mapping first qualifies read-only immutable files with expected bounds, verified content and pins preventing truncation/reclamation. Writable maps separate explicitly gated provider, never write a published generation in place. Persistent memory write flags require qualified persistence domain, explicit ordering/barrier and recoverable root selection, real hardware/firmware power-cut evidence and no assumption cache-line atomicity exceeds documented limits. Separate safe core from any reviewed host-specific shim or unsafe dependency. Spill is plan-owned temporary media, encrypted for protected scope, quota charged before materializing; cleanup follows cancellation and restart, not from an unverified path. Ensure emergency spill failure refuses operation, not false aggregate results or unprotected fallback.
 
**C-79:** memory-backed restart refuses durable claims, resident-to-spill gives exact parity and cleans pins, truncation of mapped segment refuses safely, unsupported pmem reports capabilities rather than selecting durable, and a genuinely qualified provider survives documented write/barrier interruption. Core format and numeric results match CPU reference across profiles.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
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
