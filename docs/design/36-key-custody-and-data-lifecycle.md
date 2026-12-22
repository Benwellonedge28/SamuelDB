---
document_id: "SDB-DOC-BDF2FD4F4A156C9BA4A3"
title: "Key custody, protection profiles and data lifecycle"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/36-key-custody-and-data-lifecycle"
contract_level: 1
design_path: "docs/design/36-key-custody-and-data-lifecycle.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "19cb4a0fa7801464bd73b79bb199dafaed83bbf58f2d463bcaf6a04cfbb24242"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99da44fefdd86a08523912c5b1db9f89e042c9d7d8a792210d84a5c961c99b12"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Key custody, protection profiles and data lifecycle
**Status: proposed.** Scope confidentiality/integrity, privileges and retention independently. Data classification, key ownership and approved backups must precede a claim of deletion or tamper evidence.
 
Use a key custodian boundary (offline/local or external trusted service) that returns a scoped operation and audited key version. Data keys are wrapped and protected in metadata; never permit raw export by default. Decrypt only after tenant binding, required policy evidence and authenticated context. Design AEAD around a documented key/nonce allocation invariant (nonce uniqueness under a key), binding immutable file identity, record ordinal, type/purpose and approved scope. After fork/restore, require a fresh key/nonce namespace before writing; no lost-counter reuse. [RFC 5116](https://www.rfc-editor.org/info/rfc5116/) informs the interface; algorithm/toolchain and certified limits remain approval decisions.
 
Keys transition proposed/active/read-only/retired/destroyed with scoped use receipts, recoverability and separation between retirement and physical erase. Rewrap stages new references, verifies availability, then atomically activates. If policy and backup windows require reading old values, keep protected read-only material or refuse operations explicitly. Crypto-erasure is not equivalent to wiping unencrypted or independently copied data. Regulatory/legal retention policies are operator configuration, not automatic legal conclusions.
 
Governance declares creation, purpose, retention, freeze/hold, archival and deletion. Holding a live or archived copy pins the relevant material; deletion produces scoped evidence of what was removed and what remains recoverable in backups/offline copies. Use scoped externally anchored audit checkpoints as tamper evidence, with explicit trustworthy anchor and retention. Never leak plaintext paths/record values through operator tools.
 
## Evidence
Test uninterrupted and failed rewrap, old backups with missing keys, scope mismatch and nonce allocations after clone, rollback and restore. Verify secrets do not appear in trace or open errors. Exercise legal hold and deleted row still present in a retained backup; report incomplete erasure explicitly.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Scope | L1: Key custody, protection profiles and data lifecycle | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L4: literal candidate | Review context |
| Requirements | L4: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L4: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: literal candidate | Review context |
| Interfaces | L4: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L4: literal candidate | Review context |
| State management | L1: Key custody, protection profiles and data lifecycle | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L4: literal candidate | Review context |
| Security | L4: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L11: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L4: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L1: Key custody, protection profiles and data lifecycle | Review section |
| Observability | L10: Evidence | Review section |
| Interoperability | L4: literal candidate | Review context |
| Compliance | L4: literal candidate | Review context |
| Testing | L10: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L10: Evidence | Review section |
| Traceability | L4: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L4: literal candidate | Review context |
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
