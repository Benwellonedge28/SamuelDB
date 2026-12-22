---
document_id: "SDB-DOC-B2AD0B77E03093A25F79"
title: "D1 format implementation lanes and provider qualification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/69-g2-binary-provider-qualification"
contract_level: 3
design_path: "docs/implementation/69-g2-binary-provider-qualification.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "1efc42f421301ac9891b0ef176babaea9f9ca6674d092adc04a0e41a07e4c1e9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b4efb28819cd81b3ae24087a79f59b51fae2b44df217526f80510ffd2a02c54f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# D1 format implementation lanes and provider qualification

**Revision 019 follow-on:** [D1C provider admission](89-d1c-safe-provider-and-fencing.md) and [qualification dossier](92-d1c-provider-qualification-dossier.md) specify required evidence for a named target. No new D1 bytes.
**Design only.** Byte vectors are checked references, not a product qualified on a filesystem. Keep [Safe Rust policy](52-safe-rust-and-contract-governance.md) controlling: no unsafe/native FFI or unreviewed dependencies. Use the previously planned paths and their contracts, and reject unsupported modes rather than adding a second authority.
 
| Work lane | Planned owner seam | Evidence required before claiming support |
|---|---|---|
| Bootstrap identity / pointer | [native manifest companion](../../crates/samueldb-storage-native/src/manifest.contract.md), platform provider and [database open](../../crates/samueldb-core/src/database.contract.md) | Exact Store.meta/CURRENT decode and digest/identity checks; checked range/no stale writer, interrupted pointer behavior under real qualified filesystem. |
| Framing, coding and terminal outcomes | [encoding validation](../../crates/samueldb-encoding/src/validation.contract.md), [WAL record](../../crates/samueldb-wal/src/record.contract.md) and [transaction commit](../../crates/samueldb-transaction/src/commit.contract.md) | Independent endian, CRC, digest and negative frame matrices; durable duplicate resolution and never-known outcome not reported as proven. |
| Checkpoint and retention | [checkpoint](../../crates/samueldb-checkpoint/src/checkpoint.contract.md), [WAL validation](../../crates/samueldb-wal/src/validation.contract.md) and [recovery validation](../../crates/samueldb-recovery/src/validation.contract.md) | Full object/pin/receipt-window evidence; manifested abort-only segments retained until safe; never discard incompatible catalog data. |
| Recovery/reopen and verified restore | [crash](../../tests/integration/crash_recovery.contract.md), [backup restore](../../tests/integration/backup_restore.contract.md) | Fault schedule and physical readiness measured separately; new writer, receipts, typed state, isolated scope and no re-emitted intent. |
 
Filesystem evidence: verified medium and OS/build ID, exclusive fence under two eligible writers, atomicity scope (same qualified directory/filesystem), file barrier followed by parent metadata/directory barrier, supported rename/replace, concurrent readers consistently pinned and failure behavior. Verify if host explicitly cannot provide a guarantee. Media/adapters must refuse any critical gap under D1 durable mode; no plaintext fallback for protected volumes, and memory-only remains separately advertised volatile. Repeat setup on a genuinely different physical provider only with its own proof. Run controlled cut/drill with synthetic records and approved test hardware, not production systems.
 
Remaining explicit/non-floating decisions: approval of the candidate binary assignment before stable public compatibility; catalog semantic descriptor version and coverage for production kinds; supported OS/fs/device combinations validated by evidence; qualified cryptographic providers/profile required for protected customer data. D1 leaves incompatible hosts disabled. Test setup can use mock faulting I/O as named test tool, never a production provider or a fake durable ACK. No new planned Rust paths in this package.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L4: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | L4: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L4: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L4: literal candidate | Review context |
| Errors | L4: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L1: D1 format implementation lanes and provider qualification | Review section |
| Compatibility | L4: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L13: literal candidate | Review context |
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
