---
document_id: "SDB-DOC-76EC0A566B2CA5001DEC"
title: "M15: Bounded query profiling and execution evidence"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M15-query-profiling"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M15-query-profiling.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-76EC0A566B2CA5001DEC-F727EBBDC1"]
referenced_requirement_ids: ["F17","F66","F74"]
prior_document_sha256: "32cfdcf2bb4e71d8d9407c5dac09a4325edf4edf685e8f2e2c607472349dc1eb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9a3d0c536aff62667869084f9e9f846c5d65d2f7428d4df10ffca9fc4aaaca68"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-76EC0A566B2CA5001DEC-F727EBBDC1"],"verification":["TEST-76EC0A566B2CA5001DEC-F727EBBDC1"]}}
---

# M15: Bounded query profiling and execution evidence

**Revision 050:** [Scoped design refinement](../339-r050-query-evolution-contract.md); this takes precedence for its named first profiles only.

**Status:** proposed G2 reference/profile path; no default live execution for an estimate. Distinct from sanitized Explain, replayable query receipts, and adaptive controller measurement. See [F17](../features/F17.md), [F66](../features/F66.md) and [F74](../features/F74.md). Query owns operator instrumentation; security owns disclosure.

## Interface and flow
ProfileRequest binds authenticated query identity, authorized pinned descriptor/profile, mode (Estimate or MeasuredAuthorizedRead), deadline, scan/output accounting scope and disclosure policy. ProfileReport identifies sanitized operator path, version, eligibility, exact/approximation marker, snapshot and completion, then separates optimizer estimates from sampled/observed rows, bytes, elapsed work, bounded spill/admission counters, cancellation and unavailable counters. Time metrics record approved monotonic timing scope and are observational; never use timing to establish deterministic row correctness or durable outcome.

Estimate never runs query effects. MeasuredAuthorizedRead executes only the explicitly authorized qualified read through ordinary planning, security, iterator, reservation and cancellation paths; do not execute DDL, writes, external federation or extensions merely to profile them. Count only disclosure-safe approved metrics and scopes, reauthorize at configured boundaries, and suppress fields, candidate counts, estimates and timings where they could reveal denied facts. Bound cardinality, sampling, report size and instrumentation overhead. Mark cancellation/deadline or insufficient samples incomplete, not success. Close operators, staged spills and pinned snapshots on all terminal paths. Do not apply adaptation from profiling report without separate policy and exact-equivalence gates.

## Acceptance
- Estimates return plan/cost labels without opening data or executing any remote/outbox effect.
- For authorized 5-row fixture and qualifying filter with 2 matches, measured scope marks expected approved count and identifies observed versus estimated.
- Revocation, quota exhaustion or cancel after one batch stops profiling with incomplete terminal evidence and no remaining pins/spill; hidden rows/fields absent from report and errors.
- A mutating statement requesting actual profile cannot write, and missing/suppressed counters are explicitly unavailable rather than assumed zero.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L8: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L8: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L8: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Interface and flow | Review section |
| Behaviour | L10: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L10: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | L8: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L15: literal candidate | Review context |
| Persistence | L8: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L8: literal candidate | Review context |
| Observability | L1: M15: Bounded query profiling and execution evidence | Review section |
| Interoperability | L7: Interface and flow | Review section |
| Compliance | L8: literal candidate | Review context |
| Testing | L1: M15: Bounded query profiling and execution evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L1: M15: Bounded query profiling and execution evidence | Review section |
| Traceability | L15: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-76EC0A566B2CA5001DEC-F727EBBDC1 | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–12, Interface and flow; L9: ProfileRequest binds authenticated query identity, authorized pinned descriptor/profile, mode (Estimate or MeasuredAuthorizedRead), deadline, scan/output accounting scope and disclosure policy. ProfileReport identifies sanitized operator path, version, eligibility, exact/approximation marker, snapshot and completion, then separates optimizer estimates from sampled/observed rows, bytes, elapsed work, bounded spill/admission counters, cancellation and unavailable counters. Time metrics record appr […]; existing IDs TEST-76EC0A566B2CA5001DEC-F727EBBDC1 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L13–19, Acceptance; L14: - Estimates return plan/cost labels without opening data or executing any remote/outbox effect.; existing IDs TEST-76EC0A566B2CA5001DEC-F727EBBDC1 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
