---
document_id: "SDB-DOC-25DC071DC8A97D5F3977"
title: "P073: adaptive lossless compression"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/224-p073-adaptive-lossless-compression"
contract_level: 3
design_path: "docs/implementation/224-p073-adaptive-lossless-compression.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F52","F74","P073"]
prior_document_sha256: "1f87b53da1f112e27e8bd5f5467d31c644770f6593071e3c3920893efc66bd9f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2d6a7a8efbf4fd13a6b4e1abb98677c054ba92123a6a39a5b0753c5455803f53"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P073: adaptive lossless compression

**Revision 059:** [Scoped design refinement](397-r059-adaptive-storage-contract.md); applies only to the named candidate profiles.

**F52/F74 candidate.** Storage may choose separately registered lossless Safe Rust codec/version for a new block; use tenant-local bounded aggregates and explicit net savings/work rules. Missing evidence or nonpositive savings selects identity only when permitted by policy. A physical descriptor binds codec/version, scoped optional dictionary identity, exact declared decoded length and canonical plaintext digest; profile authentication covers the descriptor. Decoder must know lengths and prove capability before allocation. P1R1 and already allocated formats that prohibit compression remain unchanged; enabling compression requires a separately qualified framing/format descriptor.

Charge encoding workspace, compressed/decoded bytes, work budget and provenance. Decode exactly to admitted length, reject bombs by enforcement, unknown dependency, inconsistent digest, trailing data or malformed stream before any logical exposure. Never try other decoders after error or downgrade protected profile. Verify all required readers/restorers and hold dictionary dependencies under pinned snapshots/backups; no sharing across tenant. Rewrite verifies exact canonical decoded bytes and publishes physical successor atomically without changing logical revision or prematurely deleting recoverable copy.

Fixtures: random bytes select qualified identity; large decoded expansion refuses before exceeding allowance; legacy restore codec missing blocks activation; crash before rewrite keeps old reader valid; foreign dictionary unresolvable. Runtime codec dependency and benchmarks remain open.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L7: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L5: literal candidate | Review context |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L5: literal candidate | Review context |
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
