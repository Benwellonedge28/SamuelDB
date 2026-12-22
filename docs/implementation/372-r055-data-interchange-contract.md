---
document_id: "SDB-DOC-0B04FFCB32FA7BEE4143"
title: "Fragment-independent canonical data and retained time-series coverage"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/372-r055-data-interchange-contract"
contract_level: 3
design_path: "docs/implementation/372-r055-data-interchange-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08","F10","F40","F61","F69"]
prior_document_sha256: "5c81378fbadca8ca01872ed8c88d9acf25f151dc89340a071135b5e400719e8b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7a83ed8c604c25686a81083fc434f40c7c4eb670c42ed940f235986c7780ee7b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Fragment-independent canonical data and retained time-series coverage

**Revision 055 candidate · F08/F10/F40/F61/F69.** Refines [CV1](../design/22-canonical-value-profile-draft.md), [resource and decode](87-g1v-resources-errors-and-cv1.md), [event-time corrections](237-p037-event-time-window-corrections.md) and [exact views](32-incremental-exact-views.md).

## Streaming envelope changes no canonical bytes

CV1-STREAM1 accepts exactly one frame per admitted bounded record envelope. Read tag, minimal unsigned LEB128 length and exact payload across arbitrary fragmentation. Empty fragment is not end; end with incomplete length/body is TruncatedFrame, complete nonminimal length NonCanonical, and any following bytes before envelope end TrailingBytes. Apply existing scope/budget precedence and charge received and declared lengths before allocation, bounding length scan and nested decode work. Release typed value only after exact consumption and current permission. Fragments and offsets are not semantic digest input. Fixture fragmented [06], empty, [02 61], [62], EOF equals contiguous 06 02 61 62 and yields Text(ab). Missing 62 or appended 00 refuses; no earlier typed output.

## Retention cannot become invented raw completeness

TSCUT1 records per-source incarnation, verified retained commit prefix and event intervals, with optional summary profile/version and exact input frontier. A raw query declares Complete only if requested interval and sources covered at pinned cut. Missing/purged intervals yield HistoryUnavailable rather than silently describing no events. Separately admitted exact summaries retain their scoped cut and never qualify raw history or a correction requiring purged source values. Record coverage reduction before physical retire and respect old read pins. Refuse an exact correction until an authorized archive rehydrates complete required inputs under the same semantics. Fixture sum=6 at cut 20 and one source later purged: retained summary at cut 20 returns 6 but raw query refuses; late +2 at cut 21 must not claim complete sum 8 without an independently qualified delta or full coverage.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L11: literal candidate | Review context |
| Traceability | L1: Fragment-independent canonical data and retained time-series coverage | Review section |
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
