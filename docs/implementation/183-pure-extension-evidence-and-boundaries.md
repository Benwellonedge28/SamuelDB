---
document_id: "SDB-DOC-65A0D8EFC273CD13561E"
title: "PEX1 independent evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/183-pure-extension-evidence-and-boundaries"
contract_level: 3
design_path: "docs/implementation/183-pure-extension-evidence-and-boundaries.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F53","F63","F83"]
prior_document_sha256: "1b98835f34c3a2c536de0d8941d53447e1931c56edfb87a886565345468dc676"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1e1d42c8c445a7ef8247ce98767709730f7842d917d6b06c80bd8cec87292844"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# PEX1 independent evidence

| Case | Fixture | Expected result |
|---|---|---|
| X01 | Exact rational 1/3 × 3 | Canonical exact 1, never decimal rounding. |
| X02 | Back edge, unknown opcode or ambient read effect | Refuse at validation; no registry activation. |
| X03 | Bounded reduction accepts at most 4 entries, gets 5 | Fail before executing fold body; no partial output. |
| X04 | Wrong digest at same artifact/version | Conflict; published artifact unchanged. |
| X05 | Revocation after private result, before result gate | No authorized result publication; resource released once. |
| X06 | Restore materialized output after extension retirement | Recover authorized committed value without running extension. |
| X07 | Invalid arithmetic branch is not selected; all nodes type-valid | No false runtime error from untaken branch. |
| X08 | Hidden artifact lookup, wrong signer, unverified target closure | Nondisclosing refusal, no automatic fallback. |

Test canonical graphs, branch/fold work accounting, exact arithmetic across qualified target/build features, input adversarial byte bounds and output maximum. Record artifact/profile/version digests, canonical input/output, numeric context, deterministic allowance, denial phase and cleanup. Compare with an independent typed interpreter or reference oracle. Shipped test evidence also checks that unqualified dependencies and host effects cannot be reached. No actual runtime tests are implied.

Use existing manifest, lifecycle, permission and portable-function contracts; add the pure validator/evaluator seam, not a new crate. F53 is primary; F63/F83 are consumers with separate qualification. Native policy expressions cannot call PEX1 in this revision. This document does not add procedural side effects, model inference, a network plugin service or an external sandbox escape test.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L14: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L14: literal candidate | Review context |
| Data model | L14: literal candidate | Review context |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L14: literal candidate | Review context |
| Resource safety | L14: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L14: literal candidate | Review context |
| Observability | L1: PEX1 independent evidence | Review section |
| Testing | L1: PEX1 independent evidence | Review section |
| Acceptance criteria | L1: PEX1 independent evidence | Review section |
| Traceability | L14: literal candidate | Review context |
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
