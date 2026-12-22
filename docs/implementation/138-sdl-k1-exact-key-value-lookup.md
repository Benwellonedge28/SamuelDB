---
document_id: "SDB-DOC-A8F7A656F3D77820EBA1"
title: "SDL-K1: exact typed key-value lookup"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/138-sdl-k1-exact-key-value-lookup"
contract_level: 3
design_path: "docs/implementation/138-sdl-k1-exact-key-value-lookup.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A8F7A656F3D77820EBA1-R194-01"]
test_ids: ["TEST-A8F7A656F3D77820EBA1-R194-01"]
referenced_requirement_ids: ["F16","F83"]
prior_document_sha256: "b8562869755a350364d3596149fb3130043322540acf03e76b8c6c61b50a56b0"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "74ef7dae63df60065a37ce2e04b6601f4e96d3e9615b6a47a3901d60a9f7ed89"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A8F7A656F3D77820EBA1-R194-01","test":"TEST-A8F7A656F3D77820EBA1-R194-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# SDL-K1: exact typed key-value lookup

**Revision 030 design candidate · F16/F83.** SDL-K1 exposes one authorized point-read, not a namespace scan, document path merged into a key, write batch or cache bypass. Separately negotiate it over [G1-V](85-g1v-embedded-api-and-snapshots.md) or [D1C KV](73-d1c-rows-keys-and-reads.md) after the corresponding typed path qualifies. D1C values are non-null; SDL-K1 does not introduce a nullable KV type.

```text
lookup = LOOKUP ident KEY key_atom RETURN VALUE [";"] EOF
key_atom = param | int_lit | string
```

SDL-0 lexing and typed parameter declarations apply. Integer, Text and Bytes are admitted key domains when declared by the namespace; Bytes uses a typed bound parameter. No NULL key, implicit textual alias, normalization, prefix or multi-get. Example: `LOOKUP ratios KEY "one-third" RETURN VALUE` can return exact Rational 1/3 from an authorized qualified store.

1. Verify profile, scoped lookup and result rights before revealing names. Bind immutable KV object using the pinned catalog. Check expected exact key type and qualified codec. No cross-scope lookup, searching alternative forms or namespace fallback. Invalid key/profile, budget error or denied access must not be represented as verified absence.
2. Use the existing scoped authoritative point-read/MVCC port. Exact canonical bytes **and type** identify the key; Text and Bytes with similar display are different. Empty bytes/text can be valid within the descriptor. A tombstone or proven absent row maps to NotFound at this snapshot, not an empty value and not proof of absent history.
3. Return tagged Found(TypedValue, authorized visible version evidence) or verified NotFound. Sensitive existence follows the existing non-disclosing authorization policy. A later KV type supporting explicit Null would need distinct Found(Null); this initial profile rejects it. Recheck scope at delivery and release query-owned handles, no mutation or durable receipt.

Use existing [KV model](../../crates/samueldb-model/src/key_value/entry.contract.md), [catalog binding](../../crates/samueldb-catalog/src/catalog.contract.md) and [MVCC visibility](../../crates/samueldb-mvcc/src/visibility.contract.md). No dedicated KV executor or new storage bytes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L12: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Invariants | L12: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L6: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L12: literal candidate | Review context |
| Compatibility | L12: literal candidate | Review context |
| Observability | L14: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: literal candidate | Review context |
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


## Revision 194 — Scoped design closure

Use Doc138 exact production: LOOKUP ident KEY key_atom RETURN VALUE [";"] EOF ; key_atom = param | int_lit | string. Pin SDL edition 0.1 and explicit K1 profile; no silent SQL/SDL-Q0 fallback. Existing SDL-0 UTF-8 lexer, ASCII whitespace, ASCII-fold bare identifiers, quoted backticks preserve exact UTF-8 with doubled delimiter, double-quoted string uses doubled quote only. Reject empty/NUL identifiers, comments, script batches or trailing content. Parameter $bare_name is ASCII case sensitive. Tagged INT string accepts optional adjacent ASCII minus and one or more ASCII digits, normalized only by exact owner, no host integer. Literal Text is exact UTF-8, no Unicode normalization; Bytes only typed parameter. No bool/Null/decimal/rational key, naked numeric token, dynamic path, multiget, prefix, WHERE, ORDER/LIMIT, arithmetic, writes or nested expression. One referenced slot or none; host supplies exactly one typed matching argument or none. Duplicate/missing/extra/wrong typed values refuse before point. Parser consumes entire syntax including EOF under scoped source/span/token/work budget; source bytes/token/AST/inert request retained with exact extent/spans and charged backing; privately dispose on refusal. A parameter is a typed host value, never grammar text. Neutral request carries explicit edition/profile, namespace atom and key category with source spans; no authorized descriptor/handle, policy, query execution or runtime result. Binding and executable Get remain downstream.

