---
document_id: "SDB-DOC-EE88938640EED297713D"
title: "SDKs, transport, compatibility and extension interfaces"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/12-interfaces-extensions"
contract_level: 1
design_path: "docs/design/12-interfaces-extensions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "602b0b81adaaa4c3dd682f528977f5b71fab73e2a0f501f6708720d9a344aa27"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bfbfc33c31b328352701dbd89cdf9e83e1f0fd535ccbc7c29d57d736826223ca"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDKs, transport, compatibility and extension interfaces

> **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** C compatibility means versioned network or local IPC wire only. No native linkage, raw pointers, native allocator boundary or internal FFI exemption.

**Status: proposed.** All entry points share typed value, query, authorization and transaction contracts.
 
Rust interfaces cover open, begin, bind/execute, next batch, commit, abort and resolve outcome. Handles have explicit lifetime and scoped cancellation. Driver framing uses independent versions, bounded length and handshake capability intersection. Unknown required features reject. Streaming exposes flow control and terminal status; expiry, retry and receipt lookup are explicit. REST uses opaque tenant-bound cursors and tagged exact numeric strings/bytes, never lossy JSON numbers. Rust first, then C, Python, JS/TS, Java and Go process clients via supported W1/REST exact-type interoperability. No native ABI, in-process FFI or unsafe shim; unavailable providers remain disabled.
 
SQL subset and divergence matrix ship together. Embedded host owns process lifecycle. Rules for plugin install and manifest version ranges, capabilities and deprecation are separate from SDK/API support policy. Extensions cannot alter equality, physical truth, transaction outcomes or policy. Termination releases budget and owned resources. Air-gapped tools must support pinned manifests.
 
Track storage, protocol, logical export, query semantics and extension ABI compatibility independently. Read-only open never silently rewrites bytes. Declare tested old/new pairs; do not guarantee downgrade through an irreversible write. Portable logical export and tested restore/migration are the exit paths.
 
## Evidence
Run protocol golden vectors, feature-intersection checks and typed round trips beyond native double limits across drivers. Exercise partial frames, malformed decoding, canceled streams, expired cursor, old/new versions and retry after lost response.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Scope | L7: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | L3: literal candidate | Review context |
| Design principles | L3: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: SDKs, transport, compatibility and extension interfaces | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | L7: literal candidate | Review context |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Reliability | L7: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Persistence | L7: literal candidate | Review context |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L1: SDKs, transport, compatibility and extension interfaces | Review section |
| Extensibility | L1: SDKs, transport, compatibility and extension interfaces | Review section |
| Configuration | L9: literal candidate | Review context |
| Observability | L13: Evidence | Review section |
| Interoperability | L1: SDKs, transport, compatibility and extension interfaces | Review section |
| Compliance | L3: literal candidate | Review context |
| Testing | L13: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L13: Evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L7: literal candidate | Review context |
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
| Scope/interface | L2–13, SDKs, transport, compatibility and extension interfaces; L4: > **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** C compatibility means versioned network or local IPC wire only. No native linkage, raw pointers, native allocator boundary or internal FFI exemption. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
