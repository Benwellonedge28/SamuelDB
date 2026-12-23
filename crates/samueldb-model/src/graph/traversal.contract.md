---
document_id: "SDB-DOC-A6B3C9B519B3079D835A"
title: "Rust contract: crates/samueldb-model/src/graph/traversal.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/graph/traversal.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/graph/traversal.contract.md"
implementation_path: "crates/samueldb-model/src/graph/traversal.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A6B3C9B519B3079D835A-F7DBDA700C","REQ-A6B3C9B519B3079D835A-DBDCF8E3CB","REQ-A6B3C9B519B3079D835A-R152-01","REQ-A6B3C9B519B3079D835A-R152-02","REQ-A6B3C9B519B3079D835A-R165-01","REQ-A6B3C9B519B3079D835A-R193-01","REQ-A6B3C9B519B3079D835A-R195-01","REQ-A6B3C9B519B3079D835A-R196-01","REQ-A6B3C9B519B3079D835A-R196-02","REQ-A6B3C9B519B3079D835A-R234-01"]
test_ids: ["TEST-A6B3C9B519B3079D835A-14F7D18269","TEST-A6B3C9B519B3079D835A-DC9504B2F7","TEST-A6B3C9B519B3079D835A-B42D054B72","TEST-A6B3C9B519B3079D835A-R152-01","TEST-A6B3C9B519B3079D835A-R152-02","TEST-A6B3C9B519B3079D835A-R165-01","TEST-A6B3C9B519B3079D835A-R193-01","TEST-A6B3C9B519B3079D835A-R195-01","TEST-A6B3C9B519B3079D835A-R196-01","TEST-A6B3C9B519B3079D835A-R196-02","TEST-A6B3C9B519B3079D835A-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P034","P057","P099"]
prior_document_sha256: "88b90b7c934725d1379c67f4c9de8e5f23efe38786eb03c68d40589a8081c9ba"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a0ab330494bf9abb5607dd001e7dad721105c907041ac8e926468230997de0d4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A6B3C9B519B3079D835A-F7DBDA700C","REQ-A6B3C9B519B3079D835A-DBDCF8E3CB"],"dependency":["TEST-A6B3C9B519B3079D835A-B42D054B72"],"verification":["TEST-A6B3C9B519B3079D835A-B42D054B72"]}}
paired_requirement_tests: [{"requirement":"REQ-A6B3C9B519B3079D835A-R152-01","test":"TEST-A6B3C9B519B3079D835A-R152-01","status":"NotRun"},{"requirement":"REQ-A6B3C9B519B3079D835A-R152-02","test":"TEST-A6B3C9B519B3079D835A-R152-02","status":"NotRun"},{"requirement":"REQ-A6B3C9B519B3079D835A-R165-01","test":"TEST-A6B3C9B519B3079D835A-R165-01","status":"NotRun"},{"requirement":"REQ-A6B3C9B519B3079D835A-R193-01","test":"TEST-A6B3C9B519B3079D835A-R193-01","status":"NotRun"},{"requirement":"REQ-A6B3C9B519B3079D835A-R195-01","test":"TEST-A6B3C9B519B3079D835A-R195-01","status":"NotRun"},{"requirement":"REQ-A6B3C9B519B3079D835A-R196-01","test":"TEST-A6B3C9B519B3079D835A-R196-01","status":"NotRun"},{"requirement":"REQ-A6B3C9B519B3079D835A-R196-02","test":"TEST-A6B3C9B519B3079D835A-R196-02","status":"NotRun"},{"requirement":"REQ-A6B3C9B519B3079D835A-R234-01","test":"TEST-A6B3C9B519B3079D835A-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Admitted traversal termination/deduplication and exact graph-view profile"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["MODEL-GRAPH1-path-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/graph/traversal.rs

**Revision 043 P057:** [Candidate refinement](../../../../docs/implementation/241-p057-cypher-read-adapter.md). Existing authority remains controlling.

**Revision 042 P034:** [Candidate refinement](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md). Existing authority remains controlling.

**SDL-G1 seam:** SDL-G1 receives only authoritative, scope-qualified directed triples in canonical EdgeID order. Ambiguous/missing required graph evidence must not look like filtered EOF. [Graph scope contract](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/graph/traversal.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized graph snapshot, typed origin and bounded traversal profile → reachable set or qualified path result.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Reserve visited/frontier work, apply authority to edges and endpoints before expansion and preserve declared dedupe and ordering semantics.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
A cycle/work bound returns the agreed terminal or explicit incomplete status without exposing hidden vertex counts.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** In a diamond, distinct reachability emits the common descendant once, and a hidden bridge does not expose the node beyond it.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact recursive graph reachability (R074)

For each frontier node resolve the full eligible adjacency under one cut and current authorization. An unavailable required adjacency witness cannot become a known empty neighborhood. For identity closure, follow eligible edges to authorized endpoints and do not carry path-local simple-path visited state.

## Scoped graph, spatial incidence and temporal identity (R081)

Check authorized adjacency completeness separately for each expanded frontier node. For seed A and visible edges A→B, B→C, a lost required adjacency witness for B cannot turn {A,B} into a complete unbounded result. A request bounded to depth 1 may stop after the admitted expansion of A and proves only within-depth coverage, not absence of C.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M09-073](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m09-073).

Emit admitted operation class and typed outcome without revealing traversed IDs or hidden candidate counts. Two otherwise identical visible results differing only by denied adjacency must not vary in public diagnosis because of those edges. Detailed metrics require separately authorized operational output.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CheckSingleEdgeScan takes one scoped ordered EdgeID source, role descriptor and projection demand. Require increasing unique raw scoped IDs and endpoint binding at one cut, count only authorized matching results, and demand verified prefix/EOF as appropriate before release. Fixture reversed delivery refuses or goes through independently qualified bounded reorder, and a provider ending without required coverage cannot turn incomplete into an empty graph.

## Paired interface R089 · N12

[Integration rule N12](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n12) · [Counterpart](../../../../crates/samueldb-model/src/graph/edge.contract.md).

N12 ← crates/samueldb-model/src/graph/edge.contract.md. VerifyOrderedTriples(provenPrefix,graphBinding,predicate,limit) enforces increasing unique IDs, endpoint evidence and authoritative completion through the needed stopping point. Dereference only authorized candidates and count after filtering. Fixture identical projections from two parallel edges produce two rows, whereas duplicate delivery of one EdgeID is not two matches and missing required prefix proof cannot yield an exact bounded result.

## Implementation acceptance R096-MODEL-07

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

In SDL-G1 ordered scan where e01 predicate is FALSE and e02/e03 TRUE, LIMIT 1 returns e02, not e01 or an arrival-order choice. A provider delivering e03 first without valid ordered prefix coverage cannot publish it; qualified private reorder is allowed only if it proves reference behavior within grant. Cancellation before result admission returns no partial rows and releases graph pin after work actually drains.

## End-to-end schedule R098-N05-3

[Implementation schedule N05](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n05) · [Step 1](../../../../crates/samueldb-model/src/graph/node.contract.md#end-to-end-schedule-r098-n05-1) · [Step 2](../../../../crates/samueldb-model/src/graph/edge.contract.md#end-to-end-schedule-r098-n05-2). Documentary acceptance only; not executed.

N05 role 3/3 · In qualified SDL-G1 ordered edge scan, with e01 FALSE and e02/e03 TRUE and LIMIT 1, expected complete projected result is e02 after verified ordered prefix. Interrupt after e01 or lose required prefix evidence before e02: no empty complete result and no e03 based on arrival order; drain work then release graph/prefix buffers.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record R098-N05 exact scoped graph cut and expected ascending EdgeID prefix e01(FALSE), e02(TRUE), e03(TRUE) with LIMIT 1; independently evaluate expected first match e02 and observed complete result. Cancel after e01 or omit its authoritative prefix proof and observe no complete empty/success list plus deferred cleanup until native work drains. Arrival-order e03 or early release of held prefix resources blocks qualification.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Optional SDL-G1 owner supplies a pinned authorized graph descriptor, directed scope and ordered/coverage-capable typed provider footprint. Consume validated per-edge/endpoint proofs, bind exact cut/roles and ordered prefix before projecting; caller owns query scheduling and final release. Missing complete prefix/evidence or unsupported recursive/undirected request blocks this route, not permit candidate provider order or import a query executor into model.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

With verified authorized ordered prefix, SDL-G1 LIMIT may return complete bounded matches; interrupted or missing necessary prefix coverage is not a complete empty result even if no match has appeared. Refuse/cancel without staged projection leakage and release charged prefix after real workers drain. Retry requires same qualified cut/role when still valid or a new authorized read; provider arrival order never substitutes for proof.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Before declaring a limited SDL-G1 answer, prove completeness of the ordered eligible EdgeID prefix through the last returned match, not exhaustion of the entire graph when a lawful LIMIT stop is reached. Reject stale or missing earlier prefix evidence even when all selected triples check. The authorized candidate order survives duplicate-looking projected rows, and a hidden edge cannot be inferred from holes in the projected identifiers.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-G1 directed single-edge read candidate: authorized endpoint/role binding and verified ordered-edge prefix must prove exact bounded results. Incomplete prefix or unsupported recursive/undirected request refuses without absence claim or partial result. Exit after provider parity with exact EdgeID order, one self-loop, parallel multiplicity and interrupted LIMIT coverage controls under [ sdl g1 reference execution and interop](../../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md); no shortest-path/runtime inference.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use typed/schema/catalog/core evidence and owning caller's verified ordered eligible edge view to derive logical traversal observations. Model does not reach into storage/index or query executor for private fallback sorting/projection; such owners must qualify any alternative. Missing ordered prefix, same-cut endpoint evidence or current scope blocks complete ready projection, not an implicit partial/no-match result.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-EDGE-LIMIT: under qualified SDL-G1, e01=UNKNOWN, e02=FALSE and e03=TRUE give e03 for LIMIT 1 with verified ascending prefix. Independent three-valued and raw identity oracle. Remove necessary e02 proof and expect no e03 complete result; retain authorized prefix/cut trace and cleanup after interruption. No graph mutation or shortest-path claim.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-021 · TraversalFrontier](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-021)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Inputs, outputs and ownership | Review section |
| Ownership | L13: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L18: Behavior and invariants | Review section |
| Invariants | L18: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L13: Inputs, outputs and ownership | Review section |
| Behaviour | L18: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R087 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L14: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L23: Failure and safety | Review section |
| Security | L23: Failure and safety | Review section |
| Errors | L23: Failure and safety | Review section |
| Recovery | L83: Failure decisions R113 | Review section |
| Serialization | L115: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R123 | Review section |
| Observability | L71: Implementation sign-off evidence R105 | Review section |
| Testing | L28: Observable acceptance | Review section |
| Acceptance criteria | L28: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A6B3C9B519B3079D835A-F7DBDA700C | 18 | requirement_group |
| REQ-A6B3C9B519B3079D835A-DBDCF8E3CB | 23 | requirement_group |
| TEST-A6B3C9B519B3079D835A-14F7D18269 | 28 | evidence_group |
| TEST-A6B3C9B519B3079D835A-DC9504B2F7 | 71 | evidence_group |
| TEST-A6B3C9B519B3079D835A-B42D054B72 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R087; L52: CheckSingleEdgeScan takes one scoped ordered EdgeID source, role descriptor and projection demand. Require increasing unique raw scoped IDs and endpoint binding at one cut, count only authorized matching results, and demand verified prefix/EOF as appropriate before release. Fixture reversed delivery refuses or goes through independently qualified bounded reorder, and a provider ending without required coverage cannot turn incomplete into an empty graph. | Review applicability and completeness |
| Required behaviour | L19–23, Behavior and invariants; L20: Reserve visited/frontier work, apply authority to edges and endpoints before expansion and preserve declared dedupe and ordering semantics.; existing IDs REQ-A6B3C9B519B3079D835A-F7DBDA700C, REQ-A6B3C9B519B3079D835A-DBDCF8E3CB | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R129; L106: Use typed/schema/catalog/core evidence and owning caller's verified ordered eligible edge view to derive logical traversal observations. Model does not reach into storage/index or query executor for private fallback sorting/projection; such owners must qualify any alternative. Missing ordered prefix, same-cut endpoint evidence or current scope blocks complete ready projection, not an implicit partial/no-match result.; existing IDs TEST-A6B3C9B519B3079D835A-B42D054B72 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R113; L88: With verified authorized ordered prefix, SDL-G1 LIMIT may return complete bounded matches; interrupted or missing necessary prefix coverage is not a complete empty result even if no match has appeared. Refuse/cancel without staged projection leakage and release charged prefix after real workers drain. Retry requires same qualified cut/role when still valid or a new authorized read; provider arrival order never substitutes for proof. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R134; L112: V134-EDGE-LIMIT: under qualified SDL-G1, e01=UNKNOWN, e02=FALSE and e03=TRUE give e03 for LIMIT 1 with verified ascending prefix. Independent three-valued and raw identity oracle. Remove necessary e02 proof and expect no e03 complete result; retain authorized prefix/cut trace and cleanup after interruption. No graph mutation or shortest-path claim.; existing IDs TEST-A6B3C9B519B3079D835A-B42D054B72 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A6B3C9B519B3079D835A-F7DBDA700C, REQ-A6B3C9B519B3079D835A-DBDCF8E3CB and existing verification identifiers TEST-A6B3C9B519B3079D835A-B42D054B72 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Authorized directed single-edge view with verified eligible EdgeID order, same-cut endpoint facts and typed predicate yields logical candidate observations. Model cannot self-qualify storage/index fallback or claim graph completeness for unsupported traversal modes.

Related controlling paths: [model.md](../../../../docs/implementation/crates/model.md) · [122-sdl-g1-reference-execution-and-interop.md](../../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md).


**REQ-A6B3C9B519B3079D835A-R152-01.** MUST keep distinct EdgeIDs representing parallel edges through authorized evaluation even if their projected row values are equal; ordering and LIMIT apply to eligible edge identity, not accidental projected-value deduplication.

**TEST-A6B3C9B519B3079D835A-R152-01 (NotRun; verifies REQ-A6B3C9B519B3079D835A-R152-01).** At c8 edges e01,e02 connect A→B and both project the same visible endpoint tuple; e03 is A→C. For admitted LIMIT 2 ordered by EdgeID and predicate TRUE, output two equal A,B rows with distinct underlying edge evidence; deleting e02's verified evidence invalidates claim of exact prefix (NotRun).

**REQ-A6B3C9B519B3079D835A-R152-02.** MUST validate same-cut endpoint identity and authorized role for each edge before including it in a complete bounded prefix; a newer endpoint or an invisible edge cannot be treated as truthful evidence of another eligible match or reported as an observable hole.

**TEST-A6B3C9B519B3079D835A-R152-02 (NotRun; verifies REQ-A6B3C9B519B3079D835A-R152-02).** At c9 eligible e07 is A→A self-loop with one authorized match; e08 has endpoint B at c9 but supplied B evidence belongs to c10. If LIMIT 1 is already lawfully reached at e07, no whole-graph exhaustion claim is needed. If e07 predicate is FALSE, refuse claiming e08 as a complete match from mixed-cut evidence, without disclosing hidden identifiers (NotRun).

**Applicability:** Only later qualified SDL-G1 directed single-edge reads; no recursive, undirected, shortest-path or graph mutation capability created.

**Open before D4:** Provider parity, ordered-prefix completeness evidence, exact observable row ordering and permission-redaction fault tests remain NotRun.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [120-sdl-g1-property-graph-profile.md](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [122-sdl-g1-reference-execution-and-interop.md](../../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) · [329-r049-schema-and-interchange-contract.md](../../../../docs/implementation/329-r049-schema-and-interchange-contract.md).

**REQ-A6B3C9B519B3079D835A-R165-01.** Traversal MUST establish resource and graph-view completeness for a reachability/no-path claim; an interrupted search returns refusal, never NoPath or unauthorized path metadata.

**TEST-A6B3C9B519B3079D835A-R165-01 (NotRun; verifies REQ-A6B3C9B519B3079D835A-R165-01).** NotRun: A visible path lies after the permitted work limit and a shorter hidden route is filtered; return resource refusal not NoPath and never disclose hidden edge.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Apply endpoint and edge visibility before adding work to frontier/visited. Track reachable identity separately from path multiplicity; work exhaustion yields no complete result. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [241-p057-cypher-read-adapter.md](../../../../docs/implementation/241-p057-cypher-read-adapter.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [F15.md](../../../../docs/implementation/features/F15.md).

**REQ-A6B3C9B519B3079D835A-R193-01.** Apply endpoint and edge visibility before adding work to frontier/visited; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-A6B3C9B519B3079D835A-R193-01 (NotRun; verifies REQ-A6B3C9B519B3079D835A-R193-01).** A→B→D and A→C→D reach D once under distinct reachable mode; hiding both bridges never emits D.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Admitted traversal termination/deduplication and exact graph-view profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Enumerate exact bounded directed simple paths using iterative stack and path-local membership, ascending edge then endpoint comparator; count every visit and backing, preserve parallel-edge multiplicity. Never report complete list after exhausted work. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [node.contract.md](node.contract.md) · [edge.contract.md](edge.contract.md) · [path.contract.md](path.contract.md) · [mod.contract.md](mod.contract.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**REQ-A6B3C9B519B3079D835A-R195-01.** This graph/traversal role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-A6B3C9B519B3079D835A-R195-01 (NotRun; verifies REQ-A6B3C9B519B3079D835A-R195-01).** Diamond+parallel graph A→D emits 3 exact paths [e1,e3],[e1,e5],[e2,e4] under depth [2,2]; zero-hop A→A only if min=0. Exhausted work after first match releases no list. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/graph/traversal.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-GRAPH1-path-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A6B3C9B519B3079D835A-R196-01.** Preserve exact approved role crates/samueldb-model/src/graph/traversal.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A6B3C9B519B3079D835A-R196-01 (NotRun; verifies REQ-A6B3C9B519B3079D835A-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/graph/traversal.contract.md membership and scope MODEL-GRAPH1-path-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. model-graph1-path-pure -> tests/integration/document_graph_authority.rs (relative ../../../../tests/integration/document_graph_authority.rs).

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [document_graph_authority.contract.md](../../../../tests/integration/document_graph_authority.contract.md).

**REQ-A6B3C9B519B3079D835A-R196-02.** crates/samueldb-model/src/graph/traversal.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-A6B3C9B519B3079D835A-R196-02 (NotRun; verifies REQ-A6B3C9B519B3079D835A-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/document_graph_authority.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-A6B3C9B519B3079D835A-R234-01.** Iterative deterministic directed simple path DFS with sorted edge/endpoint order, checked finite depth from actual fixture cardinality, count then prepaid exact path collection; cancellation and failure settle staging, never partial path list. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-A6B3C9B519B3079D835A-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual three edge sequences and 399 bounded-work trials, verify all unsuccessful trials return refusal and successful ones whole list; original ledger settles. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/document_graph_authority.rs only as private cfg(test) child under model-graph1-path-pure + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