One explicit local G1-V Read parent, one originally owner-bound immutable KV descriptor in same synthetic tenant/main and incarnation. No D1C, writer-overlay, unrelated model, provider discovery, remote/history or durable retry. Descriptor must be supplied by already registered trusted adapter under captured catalog epoch/cut and exact opaque owner-issued KV ObjectRef: identity, kind, exact name, key/value domain and current purpose are not user-constructible fields. If unavailable, stale, other cut/instance/tenant, wrong kind or unqualified current rights, refuse before Get; no independently fetching latest descriptor or raw name fallback that could expose a Relation. Query verifies lexical name against original descriptor and exact key type, authorizes namespace/key-use and result use, produces canonical typed Key through existing type/numeric owners. Input name is not a capability. Host sends neutral request and scoped Read to Query via existing owner-bound generic extension, selects once by Core/Transaction k1-read-extension. Query owns binding and one native Get semantic request, not a result authority, capability, new token, provider or scan attempt. Transaction creates one owner-held private PointAttempt under the original Read, invokes native point Get semantic route exactly once using exact opaque KV descriptor and canonical Key. Never public intermediate Get or exposed RowOrValue then check kind; no second provider lookup. Transaction validates exact returned type, key, original cut/version evidence and complete qualified point resolution, obtains separate PointChildDrained witness; failure, unverified absence or cleanup never maps to NotFound. Core sole final eligibility orders original owner/adapter, live parent, local policy revision, original pinned cut, deadline/cancel, owner point proof/drain and exact moved charged output against local invalidation and Close/End. Consume one existing owner-held transfer right; no Query-owned result release or scan witness, arbitrary callback, lock nesting, allocation, I/O or nontrivial destructor inside final fence. Cancel/fence first: no ordinary result; transfer first: receiver owns result, later cancellation not retroactive. Residual ticket disposal outside gate; unresolved cleanup remains owner-held. Neither query interpretation nor provider result alone constitutes completion.

Use original model G1vReadRequest Get and G1vReadResult Found(entry with typed_key matching input, non-null scalar Value, original committed visible position) or authorized verified NotFound. The narrow role rejects wrong kind, Page/Staged, Null, wrong key/type/version, inconsistent cut and incomplete point proof before transfer. No fresh public carrier, receipt, cursor, secondary projection copy or separate native Get result publication. Existing model accessors may inspect the moved Value and version; key is the already scoped operand. NotFound says only verified absence at this exact read cut, not deleted history, unknown evidence or permission absence. Exact guard/input/result custody and bounded work apply to parse/bind/point phases; reserve before fallible allocation and use measured logical capacity per prior G1-V owner contracts. Nothing changes semantic digit precision or uses arbitrary hardcoded limits.

Proposed separately selected default-off sdl-k1-local cell. Use existing G1-V embedded target and base graph, with optional Query/sdl-k1-local and SDL/sdl-k1-local, and owner Core/Transaction k1-read-extension. No direct host-to-language-api edge. Query selects q0-reference shared roles plus existing allowed optional language-api/neutral-sdl-k1-local; eight inherited normal edges catalog/types/numeric/model/transaction/security/resource/error and that ninth neutral edge. SDL uses only language-api/neutral-sdl-k1-local,error,resource; language-api error only. No external, build, macro or additional dev edges, all-features union, implicit SDL-Q0/SQL activation or separate parser. Selected shared modules do not authorize scan on K1 route. Actual manifests/compiled graphs remain NotRun.

Exact Query source roles (15, relative to src): cancellation.rs, execution/executor.rs, execution/filter.rs, execution/mod.rs, execution/operator.rs, execution/pipeline.rs, execution/policy_barrier.rs, expression.rs, lib.rs, logical_plan.rs, parameter.rs, physical_plan.rs, profile.rs, statement.rs, validation.rs.
Exact SDL source roles (10): lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/key_lookup.rs.
Exact language-api source roles (7): diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/lookup.rs.
Inherited Model G1-V roles (13): adapter.rs, key_value/entry.rs, key_value/mod.rs, key_value/namespace.rs, lib.rs, model.rs, model_descriptor.rs, model_id.rs, relational/column.rs, relational/constraint.rs, relational/mod.rs, relational/row.rs, relational/table.rs. No new Model source or dependency. Core/Transaction preserve exact selected G1-V/Q0 source path and edge graph. Only two previously held Rust companions enter this proposed narrower scope: SDL parser/key_lookup.rs and language-api surface/lookup.rs. All other roles inherit existing scoped handoff coverage; no broad crate maturity promotion.

Independent mathematical fixture oracle: ratios Text→Rational has "one-third"→1/3 and decomposed e+U+0301→-3/4; precomposed U+00E9 absent under exact raw UTF-8. Blobs Bytes→Bytes has empty key→[FF] and [7A]→empty Bytes (Found not NotFound). Integers Integer→Text has 9007199254740993→"wide", adjacent 9007199254740992 absent, Text "9007199254740993" refuses before Get. Each invocation has one original owner-bound KV descriptor on same frozen Read; eligible case calls one private native Get, zero scans/writes and one Core terminal selection; refusal before dispatch gives zero point calls. Valid K1 grammar with wrong object kind, no matching typed parameter/extra/duplicate or wrong case, malformed integer or suffix, mismatched scope or typed key yields no ordinary outcome. Unproved absence, wrong return domain/Null, mismatched original version/cut, provider refusal, unresolved child drain or cancellation-first/policy-first yield no Found/NotFound. Replaced live root after pin does not rebind lookup. Release-first preserves moved result. Test counts point operation, scope binding, charge ownership and final transfer separately. Ordering/cap not applicable (zero-or-one point result), no hidden scan/cursor/paging. All actual test cases NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [140-sdl-document-kv-fixtures-and-paths.md](140-sdl-document-kv-fixtures-and-paths.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [namespace.contract.md](../../crates/samueldb-model/src/key_value/namespace.contract.md) · [model.contract.md](../../crates/samueldb-model/src/model.contract.md) · [key_lookup.contract.md](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md) · [lookup.contract.md](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md).

**REQ-A8F7A656F3D77820EBA1-R194-01.** The K1 point subcell MUST accept one complete admitted lookup, bind original authorized KV descriptor and exact key, and produce only one native point outcome selected at original Core gate.

**TEST-A8F7A656F3D77820EBA1-R194-01 (NotRun; verifies REQ-A8F7A656F3D77820EBA1-R194-01).** K1-01–09: perform exact-domain, parser/binder, original pin, malformed result, refused absence, cutoff/cancel race, graph and charge controls specified above; compare independent fixture and actual owner counts.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
