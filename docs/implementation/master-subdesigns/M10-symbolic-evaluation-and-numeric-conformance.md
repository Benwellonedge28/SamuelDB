---
document_id: "SDB-DOC-8D95B7FF7112449E30EB"
title: "M10: Deferred symbolic arithmetic and reproducible numeric evidence"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M10-symbolic-evaluation-and-numeric-conformance"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M10-symbolic-evaluation-and-numeric-conformance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F44","F45"]
prior_document_sha256: "6dbfbc419ea47c3743b1ffa21845d488987603bfb9377a687f0fbaabadb6c1cd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1e81c903ce3759c8c31d39f9a9e569973976dde0c41ecfe01db2f4081c4c760e"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M10: Deferred symbolic arithmetic and reproducible numeric evidence

**Revision 049:** [Scoped design refinement](../331-r049-model-and-exact-values-contract.md); this takes precedence for its named first profiles only.

**Status:** proposed supplement to [F44](../features/F44.md), [F45](../features/F45.md), and [conformance](../../correctness/CONFORMANCE.md). No new numeric authority, native FFI or executable extension required. A symbolic value transports a validated inert typed DAG: stable local node references, qualified constant/literal forms, registered operation/context versions, explicit symbol scopes and mandatory capability identifiers.

Canonical traversal binds stable root and child order; preserve sharing with declared canonical reference assignment and reject cyclic, dangling or unknown mandatory nodes before evaluation. Serialization of an expression conveys structure, never authority to execute or a claim that simplifications are equivalent under arbitrary environments. Decode for approved opaque retention if required semantics unavailable, or return Unsupported when actual binding/evaluation is requested. Deferred arithmetic stores provenance and budget estimate with immutable actionable expression; evaluation resolves explicit bindings and context only on request, and no implicit background expansion or external effects. Materialization reserves growth and work, may return a qualified residual symbolic value, and distinguishes budget exhaustion from division by zero and unavailable operator. Rewrite only proven rules for the named context; no cancellation of a domain error. BigFloat comparison requires known qualified context and finite values initially; signed-zero/NaN/Inf cannot be inferred across unqualified profiles.

Test exact domains against independently specified rational/small-integer oracle vectors and qualified algorithm variants. Include algebraic properties only within their valid domains and bounds; intervals verify containment never false exactness, and rounded operations verify tie behavior, flags and conversion under explicit context. Reproduce across supported targets with seeded fixtures and canonical bytes. Track source revision, input profile, context, expected/observed digest and failure class, checked architecture boundary and minimize reproducible failures. An oracle not qualified for a profile is unknown evidence, not skipped-pass.

## Evidence
Preserve structural sharing on archive round-trip, reject a backedge and unknown mandatory opcode, and defer large exact symbolic product without allocation until explicit request. Budget-exhausted materialization leaves expression unchanged. Confirm a rewrite cannot turn invalid denominator into a valid value. Differential cases cover cross-cancellation, extreme scale without false overflow, explicit division by zero and rounding-boundary golden vectors. Do not admit approximate equality into exact comparisons.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | L9: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | L9: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L1: M10: Deferred symbolic arithmetic and reproducible numeric evidence | Review section |
| Resource safety | L7: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Reliability | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L9: literal candidate | Review context |
| Observability | L1: M10: Deferred symbolic arithmetic and reproducible numeric evidence | Review section |
| Interoperability | L7: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: M10: Deferred symbolic arithmetic and reproducible numeric evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L1: M10: Deferred symbolic arithmetic and reproducible numeric evidence | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L9: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | L9: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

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
