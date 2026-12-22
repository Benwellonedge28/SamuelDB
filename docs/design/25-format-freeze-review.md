---
document_id: "SDB-DOC-F883507349CA6C7150D0"
title: "Format and recovery freeze review checklist"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/25-format-freeze-review"
contract_level: 1
design_path: "docs/design/25-format-freeze-review.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F883507349CA6C7150D0-R166-01"]
test_ids: ["TEST-F883507349CA6C7150D0-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "ed48727b41338ad998125359ee6c057a7a50e95716a43657ec603eb3b07e7af7"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "655c22869bb7c660ed9d3409ab365fbca201ad30a31e7b2cbd08d73103851572"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-F883507349CA6C7150D0-R166-01","test":"TEST-F883507349CA6C7150D0-R166-01","status":"NotRun"}]
---

# Format and recovery freeze review checklist
**Status: proposed.** Revision 002 resolves candidate framing and failure behavior, not repository implementation or acceptance. Review draft CV1, F1 and the crash matrix together; approve each contract independently.

| Freeze gate | Proposed candidate | Required evidence / owner |
|---|---|---|
| Exact numbers | Minimal unsigned magnitude, sign, normalized decimal and rational; lexical scale separate | Encoding and numeric owners: parse/encode goldens and independently recomputed vectors. |
| Record bounds | Typed value frames and file frames have independent resource/transport ranges | Platform/resource owners: malformed input tests and explicit refusal of unsupported oversized output. |
| Durable publication | Immutable file generations, qualified publish barriers, WAL decision before visible ACK | Storage/transaction owners: fault insertion at every boundary and media-specific proof. |
| Format integrity | CRC32C for structure; independently approved authenticated envelope for protected profiles | Security owner: cryptographic suite, failure behavior and key/nonce lifecycle review. |
| Compatibility | Reject unknown required features; selective skip only when a registry says safe | Protocol/format owners: independent minor/major and profile compatibility matrices. |
| Backup/restore | New writer epoch, verified manifest chain and named recovery point | Operations owner: restoration drill, RPO/RTO evidence and explicit quarantine route. |
| Remaining G0 | Manifest payload schema, larger-than-one-frame value chunking, migration path, feature registry and crypto | Reviewers: record alternatives, draft vectors, required evidence and an accepted or superseding ADR. |
 
These documents supersede only unspecified format details in Revision 001 for candidate development. They do not remove models or reduce the product scope. Existing repository files remain untouched. Verification of this revision means rendered Markdown paths and ZIP integrity, not running a database engine.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L14: literal candidate | Review context |
| Scope | L14: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | L14: literal candidate | Review context |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L14: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L1: Format and recovery freeze review checklist | Review section |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L1: Format and recovery freeze review checklist | Review section |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | L14: literal candidate | Review context |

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
| Failure/recovery | L2–17, Format and recovery freeze review checklist; L5: &#124; Freeze gate &#124; Proposed candidate &#124; Required evidence / owner &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [22-canonical-value-profile-draft.md](22-canonical-value-profile-draft.md) · [23-durable-file-envelope-draft.md](23-durable-file-envelope-draft.md) · [39-release-readiness-traceability.md](39-release-readiness-traceability.md).

**REQ-F883507349CA6C7150D0-R166-01.** MUST keep separately proposed mode/format variants and exact vector qualification distinct from an approved format freeze. Candidate vectors do not alter preserved profile bytes or authorize fallback based on recognizable framing.

**TEST-F883507349CA6C7150D0-R166-01 (NotRun; verifies REQ-F883507349CA6C7150D0-R166-01).** NotRun: Mode3 archive 1.1 candidate vectors pass an independent document check, while runtime suite remains NotRun. Do not freeze registry or accept the 1.1 body in a legacy 1.0 qualification.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
