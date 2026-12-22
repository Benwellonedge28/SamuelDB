---
document_id: "SDB-DOC-36BF91CCD9FB696A0F62"
title: "SDL-D1: bounded document and hierarchy reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/136-sdl-d1-document-and-hierarchy-profile"
contract_level: 3
design_path: "docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-36BF91CCD9FB696A0F62-R195-01","REQ-36BF91CCD9FB696A0F62-R196-01"]
test_ids: ["TEST-36BF91CCD9FB696A0F62-R195-01","TEST-36BF91CCD9FB696A0F62-R196-01"]
referenced_requirement_ids: ["F38","F83"]
prior_document_sha256: "c7121773b6a59c3205a9b580d72ca3db7b933515ab80fd20c92e7b97fb3a12f0"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e2b9ed908864b9fd63068ecb8044ed54043b85b3c7dabbd4a24729f6838a7fc2"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-36BF91CCD9FB696A0F62-R195-01","test":"TEST-36BF91CCD9FB696A0F62-R195-01","status":"NotRun"},{"requirement":"REQ-36BF91CCD9FB696A0F62-R196-01","test":"TEST-36BF91CCD9FB696A0F62-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-DOC1-path-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-D1: bounded document and hierarchy reads

**Revision 041:** [Bounded refinement](206-p032-exact-document-patch.md) adds exact behavior for the applicable profile; provider qualification is independent.

**Revision 030 design candidate · F38/F83.** SDL-D1 follows a literal, statically bound path from a typed document root through object members and zero-based array slots. This is hierarchy inside one document, not recursive graph search, cross-document joins, full JSONPath, dynamic evaluation, or a new document storage engine. It requires a qualified document-capable view; D1C relational/KV does not silently gain this ability.

```text
document_read = FROM DOCUMENT ident AS ident [WHERE doc_predicate]
                SELECT path AS ident {"," path AS ident} [LIMIT unsigned] [";"] EOF
path = root_alias "[" (string | canonical_unsigned) "]"
       {"[" (string | canonical_unsigned) "]"}
```

SDL-0 quoting, typed literals/parameters and boolean rules apply. Document predicates admit paths instead of bare fields and `IS [NOT] MISSING` on a bound path. DOCUMENT, AS and MISSING are edition-specific. String segments are exact UTF-8 object field names, unnormalized; numeric segments are minimal unsigned ASCII integer array indexes. String `"0"` is an object field, numeric `0` is a slot. Dynamic path segments, wildcards, parent traversal, negative indexes, ranges, recursion and duplicate output aliases refuse before effects. Do not interpret property names as URLs, filesystem paths or script fragments.

Example: `FROM DOCUMENT orders AS o WHERE o["price"] >= DEC "12.30" SELECT o["buyer"]["name"] AS buyer, o["items"][0]["sku"] AS first_sku LIMIT 10`.

1. Bind one model object in one tenant with an immutable authorized schema snapshot. Descriptor defines object fields (name, property ID, type, optionality, nullability), homogeneous arrays and exact scalar leaves. Initial projection accepts only scalar leaves. A path through a primitive or unsupported union by descriptor fails bind; do not discover shapes by examining sensitive rows.
2. Authorize each prefix and property for traversal, projection or filter, including implicit order keys and fields not projected. If the view cannot establish compatible authorized path semantics, refuse. Hidden members are not synthesized as Missing/Null. LIMIT 0 still fully binds and authorizes, then performs no document scan.
3. Scan in qualified ascending typed document identity order. Evaluate WHERE before result cap, with only TRUE included. Output projected alias, declared leaf type and presence state per path. Return whole bounded results only; no early partial success. Scope and authorization are rechecked before publication.
4. This syntax is not [RFC 6901 JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901), and [JSON interchange](https://www.rfc-editor.org/rfc/rfc8259) does not by itself preserve arbitrary exact typed data. A future JSON adapter must separately qualify duplicate names, exact numbers, states and errors.

See [path-state semantics](137-sdl-d1-path-state-and-bounds.md) and [F38](features/F38.md). No general document mutations, unbounded navigation, network traversal or additional physical storage claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L20: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L19: literal candidate | Review context |
| Requirements | L21: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L14: literal candidate | Review context |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | L14: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L18: literal candidate | Review context |
| Scalability | L20: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L18: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L18: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L21: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

SDL-D1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

document_read = FROM DOCUMENT ident AS ident [WHERE doc_predicate]
                SELECT path AS ident {"," path AS ident} [LIMIT unsigned] [";"] EOF
path = root_alias "[" (string | canonical_unsigned) "]"
       {"[" (string | canonical_unsigned) "]"}

Path steps distinguish exact quoted Member from minimal unsigned Index and retain projection aliases, optional predicate and cap. Duplicate aliases invalid, path root must lexically match declared alias; no dynamic path, wildcard or negative index. Output is DocumentPath neutral variant, not K1 PointKV. Bound-field alias/shape remain downstream.

Exact default-off selector sdl-d1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/document_read.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/lookup.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [document_read.contract.md](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md) · [lookup.contract.md](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md).

**REQ-36BF91CCD9FB696A0F62-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-36BF91CCD9FB696A0F62-R195-01 (NotRun; verifies REQ-36BF91CCD9FB696A0F62-R195-01).** Governing profile-level acceptance: Positive parse FROM DOCUMENT orders AS o SELECT o["0"] AS m, o[0] AS i; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM DOCUMENT orders AS o WHERE o["price"] >= DEC "12.30" SELECT o["items"][0]["sku"] AS sku LIMIT 10; negative FROM DOCUMENT orders AS o SELECT o[*] AS x; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-DOC1-path-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Use exact approved/coordinated DOC1-TYPED immutable Types carrier and MODEL-DOC1-path-pure descriptor/path helper. Finite complete supplied document fixture rows with unique typed canonical Integer primary identity and same DocDescriptor. Bind neutral declared root alias/name to exact fixture descriptor and every typed literal Member(Text)/Index(BigInt canonical unsigned) route before reading, path prefix permission and projection/hidden filter/order field uses including LIMIT0. Narrow comparison predicate either absent, exact same declared scalar equality, IS NULL or IS MISSING (optionally NOT), ordinary comparison with Null/Missing UNKNOWN. Descriptor route checked independently from actual content. Visit documents in ascending numeric identity, evaluate path state/predicate using model helper, only TRUE; preserve authorized result projection typed aliases+Present/Null/Missing, duplicate aliases refuse. Cap post-filter, no partial or hidden rank key disclosure. Complete typed source fixture validates all document material through owner constructors, no structural guesses. Reserve output/copy via existing owner charged scalar operations, no duplicate nested type representation. Query uses existing optional language-api DTO DocumentPath only; SDL parser not in query graph; neutral shape alone no authority. Requires exact doc1-typed selected Types graph and corresponding Model path branch; no actual live document provider or policy fence.

Select separate default-off query-doc1-path-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/document_path.rs, language/document/mod.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-D1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [document_path.contract.md](../../crates/samueldb-query/src/execution/document_path.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/language/document/mod.contract.md) · [document.contract.md](../../crates/samueldb-model/src/document/document.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/document/mod.contract.md) · [path.contract.md](../../crates/samueldb-model/src/document/path.contract.md) · [types.md](crates/types.md) · [Cargo.toml.contract.md](../../crates/samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-types/src/lib.contract.md) · [value.contract.md](../../crates/samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../crates/samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../crates/samueldb-types/src/map.contract.md) · [array.contract.md](../../crates/samueldb-types/src/array.contract.md) · [composite.contract.md](../../crates/samueldb-types/src/composite.contract.md) · [137-sdl-d1-path-state-and-bounds.md](137-sdl-d1-path-state-and-bounds.md).

**REQ-36BF91CCD9FB696A0F62-R196-01.** The selected QUERY-DOC1-path-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-36BF91CCD9FB696A0F62-R196-01 (NotRun; verifies REQ-36BF91CCD9FB696A0F62-R196-01).** Fixture documents 1 n={k:Text("X")}, 2 n=Null, 3 n legitimate absent; SELECT n.k yields Present("X"), Missing, Missing. Direct n gives object (not admitted scalar projection) or explicit Null/Missing according leaf context; filter IS MISSING on n.k admits 2,3; ordinary equality only ID1. LIMIT0 with denied hidden field refuses. Invalid source required child cannot construct. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-DOC1-path-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
