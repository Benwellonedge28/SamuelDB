---
document_id: "SDB-DOC-5458B3F596A2B222A652"
title: "SDL-POL1: native policy declarations"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/176-sdl-pol1-syntax"
contract_level: 3
design_path: "docs/implementation/176-sdl-pol1-syntax.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "f681929e309b15906b56fd919bfa5c2be5b0c86c8fc64532db3d33a994327dd0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "58ce8f20fd00ccf2185fbf3e18c6a423de10f1bff25c5c15350905475917bb05"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-POL1: native policy declarations

**Design only; depends on qualified AUTH1.** Parsing or binding policy text produces an inert candidate. Activation is a separate authenticated control-plane operation. SDL-POL1 adds no new privilege, login, credential, or evaluation authority.

```text
candidate = POLICY ident ON qualified "{" {rule ";"} "}" [";"] EOF
rule      = effect action TO subject [WHEN pred]
effect    = ALLOW | DENY
subject   = ROLE qualified | PRINCIPAL param
action    = DISCOVER | ROW_READ | FIELD_PROJECT | FIELD_FILTER
          | INSERT_NEW | UPDATE_OLD | UPDATE_NEW | DELETE_OLD
pred      = or_expr
or_expr   = and_expr {OR and_expr}
and_expr  = not_expr {AND not_expr}
not_expr  = NOT not_expr | "(" pred ")" | atom
atom      = term cmp term | EXISTS "(" ref ")" | IS_NULL "(" term ")" | TRUE | FALSE
cmp       = "=" | "!=" | "<" | "<=" | ">" | ">="
term      = ref | param | exact_literal
ref       = (SUBJECT | RESOURCE | REQUEST | OLD | NEW) "." ident
qualified = ident {"." ident}
```

Use SDL-0 tokenizer/quoted identifiers/exact literals. Verify EOF. Treat these contextual keywords as reserved only when this edition is selected. Bind PRINCIPAL parameters to stable trusted identity references in the authenticated tenant; they target the rule, not identify its author. FIELD actions require a FIELD suffix to the resolved declared resource identity through the typed candidate binding, not a guessed string path: use `ON relation.field` for field actions, while row actions require `ON relation`; mixed row/field actions on one candidate therefore refuse. An empty set is valid candidate evidence only within the complete policy set workflow; no implicit permit. Omit WHEN to match the scoped action and subject unconditionally. No wildcard, executable code, lookups, grants of actual admin changes or inheritance statements. Role closure is AUTH1's own metadata.

Example: `POLICY closed ON app.orders { DENY UPDATE_OLD TO ROLE app.writers WHEN OLD.closed = TRUE; }`. The OLD attribute, Boolean type, registered role and resource identities must resolve from the approved schema and policy context. That rule denies the old-image action; it does not grant the new-image action or reject unrelated operations. Governance assembles the complete effective policy set rather than treating a candidate as the entirety of the tenant's rules.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L23: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L25: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L3: literal candidate | Review context |
| Data model | L23: literal candidate | Review context |
| Interfaces | L19: literal candidate | Review context |
| Behaviour | L25: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L1: SDL-POL1: native policy declarations | Review section |
| Errors | L25: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L23: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L23: literal candidate | Review context |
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
