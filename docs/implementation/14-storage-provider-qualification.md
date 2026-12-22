---
document_id: "SDB-DOC-C7CFD3C62B473A4236BD"
title: "Provider implementation profiles and authority tests"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/14-storage-provider-qualification"
contract_level: 3
design_path: "docs/implementation/14-storage-provider-qualification.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "f2a197846e84ba53809b98041318c8092a3c23f872cf457cce4ea0167e7a5aef"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d31842802f2367f851b1b6c6825dca1b37a7d4765a579fb53ded32721abe8282"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Provider implementation profiles and authority tests

**Revision 087:** [Storage implementation files](418-r087-portability-operations-implementation-handoff.md#storage) define qualification, cancellation, namespace barriers and retirement without new physical formats.

**Revision 082:** [Provider export boundaries](../../crates/samueldb-storage-api/src/lib.contract.md) and [freshness evidence](../../crates/samueldb-recovery/src/protected_authority.contract.md) explicitly prevent constructing authority from readable bytes.

**Revision 080:** [Expected-root publication](../../crates/samueldb-storage-api/src/transaction.contract.md), [B-tree routing checks](../../crates/samueldb-storage-btree/src/node.contract.md) and [extent reuse](../../crates/samueldb-storage-native/src/free_space.contract.md) now specify distinct generation and reachability checks.

**Revision 052:** [Scoped design refinement](351-r052-native-physical-evidence.md); applies only to the named first profiles.

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Use qualified standard safe buffered read/write/sync interfaces; disable mapping, direct PMEM or OS feature whenever a Safe Rust implementation is unavailable.

**Owners:** storage API and named providers. A provider reads/writes physical bytes and reports durability capability; only transaction publishes committed visibility.
 
| Provider | First qualified implementation | Mandatory checks |
|---|---|---|
| Memory (G1) | Ordered map of immutable generation/value blobs, copy-on-write snapshot handles, deterministic reference Store read/write/publish | Refuse durable flag; reference differential fixtures, budget exhaustion, order and generation checks |
| Native (G2) | F1 append-only immutable segments + WAL + A/B manifest authority; exact positioned reads and qualified sync | Device/fs lock/rename/sync and core crash cases, stale writers, missing chunks |
| LSM (G6) | Immutable sorted runs, memtable visible only through transaction, level manifest and compaction on approved bounds | Stable comparator, preserve winning/tombstoned state under pinned snapshots; checksum/interrupt tests |
| Page B-tree (G6) | Copy-on-write page tree with verified root generation, configured page frame bound and immutable high-level records | Split/merge with root crash before publication, range cursor snapshot and history; old root pins |
| Columnar (G6) | Derived immutable stripes, field ID/type/version, validity bitmap, checked offsets and tagged wide values | Arrow interoperability where lossless, exact vectorized results, filter/refine semantics, stripes not independent committed truth |
| Object/tier (G6) | Immutable objects with key by store/generation and qualified CAS current manifest; no authority from list results | Missing or delayed object, revalidation before moving authority, restore/residency |
| Compressed (G6) | Profile-selected Zstandard version, per-frame before encryption, store uncompressed lengths; reject dictionary not authorized for this scope | Bounded decompression/window/CPU, wrong dictionary/checksum, abort without partially applying |
| Encrypted (G3+) | P1 cryptography with per-object fresh key, manifesto scope, AEAD first then decode | Qualified key custody, nonce/crash invariants, protected staging and redacted errors |
| Erasure/archive (G6) | Operator-supplied M,N and failure domains; manifest contains matrix/profile, verified fragment IDs, exact payload digest | Reconstruct only with verified minimum; additional lost fragments return Unavailable; do not substitute for WAL consensus |
| Memory map / persistent-memory (G6) | Enable only with a compliant Safe Rust provider and proved flush/order semantics; otherwise use buffered I/O or Unsupported | Power cuts, mapping bounds/process privilege, no unsafe shim, exact file format parity |
 
Tier transitions use stage/verify/publish/retire. Compaction creates a new deterministic merged segment with version horizon fixed before building, checks count/hash and atomically publishes under validated manifest. Budget jobs by tenant and protect old-generation readers/backup/WAL floors. Triggered compaction or memory pressure may pause, never switch to volatile or drop snapshots silently. Admission covers power and I/O assumptions on edge/mobile. For initial native profile, recommend no mmap and no compression by default. Optional provider must pass shared tests, even if file layouts differ.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1: Provider implementation profiles and authority tests | Review section |
| Does not own | L1: Provider implementation profiles and authority tests | Review section |
| Requirements | L28: literal candidate | Review context |
| Invariants | L28: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L28: literal candidate | Review context |
| Determinism | L28: literal candidate | Review context |
| Resource safety | L28: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L28: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: Provider implementation profiles and authority tests | Review section |
| Acceptance criteria | L28: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
