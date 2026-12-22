---
document_id: "SDB-DOC-A7D2EC2E2FCBDA47F238"
title: "SDL-V1: exact typed nearest-neighbour search"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/132-sdl-v1-exact-vector-profile"
contract_level: 3
design_path: "docs/implementation/132-sdl-v1-exact-vector-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A7D2EC2E2FCBDA47F238-R195-01"]
test_ids: ["TEST-A7D2EC2E2FCBDA47F238-R195-01"]
referenced_requirement_ids: ["F42","F83"]
prior_document_sha256: "33f8f9f1ab8e12c62fe4d7977d6ad88a4e5a355b3cccc48d4df4a46c9686b0e6"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5067a614daaad0fd5c2192109e0849eb53e62c46b11b0a07a282bf236c8f9d78"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A7D2EC2E2FCBDA47F238-R195-01","test":"TEST-A7D2EC2E2FCBDA47F238-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-V1: exact typed nearest-neighbour search

**Revision 076:** [Exact cosine ranking](../../crates/samueldb-model/src/vector/metric.contract.md) is a separate candidate ranking-only profile; this squared-L2 SDL-V1 profile remains unchanged.

**Revision 029 candidate, design only.** SDL-V1 is the bounded native SDL-VQL surface for [F42 vector retrieval](features/F42.md), under [F83 native SDL](features/F83.md). It requires an independently qualified typed vector relation/provider. It is not automatically available in default G1-V/D1C relational profiles, and it does not qualify approximate indexing, model inference, embeddings from external services, unbounded tensor workloads, remote graph search or a storage format.

## Grammar and requests

```text
search = SEARCH ident NEAREST ON ident TO param USING L2_SQUARED
         [WHERE bool_expr] TOP unsigned RETURN ident {"," ident}
         [WITH DISTANCE] [";"] EOF
```

Use SDL-0 lexical rules, typed bound scalar predicates and explicit scope. Require one relation, one declared vector field, one separately supplied typed vector parameter, one metric and a nonnegative exact row count. The target parameter may not be supplied as text interpolation, an arbitrary literal array, or a scalar used elsewhere under conflicting type. Reserved keywords added by this profile do not alter editions outside it. Projection lists fields by immutable identity after binding; duplicate field IDs refuse. `WITH DISTANCE` adds a distinct typed distance slot in the result envelope, not an implicit projection name that can collide with a stored field. Syntax is intentionally exact-only; no APPROXIMATE keyword, free metric functions, wildcard model calls, joins, reverse ranking or cross-space conversion.

Examples: `SEARCH items NEAREST ON features TO $q USING L2_SQUARED WHERE enabled TOP 10 RETURN id, label WITH DISTANCE`. The host supplies a typed vector with the descriptor’s exact shape and semantic coordinate identity; SDL does not call any AI/model. `TOP 0` returns a typed empty result only after full bind, schema/capability checks and authorization. A request for TOP exceeds effective result/work policy only by explicit resource refusal, not silent lowering.

## Typed descriptor and scope

- Bind the vector field’s exact dimension (positive host-admitted count under policy), axis order, one scalar component type, versioned comparison/metric definition and optional versioned embedding-space descriptor. Initial component domains are homogeneous arbitrary-precision Integer, Decimal or Rational. No implicit precision narrowing, exponent downcast, host floats, infinities, NaNs, mixed domains, unknown units, active model calls or coercion to a matching dimension. A typed parameter must match both dimension **and space identity**, when declared. Same dimensions across unrelated coordinate spaces are not sufficient.
- Initial vector fields are required/non-null and all entries required/non-null. Candidate rows with invalid required membership/type/shape in the declared authoritative snapshot are errors, not dropped neighbours. An empty collection can legitimately have no matches; it still has a valid qualified descriptor. Representation limits at physical boundaries and resources are explicit admission rules, not hardcoded semantic precision limits.
- Before scanning, authorize the relation, vector distance use, filter fields, projection fields, stable tie-break key use and distance disclosure if requested. Distance is derived data and may be more sensitive than selected labels. Unqualified policy transforms, unverified provider results or missing exact comparator/space evidence refuse the profile. TOP 0 and constant predicates do not bypass binding and rights. Compare identity with pinned scope and current policy at final publication; no ordinary partial rows after failure.

[Exact ranking](133-sdl-v1-reference-scoring-and-ranking.md) controls all ties and completeness. [Approximation](134-sdl-vector-candidate-index-and-qualification.md) is separate proposed coverage.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: Typed descriptor and scope | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L21: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L15: literal candidate | Review context |
| Interfaces | L17: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L22: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: literal candidate | Review context |
| Security | L15: literal candidate | Review context |
| Errors | L17: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L15: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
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

SDL-V1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

search = SEARCH ident NEAREST ON ident TO param USING L2_SQUARED
         [WHERE bool_expr] TOP unsigned RETURN ident {"," ident}
         [WITH DISTANCE] [";"] EOF

Retain one relation, vector field, typed target parameter reference, literal nonnegative TOP, explicit L2_SQUARED, optional scalar predicate and projection/distance switch. TOP 0 remains distinct from absence of TOP. No scalar target reuse, vector literal, alternate metric, inference, wildcard or approximation; bind types and shape later.

Exact default-off selector sdl-v1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/vector_search.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/vector_search.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [vector_search.contract.md](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md) · [vector_search.contract.md](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md).

**REQ-A7D2EC2E2FCBDA47F238-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-A7D2EC2E2FCBDA47F238-R195-01 (NotRun; verifies REQ-A7D2EC2E2FCBDA47F238-R195-01).** Governing profile-level acceptance: Positive parse SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 0 RETURN id WITH DISTANCE; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example SEARCH items NEAREST ON features TO $q USING L2_SQUARED WHERE enabled TOP 10 RETURN id,label WITH DISTANCE; negative SEARCH items NEAREST ON features TO $q USING COSINE TOP 1 RETURN id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
