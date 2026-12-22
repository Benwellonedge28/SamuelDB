---
document_id: "SDB-DOC-FAEF7984C9EFF2D58986"
title: "Canonical encoding, file formats and storage"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/04-formats-storage"
contract_level: 1
design_path: "docs/design/04-formats-storage.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "32ca47383f2afd3d81fd8a8f54fa7645cb2919e7493e1d3501751e95552253e8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "650ff9c47193dc93728d00ef639b39cc283cc970aeb634ca092bc526d2fb4403"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Canonical encoding, file formats and storage

> **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Make mapped media optional and gated on both Safe Rust and actual qualified flush/ordering; standard safe buffered/positional I/O remains baseline.

**Status: proposed.** Encoding owns logical bytes; storage owns physical layout. First durable provider: append-only native segments plus checkpoint; memory provider is a reference with no durable claim. B-tree, LSM and columnar providers are gated alternatives, not alternative authorities.

## Draft format profile
Distinct magic for segment, WAL, manifest and export; fixed little-endian header fields for version/length/feature bits/file incarnation. Canonical value frames are length-delimited and tagged; shortest varints only; validate UTF-8, reject duplicate map keys and order canonical map keys by explicitly defined bytes. Stable tags, exact offsets, magic bytes, checksum suite and golden vectors remain format-freeze work. Logical serialization is not index sorting. Checksum covers stored bytes except its own slot; AEAD authenticates encrypted bytes with typed associated data. Unknown critical features reject before modification; optional features skip only when their contract permits.

Segments carry incarnation, range, length, generation and digest. Write new private temporary files, verify and sync, atomically replace the manifest on qualified providers, then issue the required directory/metadata barrier. Reference only durable verified objects. Retain old manifest and segments while recovery, backups, snapshots or CDC have pins. Positional I/O uses checked bounds and quotas. mmap, persistent memory and object storage require separate durability proof; never assume atomic rename or barriers exist across providers.
 
## Evidence and failures
Crash after each write, sync, replace and directory barrier. Reopen to either an allowed complete generation or a clear corruption error; never silently truncate a required committed region. Exercise full disk, torn writes, stale metadata and sync failure. Compare golden format bytes across architectures and releases. Migrations are explicit and retain export/restore escape routes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L7: Draft format profile | Review section |
| Ownership | L8: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L10: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: literal candidate | Review context |
| Algorithms | L13: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Evidence and failures | Review section |
| Reliability | L12: Evidence and failures | Review section |
| Recovery | L10: literal candidate | Review context |
| Persistence | L1: Canonical encoding, file formats and storage | Review section |
| Serialization | L1: Canonical encoding, file formats and storage | Review section |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | L3: literal candidate | Review context |
| Configuration | L7: Draft format profile | Review section |
| Observability | L12: Evidence and failures | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L3: literal candidate | Review context |
| Testing | L12: Evidence and failures | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Evidence and failures | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Evidence and failures | Review section |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | L13–16, Evidence and failures; L14: Crash after each write, sync, replace and directory barrier. Reopen to either an allowed complete generation or a clear corruption error; never silently truncate a required committed region. Exercise full disk, torn writes, stale metadata and sync failure. Compare golden format bytes across architectures and releases. Migrations are explicit and retain export/restore escape routes. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
