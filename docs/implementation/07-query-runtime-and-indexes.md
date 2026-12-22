---
document_id: "SDB-DOC-569789AECF26140AACA4"
title: "Query pipeline, operators, indexes and incremental view plan"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 6
package_revision: 188
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/07-query-runtime-and-indexes"
contract_level: 3
design_path: "docs/implementation/07-query-runtime-and-indexes.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-569789AECF26140AACA4-R164-01","REQ-569789AECF26140AACA4-R166-01","REQ-569789AECF26140AACA4-R186-01","REQ-569789AECF26140AACA4-R188-01"]
test_ids: ["TEST-569789AECF26140AACA4-R164-01","TEST-569789AECF26140AACA4-R166-01","TEST-569789AECF26140AACA4-R186-01","TEST-569789AECF26140AACA4-R188-01"]
referenced_requirement_ids: ["F17"]
prior_document_sha256: "47aa584554a33a1e7208a6f637222d754547704281ecb41a829ee5270ba3d4c4"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2f51be85d28ad6bc2267296fc9bb6d4b3cecf47bc844ab932702366ff6ec996a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-569789AECF26140AACA4-R164-01","test":"TEST-569789AECF26140AACA4-R164-01","status":"NotRun"},{"requirement":"REQ-569789AECF26140AACA4-R166-01","test":"TEST-569789AECF26140AACA4-R166-01","status":"NotRun"},{"requirement":"REQ-569789AECF26140AACA4-R186-01","test":"TEST-569789AECF26140AACA4-R186-01","status":"NotRun"},{"requirement":"REQ-569789AECF26140AACA4-R188-01","test":"TEST-569789AECF26140AACA4-R188-01","status":"NotRun"}]
---

# Query pipeline, operators, indexes and incremental view plan

**Revision 082:** [Distributed fragment execution](../../crates/samueldb-query/src/execution/distributed.contract.md) now specifies query coverage rather than replica placement; [index candidate authority](../../crates/samueldb-index-api/src/index_scan.contract.md) stays distinct from authoritative output.

**Revision 080:** [Outer join match state](../../crates/samueldb-query/src/execution/join.contract.md), [semantic rewrite checks](../../crates/samueldb-query/src/optimizer/rules.contract.md) and [mandatory input completion](../../crates/samueldb-query/src/physical_plan.contract.md) specify counterexamples for false equivalence.

**Revision 053:** [Scoped design refinement](357-r053-query-depth-contract.md); applies only to the named candidate profiles.

**Revision 051:** [Scoped design refinement](347-r051-query-engine-contract.md); applies only to the named first profiles.

**Revision 048:** [Scoped design refinement](322-r048-query-index-contract.md); this takes precedence for its named first profiles only.

**Revision 023:** [UIR and authority reconciliation](107-sdl-universal-ir-and-authority.md) gives SDL and SQL a common bound query interface. Logical plan/binder authority remains here, not in frontend crates.

**Revision 022:** [SQL-J1](101-sqlj1-dialect-and-binding.md) captures the first exact join algorithm and [proof obligations](103-sqlj1-plan-parity-and-failures.md) for alternative plans. No optimization is qualified by default.

**Revision 021:** [SQL0](97-sql0-dialect-and-entry.md) takes a deliberately bounded read-only portion of this design, with a separate feature flag and reference results. It does not activate full F17, prepared handles, writes, or arbitrary optimization.
**Owners:** query plus index providers. **G2 minimal SQL and exact scan, G6 other frontends.** Administrative commands are typed API first, not ad hoc engine hooks.
 
SQL initial grammar supports SELECT/FROM/WHERE, column projection, ORDER BY/LIMIT/OFFSET, simple inner joins, GROUP BY with COUNT/SUM, INSERT/UPDATE/DELETE with bound values, BEGIN/COMMIT/ROLLBACK and basic DDL through catalog. Reject syntax outside declared subset at parse; semantically unsupported features reject at bind with source span. No implicit application dialect compatibility. Bool logic has SQL UNKNOWN; WHERE filters only TRUE. NULL sorts last for ascending, first descending unless clause overrides; ties do not promise stable order absent unique ORDER BY. SUM exact numbers does not coerce to float; empty SUM null, COUNT of * counts rows, COUNT(value) skips null. Casts validated by numeric profile. All variants consume scoped policy and context once per pinned query; reauthorize before subsequent output batches for long requests when policy changed.
 
