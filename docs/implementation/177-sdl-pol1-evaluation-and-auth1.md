---
document_id: "SDB-DOC-9A41EA02F97FC53CFCA0"
title: "SDL-POL1: binding and AUTH1 equivalence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/177-sdl-pol1-evaluation-and-auth1"
contract_level: 3
design_path: "docs/implementation/177-sdl-pol1-evaluation-and-auth1.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "cbf461696225088c093b4e44ea1c8509115ff7e4b17740f2fcfea1383b49581e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0455d11e44834ef5ff64189285d44e93e18348ba97c4004c7ce2c7f34d8ce1f2"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-POL1: binding and AUTH1 equivalence

Bind authority-owned tenant, exact resource kind, schema, registered action descriptor and policy expression edition before evaluating anything. Validate all branches before semantic short-circuit. Validate equality and ordering against exact shared typed semantics; reject unapproved comparators or implicit conversion. EXISTS accepts only a verified optional-attribute reference, not a source existence probe. IS_NULL requires a type/schema that can carry a declared null; missing proven optional field and unavailable fact retain distinct AUTH1 behavior. Reject unsupported null-bearing comparator domains; do not invent SQL null coercion.

Allow SUBJECT, RESOURCE and REQUEST only for attributes explicitly exposed for policy use. ROW_READ uses RESOURCE row attributes; DELETE_OLD and UPDATE_OLD expose only OLD; INSERT_NEW and UPDATE_NEW expose only NEW. A source/target movement is allowed only when both separately evaluated update stages are permitted by AUTH1. A supplied field, parameter or principal selector never becomes trusted identity or a role claim. Host supplies a typed bind map with no unused or conflicting parameters and no runtime expressions; lexical formatting, comments and equivalent parameter spellings do not change the canonical bound representation. Digest the canonical typed rules and dependency identities/version, not source text or raw secret claims.

Lower to AUTH1's scoped action class plus subject applicability, exact predicate and projection constraints. Initial field project can request raw projection only if its bound action descriptor explicitly says so; use existing AUTH1 controlled masking obligations, not arbitrary SDL mask functions. Reject any surface construct that cannot lower losslessly to the admitted effect, action and truth logic. A matching Deny or Unknown applicable deny has the exact AUTH1 semantics; no grant priority or rule-order effect. No PEX1 call, SQL fallback, evaluation-time clock, raw I/O or dynamic scope. Pass scoped policy error locations to caller only for names supplied and safe to acknowledge.

Protect activation dependencies from schema/attribute drift. Comparison against expired or unreachable verified evidence is Unknown or authority unavailable under AUTH1; do not bind an inaccessible catalog path by guessing. Cache only under the exact canonical policy identity, evaluator edition and live dependency/fact epochs allowed by AUTH1.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Dependencies | L5: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L3: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L3: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L3: literal candidate | Review context |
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
