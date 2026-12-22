---
document_id: "SDB-DOC-FD17E6632C35D334993A"
title: "Distributed and scientific evidence boundaries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/311-distributed-and-science-evidence-reconciliation"
contract_level: 3
design_path: "docs/implementation/311-distributed-and-science-evidence-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F31","F32","F33","F37","F43","F57","F61","F84"]
prior_document_sha256: "2e15ab03052de3bff14da5c77fbc179d1dc86ca662ab148eb30983e8b28c32e7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "05d21e3a61e11c5895e05f520e05e185a07b02e17e3773657fb0b7f4b43e26c8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Distributed and scientific evidence boundaries

**Revision 056:** [Scoped design refinement](377-r056-replicated-recovery-contract.md); applies only to the named candidate profiles.

**Narrow candidate profiles · F31/F32/F33/F37/F43/F57/F61/F84.** Each closes a concrete ambiguity without claiming that the wider capability is implemented.

## Certified distributed cut and reshape cancellation

[DT1](192-distributed-durable-decision-fencing.md), [frontier](215-p022-distributed-snapshot-frontier.md) and [historical read](273-p026-distributed-read-only.md) need one comparable order. Admit one named decision log per certified commit domain. All writes affecting enrolled ranges, even single-shard writes, register there. A committed barrier defines a finite prefix identified by (domain incarnation, committed log index). A range certifies the barrier only after processing all relevant outcomes through that prefix, persisting applied evidence and pinning the required MVCC/catalog history. Independently writable ranges are ineligible; do not substitute unrelated shard positions. A delayed effect blocks the newer snapshot, while a previously valid retained cut can still be requested under its own rights.

For [reshape](275-p028-shard-split-merge.md), serialize Fenced→Published and Fenced→Aborted via the same catalog CAS on plan identity and exact source generations. Unfence only after durable Aborted, with a fresh owner generation; unknown outcome retains both fence and staging. After Published, a reversal is a new reshape. Test both CAS orderings with a lost winning acknowledgement, recovery, stale-owner refusal and prior receipt lookup.

## Scientific interchange and verified lookup

[SCI-OBS1](302-p095-scientific-observations.md) takes SHA-256 over ASCII SDB:SCI-OBS1 then NUL, followed by each tag:u8, minimal unsigned LEB128 length and exact canonical CV1 payload. Order sections: one descriptor (tag 1), unit definitions (2), calibration records (3), observations (4). Sort definition IDs and observation composite keys by canonical key bytes; reject duplicates within one stream. Tag 127 trailer contains minimal unsigned LEB128 record count followed by exactly 32 digest bytes; exclude trailer from hash and require EOF. Verify descriptor/metadata coverage, exact lengths and schema versions before staging publication. A changed unit description invalidates the unchanged trailer; a reordered stream remains invalid even after recomputing its hash. Complete CV1 tuple schema and cross-language goldens still require a dedicated review.

[WAVE1](304-p097-hdl-immutable-waveform-index.md) generation publication compares all sorted entries byte for byte against a verified immutable trace scan and records cardinality and generation digest. Until authenticated predecessor proofs are standardized, verify the complete pinned generation before using it. An unqualified generation falls back to a validated scan or refusal; missing cache data never produces UNSET. If (5,1) value 10 is omitted but older XZ at (5,0) is authentic, return 10 through the verified fallback or fail.

## Selector-level review

[Review](301-p094-multimodal-review.md) refines the existing [EXTRACT1 review authority](161-extract1-review-corrections-and-retention.md). Bind the pointer to a versioned selector-set projection of one result. A Withdraw event removes only the exact accepted edge and fences its derivatives; it does not alter disjoint reviewed selectors. Reject ambiguous overlap requiring unqualified splitting. Reacceptance is a new authorized decision. Fixture: with accepted [0,2) and [4,6), withdraw [0,2) midstream; recheck before release so only [4,6) can still publish.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L17: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L15: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L17: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | L11: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L1: Distributed and scientific evidence boundaries | Review section |
| Testing | L1: Distributed and scientific evidence boundaries | Review section |
| Acceptance criteria | L1: Distributed and scientific evidence boundaries | Review section |
| Traceability | L9: literal candidate | Review context |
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
