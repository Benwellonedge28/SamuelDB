---
document_id: "SDB-DOC-0411C4E5DB5DF6198118"
title: "Draft manifest, WAL chain and verified restore profile"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/32-manifest-and-restore-profile"
contract_level: 1
design_path: "docs/design/32-manifest-and-restore-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "5d814838ea260d79ca105c89e9fdc34e815517f442b36c2bd2639ba21f9d7f73"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1743a060a45842d4c2ad12c982f5e13cbdb2e34872dc112b53302c09429ed16e"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Draft manifest, WAL chain and verified restore profile
**Status: proposed.** Refines F1 [file envelope](23-durable-file-envelope-draft.md), not a frozen binary payload. The manifest persists expected and observed integrity evidence so recovery cannot use object existence as a proxy for acknowledgment.
 
| Manifest group | Required logical fields |
|---|---|
| Identity | Store ID, writer incarnation, generation, parent manifest digest, compatible format features |
| Snapshot | Catalog epoch, checkpoint durable position and timestamp metadata, sorted committed data object table |
| Chain | First retained log segment, sealed predecessor digests, active segment identity and first ordinal, required-prefix lower bound |
| Objects | Kind, object identity, length, exact ciphertext/public-layer digest, key/version reference if encrypted, opening/profile policy |
| Retention & authority | Pin sources, safe reclamation frontier, provider-publish evidence and receipt-lookup coverage |
 
Fence current writer incarnation before selecting a manifest. The qualified provider must supply authenticated or otherwise trusted durable publication evidence under its threat model. For local recoverability, catalog and receipt snapshot are cross-checked against checkpoint coordinates. Detect circular ancestry, missing objects, unrealistic lengths, duplicate keys and wrong scope before decoding frames. The active tail is scanned from a verified starting point to the first incomplete acceptable tail; corrupt retained decisions stop ordinary open. Sealed segments must match declared chain length/digests. Do not require a new manifest update on each commit: acknowledged transactions are verified from durable log; a manifest's snapshot frontier is not the last possible acknowledged transaction. A manifest cannot alone prove that a device which lost a previously acknowledged tail was faithful to its storage durability contract.
 
## Archive and restoration
Backup pins verified checkpoint and needed continuously ordered log. Record lower/upper intended recovery points; timestamp resolution uses a declared mapping, not guesswork from file metadata. Staging preserves original data and stops for digest/key/region failures. Verify read-only data, receipts, indexes and constraints before activating a freshly fenced incarnation. Keep a failure report without plaintext or raw user-record samples. Incremental and differential manifests reference a base and immutable chain; each dependency receives explicit parent, integrity and lifetime validation.
 
## Evidence
Build design fixtures for gaps, corrupted active tail, checksum-valid wrong-owner file, trusted-pointer ambiguity, old manifest plus later ACKs, missing keys, stale writer and broken archive lineage. Restore drills independently measure recovery and compare audited receipts. See [SQLite file format](https://www.sqlite.org/fileformat.html) as a reference for log/checkpoint framing, not a compatibility target.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Scope | L1: Draft manifest, WAL chain and verified restore profile | Review section |
| Ownership | L18: literal candidate | Review context |
| Does not own | L12: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L1: Draft manifest, WAL chain and verified restore profile | Review section |
| Dependencies | L15: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L18: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L12: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L15: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Persistence | L1: Draft manifest, WAL chain and verified restore profile | Review section |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L18: literal candidate | Review context |
| Extensibility | L12: literal candidate | Review context |
| Configuration | L1: Draft manifest, WAL chain and verified restore profile | Review section |
| Observability | L17: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L17: Evidence | Review section |
| Implementation plan | L18: literal candidate | Review context |
| Acceptance criteria | L17: Evidence | Review section |
| Traceability | L12: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L18: literal candidate | Review context |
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
