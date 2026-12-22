---
document_id: "SDB-DOC-29AE504D5C4E7B411718"
title: "Formal evidence binding and proof-gate decisions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/319-r047-formal-evidence-binding"
contract_level: 3
design_path: "docs/implementation/319-r047-formal-evidence-binding.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-29AE504D5C4E7B411718-661D5DDD37"]
referenced_requirement_ids: ["F11","F12","F13","F14","F29","F30","F33","F56"]
prior_document_sha256: "bcebd8a86991003305f094078b0424639abd1b5b12aba8824c9ef1af423e36e7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "10d8be19d9810efd27677d5772e08e1d8674fcf216424be326bd0c4253710783"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-29AE504D5C4E7B411718-661D5DDD37"]}}
---

# Formal evidence binding and proof-gate decisions

**Revision 047 candidate · F11/F12/F13/F14/F29/F30/F33/F56.** Refines [M32 obligations](master-subdesigns/M32-formal-protocol-obligations.md), [M48 verification lanes](master-subdesigns/M48-required-verification-lanes.md), and [release readiness](61-release-readiness-and-open-provider-gates.md). A bounded model and a deployment test are separately required evidence; neither attests the other.

## Model review records

Each model obligation record binds version, obligation ID, exact profile, assumptions digest, guarded-transition register digest, model/tool identities, bounds, invariant IDs, stop status and evidence digest. Record finite domain dimensions independently: nodes and voters, concurrent transactions, log slots, outstanding messages, crash points, and retries where applicable. Missing dimension means not claimed; explain excluded behaviors. Enumerate permitted actions and define stutter; test safety without fairness. Any liveness conclusion must name fairness, eventual reachability and stable authority conditions. A timeout, resource exhaustion or deliberately pruned branch yields Incomplete, never Passed. Maintain a documented translation witness from each modeled transition to the named owner contract and planned tests; an unmatched transition is a mapping gap, not model coverage.

The release decision is keyed by exact candidate source, features/target, governing format/semantic fingerprints, environment, lockfile/dependency authority and tool digests. A changed input invalidates the affected lane and its dependants, not unrelated reusable evidence. Missing, skipped, incompatible, or failed qualified lanes cannot inherit pass via aggregation. Narrow advertised profiles or obtain new evidence; do not reduce required durability/safety to satisfy CI. Keep stdout and operator comments advisory; consume only authenticated, versioned structured evidence. Older readers with unsupported evidence or required flags refuse a release decision.

## Fixtures

1. Model an acknowledged write and checkpoint publication across pre-sync, post-sync/pre-ack and post-ack crashes. Deliberately remove the sync guard; the checker must find the counterexample where an acknowledged write disappears. Restore the guard and verify under the declared bounds, without claiming production recovery.
2. Reuse a valid local model result under a different consensus configuration digest or force incomplete search: neither admits distributed production scope. A new runtime benchmark or valid ZIP must not convert that Incomplete result into Passed.
3. A fault omitted from the model remains an independent test requirement; show that the evidence register refuses qualification when real media fault results are absent.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L14: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L1: Formal evidence binding and proof-gate decisions | Review section |
| Testing | L1: Formal evidence binding and proof-gate decisions | Review section |
| Acceptance criteria | L1: Formal evidence binding and proof-gate decisions | Review section |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-29AE504D5C4E7B411718-661D5DDD37 | 11 | evidence_group |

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
| Acceptance evidence | L12–18, Fixtures; L14: 1. Model an acknowledged write and checkpoint publication across pre-sync, post-sync/pre-ack and post-ack crashes. Deliberately remove the sync guard; the checker must find the counterexample where an acknowledged write disappears. Restore the guard and verify under the declared bounds, without claiming production recovery.; existing IDs TEST-29AE504D5C4E7B411718-661D5DDD37 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
