---
document_id: "SDB-DOC-A9FE8AE9C4535CFAFA57"
title: "P071: online secondary-index qualification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 164
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/208-p071-online-index-qualification"
contract_level: 3
design_path: "docs/implementation/208-p071-online-index-qualification.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A9FE8AE9C4535CFAFA57-R164-01"]
test_ids: ["TEST-A9FE8AE9C4535CFAFA57-R164-01"]
referenced_requirement_ids: ["F18","F52","P071"]
prior_document_sha256: "059a9f9b118eaa1f9aeee08591d17276a2e7d9079e912daf492898e3ba726058"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ab7ced63e16e056b3f4181b0388490119401e901e170c612d6a4211b33c33e1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A9FE8AE9C4535CFAFA57-R164-01","test":"TEST-A9FE8AE9C4535CFAFA57-R164-01","status":"NotRun"}]
---

# P071: online secondary-index qualification

**Revision 070:** [Commit-aligned catch-up](413-r070-online-index-deltas-and-reader-handoff.md) specifies exact deltas, activation and reader lifetime.

**Revision 048:** [Scoped design refinement](322-r048-query-index-contract.md); this takes precedence for its named first profiles only.

**Proposed F18 read-index work under ADI-Q1/F52.** No uniqueness modification, transactional constraint substitution or privilege changes. Proposal binds tenant, exact relation/field IDs, key expression digest, type and comparator/encoding versions, partial predicate and Null rules, schema/policy epochs, expected catalog generation, resource grant. Advisory default; approved controlled policy needed to auto-build or promote.

Proposed → Building → CatchingUp → Validating → Ready → Active, with Rejected/Retired terminal. Pin snapshot S, reserve gap-free committed changes immediately after S and stage hidden entries. Backfill authoritative S, then catch up idempotently via exact commit/mutation identity and old/new key evidence, including deletes. Fence at commit watermark W. Drain through W, then atomically activate coverage metadata and ensure all later writes update the index through qualified transaction path before releasing the fence. If necessary, defer admission while retaining bounded staged state. No new reader sees a partially maintained version.

At W compare full sorted eligible scoped multiset (tenant, canonical key, row ID) against independent snapshot truth, including NULL, duplicate keys, predicate exclusion and exact collation. Counts/samples cannot prove completeness. Only admit snapshots at or after W with full compatible retained version evidence; otherwise use authorized baseline. Index is a candidate source, not policy or sealed proof of presence. Recheck field permissions, scope, publication epoch and relation/slot version when using cached plan.

Gap, resource exhaustion, drift, failed compare or uncertain replay leaves hidden output; resume only with a verifiable checkpoint, otherwise rebuild under fresh generation. Roll back by atomic catalog selection removal and invalidation of dependent cached plans. Pinned readers may finish only while proof and current scope still hold; do not reclaim until snapshot/recovery pins release. Unapproved index never bounds existing reads or rewrites semantics.

Fixtures: delete and key migration during backfill yield exact W truth; equal counts with different row fails; unauthorized tenant cannot resolve index; stale policy cannot publish; pre-W snapshot uses baseline; rollback defers reclamation while authorized reader is pinned.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L1: P071: online secondary-index qualification | Review section |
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


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [index_provider.contract.md](../../crates/samueldb-index-api/src/index_provider.contract.md) · [322-r048-query-index-contract.md](322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](413-r070-online-index-deltas-and-reader-handoff.md).

**REQ-A9FE8AE9C4535CFAFA57-R164-01.** Online qualification MUST remain out of first G1-V. Advisory eligibility cannot begin hidden backfill, reserve deltas, publish an activation generation or modify maintenance constraints.

**TEST-A9FE8AE9C4535CFAFA57-R164-01 (NotRun; verifies REQ-A9FE8AE9C4535CFAFA57-R164-01).** NotRun: A reference read reports private proof eligible while build activation is unavailable; no staged generation or delta reservation appears.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
