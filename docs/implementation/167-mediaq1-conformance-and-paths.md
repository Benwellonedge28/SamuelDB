---
document_id: "SDB-DOC-9FFC88E5D8977CB680E2"
title: "MEDIAQ1 conformance and file plan"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/167-mediaq1-conformance-and-paths"
contract_level: 3
design_path: "docs/implementation/167-mediaq1-conformance-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "0f950cb78fdff24828f2c0398b39004e09eaf9a605abd958c7a91f545daa6716"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c28855317e7b0ffc3c2c086602e54e52c65c176717e9d8268c5c7e051636775f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# MEDIAQ1 conformance and file plan

**Revision 086:** [Scientific and multimodal handoff](417-r086-optional-profile-implementation-handoff.md#science) distinguishes inert descriptors, provenance and qualified exact ranking.

**Reference cases, not engine test results.** Build fixtures with typed collection versions, synthetic immutable asset/revision IDs and independent per-lane permissions. The rank oracle uses exact integers and fractions; expected deployment behavior requires integrated tests of snapshots, provider proofs and the response fence before enabling the profile.

| ID | Fixture | Expected |
|---|---|---|
| Q01 | OCR result A has segment "blue sky"; transcript B has "blue" and "sky" in separate segments; query ["blue sky"]. | A only; no match across the segment boundary. |
| Q02 | A has "café" in precomposed form, B has "cafe" + U+0301; query precomposed. | A only; no implicit normalization. |
| Q03 | Text ordered A,B; vector ordered B,C,A. | Fused B then A then C. B = 1/62 + 1/61, A = 1/61 + 1/63, C = 1/62. |
| Q04 | Text ordered A,B; vector ordered B,A. Canonical IDs A < B. | Equal exact sums; A before B regardless of scan order. |
| Q05 | Add text rank-1 candidate D with denied derivative use and denied source rank visibility. | No output or side effect from D, and full visible ranks remain unchanged. |
| Q06 | A's vector is denied, but approved text matches. | A can appear via text alone; no visible reason or vector contribution. |
| Q07 | Equal dimension, different declared embedding spaces. | Type/profile refusal before scanning; do not silently run text only. |
| Q08 | Original A revision r2 contains no published OCR; r1 has matching OCR. Collection has r2 only. | No text match for A; r1 not silently substituted. |
| Q09 | Policy generation changes after sort, before response admission. | Full result withheld; retryable scope-change error, no hints about old TOP. |
| Q10 | Valid authorized slot descriptor but missing verified content; compare same case after denying the slot. | Integrity error in former case; denied slot not inspected or exposed in latter. |
| Q11 | Text A,C; vector B,C; TOP 1. | C wins with 2/62 against 1/61 for A and B. Precutting lanes incorrectly loses C. |
| Q12 | TOP 0 with unauthorized rank use; resource exhaustion before results committed. | Refusal in both cases, never apparent empty success. |

Fault qualification: inject incomplete snapshot enumeration, concurrent collection slot update, any governing authorization change including grant, mid-plan cancellation, resource exhaustion with otherwise valid candidates, and partial provider restore. Require no ordinary rows on a failed attempt and no mutation of storage or extraction state. Shuffle fixture iteration, independently calculate exact oracle order and compare conservatively advertised optimized plans against the same pinned authorized universe. No inference or private training data is required for conformance; provider/model accuracy remains a separate benchmark. Only bounded synthetic arithmetic and text examples are checked for this revision.

| Planned Rust path | Owner | Companion and responsibility |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/media_search.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md). Carry one exact scoped collection, explicit rank lanes and typed parameters without capability or authority forgery. |
| `crates/languages/samueldb-sdl/src/parser/media_search.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md). Parse SDL-MEDIAQ1 to EOF under negotiated profile. Refuse no lanes, repeated lanes, automatic inference or unsupported selectors. |
| `crates/samueldb-query/src/execution/media_search.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/media_search.contract.md). Enumerate authorized members of one pinned snapshot, rank exact lanes, fuse and gate full envelope at publication. |
| `tests/integration/media_search.rs` | testkit | [Sibling contract](../../tests/integration/media_search.contract.md). Verify scoped OCR and transcript text, cross-modal embeddings, exact fusion and error-without-output under faults. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L22: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L22: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L22: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L22: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L5: literal candidate | Review context |
| Acceptance criteria | L5: literal candidate | Review context |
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
