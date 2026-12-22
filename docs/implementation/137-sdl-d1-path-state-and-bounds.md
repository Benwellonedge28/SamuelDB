---
document_id: "SDB-DOC-8D450BB3208065A3DC6B"
title: "SDL-D1 path resolution, Missing and Null"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/137-sdl-d1-path-state-and-bounds"
contract_level: 3
design_path: "docs/implementation/137-sdl-d1-path-state-and-bounds.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8D450BB3208065A3DC6B-R195-01","REQ-8D450BB3208065A3DC6B-R196-01"]
test_ids: ["TEST-8D450BB3208065A3DC6B-R195-01","TEST-8D450BB3208065A3DC6B-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "8fb01358d7b9365a181b795b12d6774510c9bc70c05466d4c0804caa62e19fa4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "67cddcb1abebec10d89850f15f16cf087658eeab6a4ac6f3fb09a37f2a229551"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-8D450BB3208065A3DC6B-R195-01","test":"TEST-8D450BB3208065A3DC6B-R195-01","status":"NotRun"},{"requirement":"REQ-8D450BB3208065A3DC6B-R196-01","test":"TEST-8D450BB3208065A3DC6B-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-D1 path resolution, Missing and Null

**Candidate design.** The [document syntax](136-sdl-d1-document-and-hierarchy-profile.md) binds each path to typed steps. The document model owns shape rules; query executes inside one authorized row. Neither path metadata nor property values can be interpreted as executable syntax.

| Condition | Required result | Forbidden shortcut |
|---|---|---|
| Leaf contains valid typed value | Present(TypedValue) | Convert to locale text or host float to compare |
| Leaf is explicitly null and nullable | Null of declared leaf type | Treat it as missing |
| Optional field absent, legal index outside the present array, or nullable ancestor blocks traversal | Missing | Treat descendant as explicitly null; a direct path to null ancestor is Null |
| Required field absent, present item wrong type, or non-nullable leaf null | Integrity/InvalidDocument | Default, skip malformed row, or fabricate Missing |
| Step violates descriptor (member on array, numeric index on object, unknown field) | Bind-time InvalidPath/Unsupported | Scan rows to find a shape that happens to work |
| Hidden field or no right to infer existence | Non-disclosing refusal under policy | Report Missing, enumerate hidden prefix, or leak value in error |

For a present array compare the canonical requested index with checked length before narrowing or allocating. Out of range is Missing; if resource/verification refusal prevents checking, report that refusal instead. A required field in an existing object must exist, while a required child of a legitimately absent optional parent is not corrupted. The known leaf type accompanies Null/Missing. Keep absence a distinct state, not a new CV1 scalar or an SDK JSON null by default.

Ordinary comparison of either Null or Missing is UNKNOWN; only TRUE passes WHERE. `IS NULL` tests explicit Null; `IS MISSING` tests Missing. Negations invert only the corresponding predicate (Missing satisfies IS NOT NULL). Require both negations or a typed value test for usable presence. No auto cast between exact numeric types.

Bind paths and reserve resources before decoding deeply nested values. Account for spans, counts, offset math, depth, field lookup, and returned bytes. A prevalidated view or streaming validator is allowed only when it can prove required shape, exact member uniqueness and schema for this snapshot. Path indexes are hints, not evidentiary replacements. Release query-owned resources on cancel/revocation and publish no partial ordinary result. Use [document path](../../crates/samueldb-model/src/document/path.contract.md) and [query validation](../../crates/samueldb-query/src/validation.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L14: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L14: literal candidate | Review context |
| Resource safety | L14: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L14: literal candidate | Review context |
| Recovery | L18: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L16: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

MODEL-DOC1-path-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Use native supplied descriptor tree and immutable typed document tree, finite verified extent, distinct typed Member(Text) and Index(exact unsigned). Before traversing validate known descriptor route for each step and required field type; do not inspect runtime shape to discover unknown property. Caller synthetic fixture authorizes full supplied tree; real path permission binding remains outside. A present typed leaf Present(Value), nullable leaf explicit Null, allowed absent optional ancestor or in-range descriptor but out-of-range actual slot Missing; required field missing from present object, wrong actual type, nonnullable Null fail. For array compare exact index to checked length before usize conversion, no allocation for absent; terminal declared leaf type accompanies Null/Missing. No duplicate object fields in verified fixture; present object entry matching uses exact UTF-8, no normalization; budget worst-case linear lookup/search across supplied map member count. Complete traversal produces one typed state, no patch or query result.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus document/document.rs, document/mod.rs, document/path.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

DOC1-path positive helper design remains held in this revision: existing G1-V Types graph excludes array, map and composite carriers. No inherited nested Value, private collection profile or duplicate model-local type authority may substitute. Resolve exact Types-owned nested interface, role graph and scope approval first.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [document.contract.md](../../crates/samueldb-model/src/document/document.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/document/mod.contract.md) · [path.contract.md](../../crates/samueldb-model/src/document/path.contract.md).

**REQ-8D450BB3208065A3DC6B-R195-01.** The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority.

**TEST-8D450BB3208065A3DC6B-R195-01 (NotRun; verifies REQ-8D450BB3208065A3DC6B-R195-01).** Governing profile-level acceptance: Fixture n nullable object with required child k: n=Null yields Null for n, Missing for n.k; n={} yields integrity error for n.k; present n={k:Text("v")} yields Present. Object key "0" differs Index(0); array [] index 0 Missing. Invalid descriptor, incomplete source or insufficient grant no result. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

MODEL-DOC1-path-pure: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Use coordinated DOC1-TYPED Types owner default-off doc1-typed branch (g1-v plus exactly array/map/composite). Types owns immutable charged flat postorder DocDescriptor/DocValue carrier separate from closed baseline Value, its complete validating constructors and independent charged clone. Model consumes only borrowed DocDescView.kind/nullable/member_decl(exact CheckedText)→Option<MemberDecl {optional,child}>/seq_child and DocView.descriptor/state Null|Scalar(&Value)|Object|Seq, member(exact CheckedText)→Missing|Present, seq_len exact u64, seq_index(canonical nonnegative BigInt)→Missing|Present. No model-owned recursive value, no nested CV1/storage schema, no direct Type/Numeric/resource new edge. Establish exact approved synthetic scope and every descriptor path-use role before actual node access; descriptor route typed Member/Index must match container kind, declared member and homogeneous seq child, nullable/optional state. Determine final leaf descriptor along full path before traversal. During traversal legitimate absent optional field, out-of-range legal index, or nullable ancestor gives typed descendant Missing per Doc137; direct explicit Null yields Null of declared type; required missing from present node, malformed source or invalid descriptor path refuses. For positive scalar leaf return exact borrowed scalar or its independently charged owner copy as required by fixture caller; no generic JSON or recursive public projection. Denied prefix cannot yield Missing. Model uses exact same DocDescriptor identity and never closes Types-owned source borrow early. Scope closure requires coordinated public Types doc1-typed role set and same manifest selector, actual source/graph remain NotRun.

Select separate default-off model-doc1-path-pure native library branch only. Preserve existing exact qualified G1-V Model library 13 roles plus 73 transitive owner roles, add only document/document.rs, document/mod.rs, document/path.rs. Model normal edges types/schema/catalog/core/error unchanged. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [document.contract.md](../../crates/samueldb-model/src/document/document.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/document/mod.contract.md) · [path.contract.md](../../crates/samueldb-model/src/document/path.contract.md) · [types.md](crates/types.md) · [Cargo.toml.contract.md](../../crates/samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-types/src/lib.contract.md) · [value.contract.md](../../crates/samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../crates/samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../crates/samueldb-types/src/map.contract.md) · [array.contract.md](../../crates/samueldb-types/src/array.contract.md) · [composite.contract.md](../../crates/samueldb-types/src/composite.contract.md).

**REQ-8D450BB3208065A3DC6B-R196-01.** The selected MODEL-DOC1-path-pure fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-8D450BB3208065A3DC6B-R196-01 (NotRun; verifies REQ-8D450BB3208065A3DC6B-R196-01).** Typed n nullable map with required child k: n=Null yields Null for n and Missing for n.k; n={k:Text("ok")} yields Present. n={} cannot construct (required absent). Map member "0" and Index0 distinct; sequence legal index equal len Missing. Denied prefix or wrong descriptor refuses without traversal. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
