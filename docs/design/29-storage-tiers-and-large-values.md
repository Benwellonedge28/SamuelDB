---
document_id: "SDB-DOC-533F28214F9AC53C7DF2"
title: "Storage tiers, immutable chunks and alternate layouts"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/29-storage-tiers-and-large-values"
contract_level: 1
design_path: "docs/design/29-storage-tiers-and-large-values.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "9b835d5dc4ce67514cae73e5f8a955e9f392b7ef3068151adb6096fbfe2fe4ac"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "42d968f417b61d74198dd18796c376a53c17171623157870d20abc8690b3e4b1"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Storage tiers, immutable chunks and alternate layouts

> **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Require Safe Rust provenance & transitive build gating as well as media proof before advertising; disable when unsupported.

**Status: proposed.** One data/commit authority across hot native, archive and optional object/storage providers. Only certified native segments are in the first durable profile.
 
## Large values and placement
Large logical value descriptor names canonical type/codec, bounded chunk format, exact total length, order/count policy, content digest and scope. Stream/check bounds incrementally before materializing. Stage chunks under fresh generation and publish reference only after all required chunks verify. Missing chunk fails read; do not return false EOF or silently reconstruct an approximate value. Reachability GC follows committed manifests and backup/cursor leases. Uncommitted or abandoned uploads remain in a bounded cleanup namespace.
 
Use policy-authorized placement plan: verify source version → copy → verify length/content/crypto scope → atomically switch authoritative mapping → defer reclamation until readers and backup pins retire. Object providers specify durability evidence, compare-and-set behavior, minimum region policy and documented stale/inconsistent-list handling; object listing cannot establish authority. Hot/slow routing exposes latency/backpressure and failures without reducing precision or retention.
 
## Layout policies
Row stores for updates, columnar structures for analytics, hybrids as independently validated projections. Compress per frame/provider with version, dictionary scope/checksum and decompression budget; expose when compressed ciphertext and cross-tenant comparison are prohibited. Deduplication is within approved cryptographic and policy scope only: tenant identifiers or shared digests must not disclose object presence. Erasure coding is a future archival provider, with declared M-of-N fragments, independent failure domains, verification and reconstruction tests; it does not replace WAL quorum or commit. Persistent memory/mmap providers must qualify their own flush semantics.
 
## Evidence
Test chunk gaps, duplicates, expiry, root mismatch, mixed precision, invalid compression limits, cold-store outage and abandoned staging. Corrupt a fragment and reconstruct only from a qualified set. Verify migration can't leave two authoritative replicas, and retention covers archived descendants. See [SQLite atomic commit](https://www.sqlite.org/atomiccommit.html) for storage assumption discipline and [RFC 8878](https://www.rfc-editor.org/info/rfc8878/) for optional compression reference.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L8: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: literal candidate | Review context |
| Algorithms | L10: literal candidate | Review context |
| State management | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Performance | L10: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L3: literal candidate | Review context |
| Reliability | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L1: Storage tiers, immutable chunks and alternate layouts | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Extensibility | L13: literal candidate | Review context |
| Configuration | L8: literal candidate | Review context |
| Observability | L15: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L3: literal candidate | Review context |
| Testing | L15: Evidence | Review section |
| Implementation plan | L3: literal candidate | Review context |
| Acceptance criteria | L15: Evidence | Review section |
| Traceability | L10: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L13: literal candidate | Review context |
| Open issues | L3: literal candidate | Review context |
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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
