---
document_id: "SDB-DOC-AEEC2F20340BB9B9A821"
title: "SDL-G1: single-edge property-graph reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/120-sdl-g1-property-graph-profile"
contract_level: 3
design_path: "docs/implementation/120-sdl-g1-property-graph-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AEEC2F20340BB9B9A821-R195-01"]
test_ids: ["TEST-AEEC2F20340BB9B9A821-R195-01"]
referenced_requirement_ids: ["F39","F83"]
prior_document_sha256: "78de525fc6d4aff64379eaf7a2e965537241da94d402b1c646799ce765a7ff4a"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "882835f793826078cabe11966ef9ebb4192a73d7853ab8c4a1aa23f523b6ec57"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-AEEC2F20340BB9B9A821-R195-01","test":"TEST-AEEC2F20340BB9B9A821-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-G1: single-edge property-graph reads

**Revision 081:** [Graph route witness](../../crates/samueldb-model/src/graph/path.contract.md) is distinct from lexical filesystem path and recursive reachability alone.

**Revision 026 candidate · design only.** SDL-G1 is the first deliberately small SDL-GQL profile for [F39 graph semantics](features/F39.md) and [F83 SDL](features/F83.md). It uses an explicitly admitted graph-capable provider. Neither the in-memory relational G1-V nor durable relational/KV D1C gains graph storage automatically. No new disk formats, mutations, graph creation syntax, joins to relational sources or live/historical cross-model reads are enabled here.

## Grammar

```text
graph_read = IN GRAPH ident MATCH "(" ident ":" ident ")"
             "-[" ident ":" ident "]->" "(" ident ":" ident ")"
             [WHERE graph_bool] RETURN gfield {"," gfield}
             [LIMIT unsigned] [";"] EOF
gfield = ident "." ident
```

`graph_bool` reuses SDL-0 precedence, typed parameters, literals and comparison operators with qualified fields; additionally supports `gfield IS [NOT] MISSING`. All property references are qualified. Alias names (left node, edge, right node) are mandatory and pairwise distinct under the SDL lexical identifier rules. Node kind and edge kind are mandatory, named typed descriptors. Graph is one catalogue-defined, policy-scoped graph. `IN GRAPH` chooses only that authorized logical identifier; never a filesystem path, URI, alternate provider or remote source. SDL-G1 adds IN, GRAPH, MATCH, RETURN and MISSING as reserved tokens in its profile only. Match longest valid graph punctuation; refuse malformed arrows, unsupported tokens, aliases collision or trailing statements before any execution.

Example: `IN GRAPH ownership MATCH (customer:Customer)-[link:OWNS]->(account:Account) WHERE account.balance >= DEC "12.30" RETURN customer.name, account.balance`.

Always follow the edge’s declared left-to-right direction. One result per admitted edge identity, not one per distinct endpoint or projection. A legal self-loop is one matched edge, not two. Parallel edges can return equal visible rows; do not remove multiplicity. Reversed/undirected edges, a second MATCH, OPTIONAL, quantifiers, recursion, shortest path, wildcard labels, subgraph extraction, neighbour count and implicit set semantics are not in this slice. No result ordering by visible properties; the [reference ordered scan](122-sdl-g1-reference-execution-and-interop.md) defines the stable order and LIMIT meaning. EOF and scoped binding precede enumeration, even with LIMIT 0.

The [binding contract](121-sdl-g1-identity-and-policy.md) separates absent property, explicit null, denied disclosure, and broken integrity. No SQL0/SQL-J1, SDL-0, SDL-W1 or T1 entry point is extended implicitly.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L19: literal candidate | Review context |
| Does not own | L17: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L17: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L21: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L21: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L17: literal candidate | Review context |
| Errors | L17: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L17: literal candidate | Review context |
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

SDL-G1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

graph_read = IN GRAPH ident MATCH "(" ident ":" ident ")"
             "-[" ident ":" ident "]->" "(" ident ":" ident ")"
             [WHERE graph_bool] RETURN gfield {"," gfield}
             [LIMIT unsigned] [";"] EOF
gfield = ident "." ident

Retain graph atom, ordered from/edge/to roles+labels, direction, optional qualified property predicate, ordered projection and cap. Alias duplicate by role invalid, not duplicate node label. One edge only; no quantifiers, wildcard, OPTIONAL, reverse or multi-edge pattern. Graph syntax namespace and property roles are inert, no adjacency acquisition.

Exact default-off selector sdl-g1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/graph.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/graph.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [graph.contract.md](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md) · [graph.contract.md](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md).

**REQ-AEEC2F20340BB9B9A821-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-AEEC2F20340BB9B9A821-R195-01 (NotRun; verifies REQ-AEEC2F20340BB9B9A821-R195-01).** Governing profile-level acceptance: Positive parse IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) RETURN a.name,b.name; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) RETURN a.name,b.name LIMIT 2; negative IN GRAPH social MATCH (a:Person)-[a:Knows]->(b:Person) RETURN b.name; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
