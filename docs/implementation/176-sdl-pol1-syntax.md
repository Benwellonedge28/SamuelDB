---
document_id: "SDB-DOC-5458B3F596A2B222A652"
title: "SDL-POL1: native policy declarations"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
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
requirement_ids: ["REQ-5458B3F596A2B222A652-R195-01"]
test_ids: ["TEST-5458B3F596A2B222A652-R195-01"]
referenced_requirement_ids: []
prior_document_sha256: "f681929e309b15906b56fd919bfa5c2be5b0c86c8fc64532db3d33a994327dd0"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6b1a1f7df7ab83a6f0a69bd3592c7256e4550cc108e3c18eb00a38052e6e75ac"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-5458B3F596A2B222A652-R195-01","test":"TEST-5458B3F596A2B222A652-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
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


## Revision 195 — Candidate design closure

SDL-POL1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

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

Retain candidate name, qualified target, ordered rules, effect/action/subject and typed predicate tree with exact context references. Roles/principal literals are inert. No implied trusted facts, action execution, activation or resource authority; grammar rejects unsupported context forms.

Exact default-off selector sdl-pol1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/policy.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/policy.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [policy.contract.md](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md) · [policy.contract.md](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md).

**REQ-5458B3F596A2B222A652-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-5458B3F596A2B222A652-R195-01 (NotRun; verifies REQ-5458B3F596A2B222A652-R195-01).** Governing profile-level acceptance: Positive parse POLICY p ON main.items { DENY ROW_READ TO PRINCIPAL $who WHEN FALSE; }; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example POLICY p ON main.items { ALLOW ROW_READ TO ROLE main.reader WHEN TRUE; }; negative POLICY p ON main.items { ALLOW EXECUTE TO ROLE main.r; }; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
