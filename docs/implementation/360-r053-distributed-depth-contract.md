---
document_id: "SDB-DOC-92ADA6E980A0F65479F2"
title: "Canonical hash, ring and exact-time partition routing"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/360-r053-distributed-depth-contract"
contract_level: 3
design_path: "docs/implementation/360-r053-distributed-depth-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08","F31","F32","F77"]
prior_document_sha256: "76c8cddf6955be63072bef0dc96130964a06e494b6d9e6119903f9fae5766e83"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "149181bd89e5642a6b3023c7867eeb2c848108c1327bf195620e62e1a26f902e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Canonical hash, ring and exact-time partition routing

**Revision 053 candidate · F08/F31/F32/F77.** Refines [distributed strategies](master-subdesigns/M19-distributed-strategy-profiles.md), [elastic routing](42-elastic-sharding-and-distributed-query.md), and [fenced range reshaping](275-p028-shard-split-merge.md). These choices map stable logical shards; current replica, placement and security eligibility still gate dispatch.

## Stable bucket mapping

HASH-BUCKET1 hashes exact ASCII domain SDB:HBUCKET1 and NUL, then one canonical CV1 sequence containing registry version, key-codec fingerprint, stable object ID and bytes of canonical typed key in that order. Use SHA-256; interpret the first eight digest bytes as unsigned big-endian and reduce modulo declared positive N. The qualified catalog supplies complete bucket→logical-shard mapping. Reject unknown required codec, absent map entry or N=0 without guessing. Native hash, size or runtime hosts do not alter mapping. Fixture word 9 and N=4 chooses bucket 1; replacing or moving replica endpoints does not change it.

## Catalog-declared ring

RING1 uses the same admitted hash input/word but routes via a distinct map strategy: sorted unique unsigned 64-bit tokens bound to stable logical shard IDs, first token ≥word, otherwise wrap to first. Manifest cannot be empty, contain duplicate tokens or use unapproved automatic token placement. Fixture {10:A,20:B}: 10→A, 11 and 20→B, 21→A. Same duplicate token refuses even with same listed owner.

## Time route derives from stored value

TIME-BUCKET1 binds one exact normalized instant field and versioned origin+positive width in uniform integer ticks. Compute mathematical floor((t−origin)/width), with exact signed arithmetic before conversion, and map [origin+i·width,origin+(i+1)·width) by the catalog. Unmapped/absent/null or unqualified civil time refuses; no implicit server clock or bucket creation. Origin 0,width 10 maps −11→−2, −10 and −1→−1, 0 and 9→0, 10→1. Changes to hash codec, bucket count, token ring or timescale all require a new scope+epoch map with verified fenced migration, never retroactive reinterpretation or dual ownership.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L15: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
