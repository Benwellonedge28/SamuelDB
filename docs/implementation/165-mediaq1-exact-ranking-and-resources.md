---
document_id: "SDB-DOC-BDE70C50CE058E871D7B"
title: "MEDIAQ1 exact reference ranking and budgets"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/165-mediaq1-exact-ranking-and-resources"
contract_level: 3
design_path: "docs/implementation/165-mediaq1-exact-ranking-and-resources.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BDE70C50CE058E871D7B-R196-01"]
test_ids: ["TEST-BDE70C50CE058E871D7B-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "14ed8a696062a1f64bb488d550a84869e43ca1f4218e73d3e24bf3f9319c518a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22c89c2fa5fc75706ea824fa92aeb380b48abeabe04c8e52a6e3eeecbdb63164"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-BDE70C50CE058E871D7B-R196-01","test":"TEST-BDE70C50CE058E871D7B-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-MEDIAQ1-fusion-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# MEDIAQ1 exact reference ranking and budgets

Use a coherent pinned catalog, data and derived-slot snapshot. Authorize each member's search visibility and each requested lane before evaluating it. Admit only independently authorized lanes; an absent, withdrawn, unreviewed (when not eligible), or denied lane contributes nothing. An otherwise eligible revision can still match through another independently permitted lane. For a visible and authorized slot, missing bytes, corrupt schema/digest, inconsistent versions or incomplete coverage proof for the authoritative enumeration fail the query; never silently skip an integrity failure as ordinary absence. A recorded extraction coverage gap is not an enumeration gap; the stored text can match, but no claim about unobserved media is made.

1. **Text order:** Score = number of distinct query terms found at least once. Count only occurrences wholly inside one authorized eligible segment of the exact stored representation. Do not concatenate spans separated by a coverage or policy boundary; a match cannot cross a segment boundary. Multiple occurrences and overlapping authorized segments do not increase a term's weight. Text score 0 is not a text-lane candidate. Sort decreasing score, then ascending canonical revision key.
2. **Vector order:** Compare eligible embeddings by increasing exact squared L2 as in [SDL-V1](133-sdl-v1-reference-scoring-and-ranking.md); tie by ascending canonical revision key. Each eligible vector candidate joins the list even if its distance is large. Threshold semantics are not part of this edition.
3. **Publication order:** For one lane, return its order. For two lanes, union both complete ordered lists and sum one exact rational contribution `1/(offset + one_based_rank)` per list membership. Absent lane contributes zero. This profile fixes the protocol version's offset at 60, not a capacity limit. Sort decreasing sum, then by lexicographic comparison of each canonical opaque `(AssetID, RevisionID)` component in that order. No iteration-order dependence. Apply TOP only after fusion. This is a deterministic adaptation of [reciprocal rank fusion](https://cormack.uwaterloo.ca/cormack/cormacksigir09-rrf.pdf) using a particular local policy-filtered universe, not an accuracy claim about any modality.
4. **Exact arithmetic:** Use shared checked arbitrary-precision Integer and Rational operations and limb accounting. Compare fractions by exact cross products, not by decimal rendering or machine floats. Counter growth and exact comparator work are charged to the existing resource service.

Reference plans use a complete, scoped snapshot enumeration. Top-K per lane then fusion is not equivalent; completeness proof must cover the exact scoped collection and slot values before early termination is admissible. V1 starts with a full linear enumeration and stable sorting; no index is required. Qualify optional cached masks/indexes separately or bypass them. Charge cardinality, policy evaluations, scalar comparison work, vector operations, provenance reads, rational carries, sorting, memory, and serialization before release. Choose a deterministic full in-memory plan for the initial edition; no implicit spill, truncated membership, rank rounding or hidden fallback under budget exhaustion. A qualified spill plan may be added under separate custody and equivalence tests. No caller-visible partial results or per-lane progress.

Permission filtering precedes both rank assignment and fusion, so a denied item cannot push a visible candidate down a lane. A corrupted authorized slot is an integrity error; unavailable policy is a query failure, not permission to silently use older grants. Cancellation before response admission yields no result. Storage traversal order or score ties cannot change output IDs or order.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L12: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L10: literal candidate | Review context |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L1: MEDIAQ1 exact reference ranking and budgets | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L10: literal candidate | Review context |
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


## Revision 196 — Candidate design closure

QUERY-MEDIAQ1-fusion-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Complete finite synthetic eligible revision pairs unique canonical (AssetID,RevisionID), one explicitly supplied text slot and/or vector slot per requested lane with declared eligible state; no real collection or review authorization claim. Require fixture permission for each selected lane and rank output. Narrow text terms finite exact distinct nonempty Unicode scalar sequences stored as caller-owned inert typed Terms list; no nested Value, tokenizer, casefold or normalization. For eligible checked segments, count distinct terms whose entire literal scalar sequence occurs in at least one single segment (bounded direct substring compare), score positive only; repeated occurrences/overlapping segments don't increase distinct term count. Do not match across segment boundaries. Vector lane uses approved MODEL-VEC1-l2-pure Integer squared L2 matching exact space; eligible vectors all rank, missing/ineligible lane contributes none; corrupt eligible slot fails, no silent skip. Sort complete text list descending exact count then ascending canonical pair, vector ascending exact score then pair, independent lane ranks start1. For both lanes compute exact owner Rational 1/(60+r) for each membership, absent zero; canonical pair union, sum exact contributions, sort descending fraction via checked exact comparator, tie ascending pair. TOP after complete fusion; one-lane preserves that lane order. k=0 complete binding, zero ranking. Return pair identities only, no raw terms, scores, snippets, counts or embedding metadata. Charge all lane enumeration, scalar compare, limbs, retained rank arrays and fused scores; no top-k pretruncation, approximate score, implicit fallback or live provider.

Select separate default-off query-mediaq1-fusion-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/media_search.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [media_search.contract.md](../../crates/samueldb-query/src/execution/media_search.contract.md).

**REQ-BDE70C50CE058E871D7B-R196-01.** The selected QUERY-MEDIAQ1-fusion-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-BDE70C50CE058E871D7B-R196-01 (NotRun; verifies REQ-BDE70C50CE058E871D7B-R196-01).** Terms [ab,xy]; r1 segments [ab,xy] score2 and vector rank2, r2 [ab] score1 and vector rank1: pair reciprocal scores tied 1/61+1/62 order by smaller canonical pair r1. r3 segments [a,b] does not match ab; eligible vector rank only contributes one fraction. Duplicate term or corrupt eligible slot refuses. Top1 only after full fusion. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-MEDIAQ1-fusion-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
