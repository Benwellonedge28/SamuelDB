---
document_id: "SDB-DOC-27E9B3A1E657C1390B2D"
title: "EXTRACT1: independent conformance cases and file plan"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/162-extract1-acceptance-and-file-plan"
contract_level: 3
design_path: "docs/implementation/162-extract1-acceptance-and-file-plan.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "7683e961982ddcc1660fb9c7034202a1c8b021f8151363f8537f3ded617551b9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "007199ac1f162ab909a8e28a69c20b569845453bcf75f3036fe6cf1a7838010b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# EXTRACT1: independent conformance cases and file plan

**Specification examples, not runtime evidence.** Evaluate the listed results against a small oracle with exact integer arithmetic and synthetic scope/evidence. Provider qualification must later reject unbounded decoding; verify cancellation, filesystem and network isolation with the deployed sandbox; and measure accuracy/coverage on declared modality, language and noise/layout classes using curated labeled fixtures. Version fixture sets and publish error definitions; a signed result does not satisfy correctness criteria. Do not use real private material for baseline tests.

| Case | Input | Expected validation |
|---|---|---|
| E01 | Text A + U+1F600 + e + U+0301; select [1,2) | Exactly one emoji; not UTF-8 bytes or UTF-16 units. |
| E02 | OCR page 640×480; rectangle [0,640)×[0,480) | Accepted; x end 641 rejects, never clamps. |
| E03 | Transcript [0,48000) at 48000 ticks/s; [12000,24000) and [18000,30000) cues | Both valid independently; intervals overlap, no merge; exact first cue endpoints 1/4 and 1/2 seconds. |
| E04 | Attempt gen 8 receives staged reply from gen 7 | No staged result; current attempt unchanged. |
| E05 | Same operation key and scope, new input revision | Conflict; original receipt unchanged. |
| E06 | Source revoked after private stage, before commit | No result publication; private cleanup pending under policy. |
| E07 | Publication committed, reply lost, then retry same intent | Exactly one result and original receipt. |
| E08 | Publish/cancel race | Cancel-first suppresses output; publish-first yields original result, cancel reports terminal state; no delete. |
| E09 | Claimed processed [0,100) with [0,40) and [50,100) only | Reject undeclared gap [40,50); explicit unreadable gap prevents complete claim. |
| E10 | Correct annotated text from "ab" to "axb" | New representation spans only; old [1,2) still points to "b" in old representation. |
| E11 | Restore queued job from archive | Remains inert until separately authorized reactivation. |
| E12 | Two tenants upload identical bytes; second requests first's result | Scoped nondisclosing refusal; no cache-hit proof or result existence. |

Runtime fault plan: inject interruption before and after queue commit, during lease claim, after private result persistence but before stage advance, before durable publish, after durable publication but before response, during revocation, and after withdrawal but before cleanup. On restart compare observed results, current rights, attempt generation and audit receipts against the same serial history. Stage-only bytes are never visible; terminal branches never publish again. Independently test stale signed replies, configuration drift, invalid UTF-8, bad coordinate evidence, byte/output/CPU exhaustion, retention holds and overlapping review policy. Use qualified providers only, and require zero unexplained mismatches with the deterministic checks before a profile can be offered.

| Planned Rust path | Owner | Companion and responsibility |
|---|---|---|
| `crates/samueldb-ingestion/src/media_extract_job.rs` | ingestion | [Sibling contract](../../crates/samueldb-ingestion/src/media_extract_job.contract.md). Admit exact source intent and resource budgets; persist attempt state and advance leases by CAS. Only accept registered processor profiles. |
| `crates/samueldb-model/src/media/extraction_result.rs` | model | [Sibling contract](../../crates/samueldb-model/src/media/extraction_result.contract.md). Validate canonical OCR/transcript envelope, source binding, selector geometry/time, coverage and typed immutable text. No decoding, policy or truth authority. |
| `crates/samueldb-model/src/media/review.rs` | model | [Sibling contract](../../crates/samueldb-model/src/media/review.contract.md). Validate review/correction events, exact-scope references and active review overlap; transaction and security remain authorities. |
| `tests/integration/media_extraction.rs` | testkit | [Sibling contract](../../tests/integration/media_extraction.contract.md). Exercise EXTRACT1 provenance, budget, revocation and recovery cases with synthetic worker replies, then qualify real processors independently. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L20: literal candidate | Review context |
| Requirements | L3: literal candidate | Review context |
| Invariants | L20: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L3: literal candidate | Review context |
| Determinism | L20: literal candidate | Review context |
| Resource safety | L20: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L3: literal candidate | Review context |
| Recovery | L20: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | L3: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L3: literal candidate | Review context |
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
