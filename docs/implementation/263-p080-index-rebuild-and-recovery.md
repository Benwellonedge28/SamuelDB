---
document_id: "SDB-DOC-0B3E26ED603438896579"
title: "P080: fenced index rebuild and recovery"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 164
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/263-p080-index-rebuild-and-recovery"
contract_level: 3
design_path: "docs/implementation/263-p080-index-rebuild-and-recovery.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0B3E26ED603438896579-R164-01"]
test_ids: ["TEST-0B3E26ED603438896579-R164-01"]
referenced_requirement_ids: ["F18","F74","P080"]
prior_document_sha256: "1b97654003546ba8441e8b068de8c7801750dc48d1830461d6aa1364868efab8"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2c97430276a43257480c0ec9a165b8aa2d740602f0680e9ec5d684cfc93d643a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-0B3E26ED603438896579-R164-01","test":"TEST-0B3E26ED603438896579-R164-01","status":"NotRun"}]
---

# P080: fenced index rebuild and recovery

**Revision 070:** [Index generation handoff](413-r070-online-index-deltas-and-reader-handoff.md) separates voluntary replacement from integrity quarantine; no constraint replacement enabled.

**Revision 059:** [Scoped design refinement](399-r059-advisory-index-contract.md); applies only to the named candidate profiles.

**F18/F74 candidate.** Rebuild binds tenant/index ID, expected generation, descriptor, qualifying snapshot and recovery reason. Integrity authority detects/verifies fault; catalog owner fences unusable generation and invalidates new cached plan admission. Read may use exact authoritative scan after qualification. If index is required to enforce uniqueness or constraints, write needs an independently certified constraint path, otherwise refuse affected writes—not bypass.

Rebuild hidden generation from pinned cut, replay gap-free authoritative changes through verified watermark, independently verify exact keys/row membership/duplicates and visibility, then CAS current catalog generation after durability barriers. Bound space/CPU/log retention. Resume only verified scoped stage/checkpoint. Incomplete history or unprovable crash state restarts from newly admitted cut, not continued stale index. Reclaim old only after readers/recovery pins and failed-state evidence release.

Fixtures: stale worker publication refuses; identical counts with wrong keys fail exact comparison; crash mid-rebuild never exposes staging; missing qualified constraint path rejects inconsistent writes; valid exact scan enables authorized read without using corrupt index.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: P080: fenced index rebuild and recovery | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L1: P080: fenced index rebuild and recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L1: P080: fenced index rebuild and recovery | Review section |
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
| Failure/recovery | L2–14, P080: fenced index rebuild and recovery; L8: **F18/F74 candidate.** Rebuild binds tenant/index ID, expected generation, descriptor, qualifying snapshot and recovery reason. Integrity authority detects/verifies fault; catalog owner fences unusable generation and invalidates new cached plan admission. Read may use exact authoritative scan after qualification. If index is required to enforce uniqueness or constraints, write needs an independently certified constraint path, otherwise refuse affected writes—not bypass. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [index_error.contract.md](../../crates/samueldb-index-api/src/index_error.contract.md) · [index_scan.contract.md](../../crates/samueldb-index-api/src/index_scan.contract.md) · [322-r048-query-index-contract.md](322-r048-query-index-contract.md).

**REQ-0B3E26ED603438896579-R164-01.** First G1-V MUST treat unavailable/adversely classified index evidence as non-activation; not schedule rebuild, repair, quarantine mutation, recovery promotion or reclamation; keep exact reference query dependencies independent.

**TEST-0B3E26ED603438896579-R164-01 (NotRun; verifies REQ-0B3E26ED603438896579-R164-01).** NotRun: Inject a stale descriptor and a planned provider defect observation into private advice; no provider or repair action occurs and authorized reference output is unchanged.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