Plan nodes: Scan(scope,snapshot,required_columns); Filter; Project; Join(kind, keys, residual); Group(aggregates, exact_context); Sort(typed_keys); Limit; IndexScan(descriptor, range, predicate_refine). Bind attaches output types and reference snapshots, plus estimated cost/budget. Reference executor pulls bounded typed batches, checks cancellation between reservations, uses nested-loop join and stable comparator for ordered scan; planner may pick hash join only for named equality domains, range scan only qualified comparator, spills only with storage/policy. Deadline before ordered top-N completion must return failure, not a falsely complete truncated result. Every Source/Next/Close releases owned child reservations and snapshot pin. Plan cache key includes schema, policy, collation, provider flags and numeric context. Explicitly reject unsupported mix of multiple query frontends in one G2 plan.
 
Index API create_shadow, add_baseline(range), apply_committed_change, verify, activate(epoch), seek(snapshot, comparable_bound), retire. Main index descriptor includes object+field IDs, key ordering/comparator, flags, generation and caught-up commit position. Indexes update atomically with active main record set or remain rebuildable and ineligible. For hash identity use canonical typed key bytes and collision verification. Range keys G2 support signed integers via reference typed comparator, binary lexicographic text and fixed composites; unknown order cannot use sort optimization. Spatial/full-text/bitmap/vector/graph provide candidates then apply exact filter as declared. No ANN qualifier means exact; ANN opt-in reports metric/recall profile. Materialized view exports its applied frontier and is not source of truth.
 
## Required tests
Plan/scan differential over nulls, missing and equal comparator cases; no loss for filter before join/pushdown; index activation during inserts/updates; denied field not present in plan diagnostics; canceled sort cleans encrypted spill; full-text analyzer version mismatch; ANN label compared to exact baseline. Same test runs via Rust and supported SQL frontend.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L22: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L24: literal candidate | Review context |
| Requirements | L22: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L18: literal candidate | Review context |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L20: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L22: literal candidate | Review context |
| Scalability | L22: literal candidate | Review context |
| Determinism | L20: literal candidate | Review context |
| Resource safety | L22: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | L20: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L20: literal candidate | Review context |
| Observability | L24: literal candidate | Review context |
| Testing | L26: Required tests | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Query pipeline, operators, indexes and incremental view plan | Review section |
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


## Revision 164 — Typed reference query and advisory index reconciliation

