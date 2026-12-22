---
document_id: "SDB-DOC-EDF68FB3F0137AFA69C9"
title: "EXTRACT1: review, correction and withdrawal"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/161-extract1-review-corrections-and-retention"
contract_level: 3
design_path: "docs/implementation/161-extract1-review-corrections-and-retention.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "736c2e5e5f271da393524f9157b61fdd8bc4cd49057eeb83fe990ab83d973ac6"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fe764b0b0e3a3987dc3df666c35d98fd82d37bdf54ed6f5fdfcba73e5877ae9c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# EXTRACT1: review, correction and withdrawal

**Revision 068:** [Current-source slot publication](410-r068-current-media-derivative-generations.md) specifies downstream embeddings when OCR is corrected.

A machine output is a permanent provenance event subject to retention, not confirmed truth. An authorized review records a claim about one exact result and selector set. `ReviewResult` requires an exact result ID/digest, review policy version, reviewed selectors, decision, reviewer identity and an idempotent operation key. Reviewer discovers the candidate under current result and source visibility; publication requires separate review permission. Policy may separate producer, reviewer and releaser. No auto promotion from confidence, processor signature or repeated consensus.

| Event | Effect |
|---|---|
| Machine publication | Immutable result with unreviewed status; consumers must request a view they are authorized to read. |
| Accept selected spans | Append an exact-scope acceptance event. Unreviewed spans remain unreviewed. Whole-result acceptance requires full result identity and explicit scope; it does not convert coverage gaps into observations. |
| Reject | Append scoped rejection and remove those selectors from the accepted view at the event cut. Keep historical evidence as retention and access allow. |
| Correct | Append a distinct human-derived representation and selectors pointing to the original source and reviewed parent; store exact original/new digest and supersession reason. No editing old text, shifting scalar offsets or reassigning to newer media by guess. |
| Withdraw | Append withdrawal and fence ordinary view/search visibility. Preserve only evidence required by hold/retention. Reinstate only by a separate authorized event where policy allows. |

Current view binds the exact source revision and typed representation. For conflicting authoritative events on the same review edge, use transaction compare-and-set against the prior review revision; return conflict for stale proposals rather than merging or sorting by worker time. Disjoint reviews do not imply whole-result acceptance. Overlapping independently admitted review scopes are accepted only under explicit review policy; initial profile serializes updates per result and refuses ambiguous active coverage overlaps. Parent/child references in correction are acyclic by commit ordering; a corrected representation controls its own offsets. Effective visibility for raw, reviewed or corrected text requires result rights plus current rights to all source dependencies. No EXTRACT1 exception for independent derived releases. An archive cut restores events, not historical access grants.

Publication, correction and withdrawal record audit evidence and logical invalidation via existing transaction/CDC boundaries. Candidate caches are non-authoritative; recheck input and output evidence before any return. On revocation, do not expose snippets, scores, counts, result presence or hidden reason codes through search. Readers requiring current published policy must not serve from a stale authorization snapshot. Confidential resource differences are outside in-process timing noninterference guarantees unless explicitly qualified; never claim timing protection based only on a logical access filter.

Persist policy and audit refs, not plaintext in error or access logs. Withdraw or suppress outputs immediately through authorization fencing, then sweep references, indexes, stages and stored payload under retention/hold and pinned snapshots. Physical deletion is separately evidenced and can be pending; never assert external-copy erasure. A retention conflict produces a governed hold record, not a bypass of visibility fencing. Recovery must resume incomplete cleanup idempotently under current policy. Cross-modal search over these outputs is the next independent tranche; a valid EXTRACT1 result does not qualify retrieval.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L17: literal candidate | Review context |
| Requirements | L17: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | L15: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L15: literal candidate | Review context |
| Integration | L5: literal candidate | Review context |
| Concurrency | L17: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L17: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | L19: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L17: literal candidate | Review context |
| Testing | L19: literal candidate | Review context |
| Acceptance criteria | L15: literal candidate | Review context |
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