G1-V-Q0 is the working name of a proposed separate opt-in Rust-only design cell over a synthetic volatile G1-V read transaction. It is not a new catalog or a D1/ID1 feature. Scope: one immutable base Relation identity, implicit main namespace, complete ascending primary-key scan using the existing Integer numerical or Text/Bytes payload comparator, optional bound filter, and an explicit nonempty duplicate-free ordered FieldId projection. The host borrows an already admitted Read transaction, not a write overlay. No public continuation, LIMIT/order syntax, sorting operator, joins, language text, planner rewrites, external/index provider, disk spill, wire, D1C or distributed path. Internal paging is an implementation of the exact full range, not output. No scan starts until the whole request binds and authorizes, including primary order-field use and guarded branches. No caller-provided comparator, grant or root can substitute the owner decision. Existing SQL0 remains a distinct adapter.
Bind exact Bool, BigInteger, BigDecimal, BigRational, Text and Bytes, with typed Null where allowed. Value operands are fields and immutable supplied typed values or contiguous 1-based frozen parameter slots; Comparisons require identical types, Bool only =/<>; same registry comparers as 73/98. Predicate nodes BoolValue, Compare, IsNull/IsNotNull, NOT, AND, OR; no coercion, cast, user callback or custom collation. A missing required stored slot is an invalid row, not Null. SQL0's documented truth and evaluation rules apply only to these shared predicate semantics: typed ordinary Null comparison produces UNKNOWN; false AND and true OR short circuit left first, UNKNOWN evaluates the right; only TRUE survives. Invalid types/rights anywhere refuse at bind; predicate error on a reached step aborts private output. Do not manufacture new externally callable fallible functions to exercise the fault test seam. Fixed column order, no output widening.
Before release, verify full qualified scan exhaustion across all pages, strict ascending key witness without repeats, unchanged original cut and valid live scope. Close internal cursors, then atomically transfer the charged result through the owner gate while parent and output-attempt registrations remain valid. On refusal discard staged rows and close only child resources. End by caller is not caused by query failure. True empty query has authorized schema and independent complete scan evidence. Effective scope/budget errors are not empty rows. Existing model values are returned in-process; no new storage/wire encodings.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md) · [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-569789AECF26140AACA4-R164-01.** G1-V-Q0 MUST deliver only a fully qualified ordered projection from one explicitly admitted immutable read cut, after authorization for all references and final transfer fencing.

**TEST-569789AECF26140AACA4-R164-01 (NotRun; verifies REQ-569789AECF26140AACA4-R164-01).** NotRun: obtain old read cut then commit a qualifying row at a new cut; scan old cut across internal pages and assert exact old key order, typed Null behavior and result column order; end old read immediately before final release and assert no result.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 166 — Architecture and owner boundary reconciliation

Q0’s frozen read is host-bound via Core generic extension and Transaction-owned single-attempt port; no controller or provider visibility in Query. Qualified owner end, full scan witness, drained child, original live parent and prepaid result are independent obligations. No retained Q0 data changes existing G1-V admission, scope, ordering, representation or close behavior.

Controlling design references: [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md).

**REQ-569789AECF26140AACA4-R166-01.** Host handoff MUST prove exact capability composition, exhaustion and independent cleanup before considering a result closed; unchecked byte/row parity cannot stand in for authorizations or closure.

**TEST-569789AECF26140AACA4-R166-01 (NotRun; verifies REQ-569789AECF26140AACA4-R166-01).** NotRun: Produce identical typed rows via a mock cursor with fabricated terminal coverage. Result stays unqualified. Repeat through original owned parent, same-scope witness and drained child to reach proposed atomic finish.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 186 — Proposed Q0-ORDER1 exact local ranking

### Proposed independent cell: Q0-ORDER1 local exact ordering

This is a design candidate, not an extension of existing Q0, SQL0-Q0, SQL-J1, SDL-Q0, grouping, or released capability. The original Q0 continues to reject ORDER BY/sort. If approved for later implementation, expose the candidate only through a separately admitted typed Rust profile. No textual syntax, CLI, wire, checkout or Cargo changes are authorized.

**Request and authorization.** Admit one local volatile immutable G1-V Relation on the original explicitly admitted read cut. Require one single declared Integer field, nullable allowed; proposed direction ascending and NULL last, both fixed for this cell. Optional existing Q0 filter and explicit nonempty ordered projection retain their existing contracts. Bind the order key independently, including when not projected; authorize its use to reveal relative order, not merely the fields returned. Existing primary ordering authorization still applies. Checks must finish before opening a scan even if the relation is empty. No expression, implicit coercion, numeric conversion, caller comparator, write overlay, hidden spill, offset/limit, top-k, or rewrites. Any excluded combination refuses the candidate without a fallback.

**Identity and ranking.** Observe only the original ascending primary-key scan. Assign a checked private encounter ordinal to each filter-accepted row exactly once on the serial full scan. Rank mathematical Integer ascending, then NULL; equal Integer values and NULL peers compare ordinal ascending. The ordinal is an attempt-local representative of already authorized primary order, not row identity or a restart key. It is never returned, serialized or compared across cuts. Ties retain each row, even when projected rows are byte-identical. Valid zero, NULL and missing/corrupt field are distinct; missing cannot be a NULL substitute. Use exact typed order rather than encoded bytes, floating conversion or observed thread arrival.

**Work and custody.** Stage owned keys and projected values, with one retained allocation accounting basis per actual buffer; keep pinned input/read obligations until their owner confirms drain. After the exhausted original scan, sort checked indices into immutable staging with a deterministic bottom-up merge: adjacent runs start at width one, merge left to right by rank, double width using checked bounded endpoints until a single permutation remains. Empty and singleton buffers do not allocate merge scratch. Admit both index buffers and exact retained/scratch work before allocation; comparisons can cost more than fixed machine words, so charge reached exact Integer work before comparison. Materialize the projection-only output in permutation order with paid backing; never promote temporary retention into delivered custody without Resource's exact transfer. Drop key/index scratch outside final gate. A capacity, counter or work failure at any point refuses the whole output; there is no semantic row cap or implicit truncation. Report typed cause through existing owners, no new public error codes.

**End and cancellation.** Original coverage, EOF/drain, same still-live parent and authorized attempt, exact fit and one Core transfer remain independent gates. Fully sorted internal rows are not success. No prefix, snapshot replacement, sub-plan retry, alternate source or partial result. Zero-row success still needs real complete scan and final transfer. An interrupted scan or sort/copy attempt privately drains and settles acquired obligations; spent work is not refunded.

**Independent fixture O-01.** In ascending primary identity 1..7, use (order key, label): (9007199254740993,A), (NULL,B), (9007199254740992,C), (−1,D), (NULL,E), (9007199254740992,F), (0,G). With no filter and only label projection, exact output is D,G,C,F,A,B,E. With the already bound filter excluding row 3, C alone drops: D,G,F,A,B,E. The two NULL entries, and the two equal numeric entries, each preserve their original relative position. These are specified expectations, not execution evidence.

Controlling design references: [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [physical_plan.contract.md](../../crates/samueldb-query/src/physical_plan.contract.md) · [logical_plan.contract.md](../../crates/samueldb-query/src/logical_plan.contract.md) · [executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [budget.contract.md](../../crates/samueldb-resource/src/budget.contract.md) · [99-sql0-reference-plan-and-results.md](99-sql0-reference-plan-and-results.md).

**REQ-569789AECF26140AACA4-R186-01.** The proposed Q0-ORDER1 cell MUST remain separately admitted and order exact Integer/NULL ranks using the authorized original primary encounter order without modifying baseline Q0.

**TEST-569789AECF26140AACA4-R186-01 (NotRun; verifies REQ-569789AECF26140AACA4-R186-01).** O-01: complete primary scan contains large adjacent integers, equal keys and NULL peers; verify the exact projection using the independent row oracle.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

### Reference permutation and resource boundary fixtures

For the seven-row Rev186 golden, indices below are zero-based encounter ordinals. Freeze unfiltered stage indices 0,1,2,3,4,5,6. The proposed reference merge passes produce:

| Width consumed | Complete next buffer |
|---|---|
| 1 | 0,1,3,2,5,4,6 |
| 2 | 3,2,0,1,6,5,4 |
| 4 | 3,6,2,5,0,1,4 |

Final labels D,G,C,F,A,B,E. This is an independently specified documentary oracle, not an implementation result. Extra proposed cases:

- O-20: N=0 and N=1, no permutation allocation; original exhausted/drained proof and charged projection required.
- O-21: N=7 odd tail, require complete pass permutations and exactly seven index writes per pass (21 total after identity initialization), no uninitialized slots and no duplicate index.
- O-22: interrupt just before final write of a pass, after prior pass complete. Prior buffer is not a complete ranking; no output transfer; discard scratch and drain.
- O-23: two equal projected labels with different hidden key rank; compare original ordered list with multiplicity, not a set. Neither hidden key nor ordinal appears in result. Independently observe grant revocation or missing source closure; neither matching output nor stage count qualifies the result.
- O-24: simulate N and width near checked representation boundary using metadata arithmetic only, no huge allocation. Verify endpoints increase within N or refuse before work; denial of actual second buffer causes no first-pass writes.
- O-25: compare completed case under changed page boundaries while preserving source and accepted order; independent identical ordered projection and actual closure are required. Changed cut may produce different output and is not a replay of the first case.

All tests remain NotRun against SamuelDB.

Controlling design references: [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [physical_plan.contract.md](../../crates/samueldb-query/src/physical_plan.contract.md) · [executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) · [reproducibility.contract.md](../../crates/samueldb-query/src/reproducibility.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md).

**REQ-569789AECF26140AACA4-R188-01.** Ordered-cell conformance MUST separately observe complete permutation, inherited source proof, exact output list and one admitted transfer; matching sorted values alone are insufficient.

**TEST-569789AECF26140AACA4-R188-01 (NotRun; verifies REQ-569789AECF26140AACA4-R188-01).** O-20 through O-25: compare empty, singleton, odd-tail, interruption, duplicate projection, boundary and replay controls.
