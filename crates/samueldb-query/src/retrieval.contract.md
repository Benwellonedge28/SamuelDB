---
document_id: "SDB-DOC-F0BEC6887CB753D8E8CF"
title: "Rust contract: crates/samueldb-query/src/retrieval.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/retrieval.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/retrieval.contract.md"
implementation_path: "crates/samueldb-query/src/retrieval.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F0BEC6887CB753D8E8CF-9E73E878F3","REQ-F0BEC6887CB753D8E8CF-53D0C7ED15","REQ-F0BEC6887CB753D8E8CF-R153-01","REQ-F0BEC6887CB753D8E8CF-R153-02","REQ-F0BEC6887CB753D8E8CF-R193-01","REQ-F0BEC6887CB753D8E8CF-R196-01","REQ-F0BEC6887CB753D8E8CF-R197-01"]
test_ids: ["TEST-F0BEC6887CB753D8E8CF-2B1D6194EB","TEST-F0BEC6887CB753D8E8CF-054E306228","TEST-F0BEC6887CB753D8E8CF-65BCA1FC25","TEST-F0BEC6887CB753D8E8CF-R153-01","TEST-F0BEC6887CB753D8E8CF-R153-02","TEST-F0BEC6887CB753D8E8CF-R193-01","TEST-F0BEC6887CB753D8E8CF-R196-01","TEST-F0BEC6887CB753D8E8CF-R197-01"]
referenced_requirement_ids: ["F72"]
prior_document_sha256: "f43f2a1ab2efbddb3272fefcd2fe99a5d0de9bc8d7381cc7dcb015bd62fae1f0"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a1ad702e64b96e11ffc44e6ee6447f1abfb19f41f4be9426126cade627c4562c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F0BEC6887CB753D8E8CF-9E73E878F3","REQ-F0BEC6887CB753D8E8CF-53D0C7ED15"],"dependency":["TEST-F0BEC6887CB753D8E8CF-65BCA1FC25"],"verification":["TEST-F0BEC6887CB753D8E8CF-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-F0BEC6887CB753D8E8CF-R153-01","test":"TEST-F0BEC6887CB753D8E8CF-R153-01","status":"NotRun"},{"requirement":"REQ-F0BEC6887CB753D8E8CF-R153-02","test":"TEST-F0BEC6887CB753D8E8CF-R153-02","status":"NotRun"},{"requirement":"REQ-F0BEC6887CB753D8E8CF-R193-01","test":"TEST-F0BEC6887CB753D8E8CF-R193-01","status":"NotRun"},{"requirement":"REQ-F0BEC6887CB753D8E8CF-R196-01","test":"TEST-F0BEC6887CB753D8E8CF-R196-01","status":"NotRun"},{"requirement":"REQ-F0BEC6887CB753D8E8CF-R197-01","test":"TEST-F0BEC6887CB753D8E8CF-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Exact/approximate profile distinction and independent comparator/coverage"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-V1-nearest-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/retrieval.rs

**SDL-V1 seam:** SQL/SDL vector subprofiles must distinguish exact complete rank from approximate candidates. A complete exact result requires a qualified typed view and deterministic tie comparator. [Vector qualification](../../../docs/implementation/135-sdl-v1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/retrieval.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F72](../../../docs/implementation/features/F72.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed vector/model and scoped snapshot → approved rank/descriptor with provenance

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify space/dtype/context and authorization, use only qualified exact/approximate mode

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported on incompatible space or missing provider; never leak hidden candidates

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same dimension different model refuses search; recall compared to scoped exact baseline
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact cosine ranking without numeric scores (R076)

First COS-RANK1 exact profile uses a full authorized scan and bounded top-k comparisons with complete eligible evidence before release. No L2, ANN pruning, score projection or unstated approximate fallback. Resource refusal or eligibility change prevents exact completion rather than dropping a candidate.

## Query semantics and completion (R080)

Bind exactness, metric, coordinate space, allowed projection and tie order. With q=(1,0), a=(2,0) and b=(1,1), squared L2 ties while exact cosine orders a first; rank-only cosine cannot substitute L2 or emit scores.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QueryMetricSpace, exactness class and authorized tie comparator; output bounded ranked envelope with that class. Verify compatible space and independent coverage before scoring; compute exact or explicitly admitted approximate path only, then gate release. Any wrong-space or unsupported score request drops heap scratch. Fixture: rank-only COS-RANK1 separates cosine from squared-L2 ties; approximate top-k rescoring cannot prove an exact full result.

## Paired interface R090 · C11

[Integration rule C11](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c11) · [Counterpart](../../../crates/samueldb-query/src/execution/media_search.contract.md).

C11 controlling scoring/quality seam for execution/media_search. Expose exact per-space metric/ranking contract and evidence class as agreed with the requested operator, not implicit permission for another model, mode or score output. Fixture: same-space exact rank evidence applies only to bound lane and mode; COS-RANK1 rank-only evidence cannot satisfy a request for numeric similarity scores or unrelated fusion comparability.

## Implementation acceptance R097-QUERY-30

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D30 tie/quality separation. Qualified exact order-only cosine reference with nonzero q=(1,0) ranks a=(2,0) over b=(1,1) independent of identical squared-L2 distances. Control provider gives same order a,b from approximate subset; matching candidate order alone does not attest exact coverage. Record quality and scope witness, release approximate scratch on denied exact demand and never expose numeric scores.

## End-to-end schedule R102-Q02-3

[Implementation schedule Q02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q02) · [Step 1](../../../examples/vector/src/main.contract.md#end-to-end-schedule-r102-q02-1) · [Step 2](../../../crates/samueldb-query/src/language/vector/mod.contract.md#end-to-end-schedule-r102-q02-2). Documentary acceptance only; not executed.

Q02 role 3. Verify full authorized candidate cover and rank both at exact distance 25, resolving stable a before b; only gated result is a. Control unavailable cover after candidate b or revoked grant before gate: no completed exact answer or tentative prefix. Drop heap and reader reservations under exact attempt ownership, retaining evidence of scope, cover and quality class independent of output.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Capture actual exact ranking context, authorized tie roles, verified candidate scope and proof class. Independent arithmetic for a=(3,4), b=(0,5) against zero produces equal squared distance 25, requiring authorized a first. Matching approximate subset output or revoked gate cannot pass as exact complete; any numeric score beyond admitted mode or incorrectly released held ranking lease is a blocker.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Receive qualified model/vector descriptor, frozen metric/exactness and authorized same-cut coverage through existing query/index/model interfaces. Check space, type and tie-comparator roles before buffering candidates, then pass private complete ranking and scope evidence to live gate. Incompatible provider quality or absent required candidate cover refuses exact completion; no embedded model runtime, host-float coercion or ANN shortcut for reference ranking.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Complete authorized exact coverage and admitted space/metric/tie identity permits exact bounded ranking, with TOP zero still requiring bind/rights. Same scored subset from ANN, absent mandatory candidate proof or score disclosure not allowed refuses that role, retires private heap/cursor. Retry only independently qualified exact reference same cut or explicitly permitted approximate profile; never relabel rank-only verdict as numeric score or invent missing neighbors.

## Master clause reconciliation R119 M09-049

[Pinned master clause M09-049](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L422-L422) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-049). Reviewed-partial; design only, runtime NotRun.

Metadata filtering refines the eligible authorized vector domain at the same pinned cut before emitting any rank/score claims. To qualify early filtering, bind immutable metadata schema and typed predicate together with exact completeness of eligible candidates; a stale filter or unproved candidates cannot be treated as excluded. Filtering after a capped approximate subset is not equivalent to exact ranking over the complete authorized filtered relation.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later exact SDL-V1, COS-RANK1 or approximation as independent profiles; scalar typed G1-V does not imply similarity service. Require actual authorized space consistency, exact metric oracle, full candidate-domain witness and deterministic authorized tie, distinguishing rank-only from numeric scoring. Until qualified refuse selected retrieval mode, and no automatic vector provider, approximate candidate subset or profile substitution.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Bind authorized space/metric/tie and scope through existing model/types/numeric/security and candidate access via index-api or qualified read port. No direct vector index, AI runtime, network or model inference dependency. Retrieval privately stages ranking and passes envelope to final gate only after required completeness; unknown exact proof refuses rather than relabeling an approximate result.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Separately qualified COS-RANK1 uses nonzero q=(1,0), a=(2,0), b=(1,1); independent exact cosine comparison gives a before b whereas squared-L2 ties. Observe only authorized rank output and explicit proof class, not rounded numeric score. An ANN subset containing only a lacks exact cover despite a plausible winner; retain actual qualification/refusal counters, scope and no unauthorized scorer fallback.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R112 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R126 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F0BEC6887CB753D8E8CF-9E73E878F3 | 14 | requirement_group |
| REQ-F0BEC6887CB753D8E8CF-53D0C7ED15 | 19 | requirement_group |
| TEST-F0BEC6887CB753D8E8CF-2B1D6194EB | 24 | evidence_group |
| TEST-F0BEC6887CB753D8E8CF-054E306228 | 61 | evidence_group |
| TEST-F0BEC6887CB753D8E8CF-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: Input QueryMetricSpace, exactness class and authorized tie comparator; output bounded ranked envelope with that class. Verify compatible space and independent coverage before scoring; compute exact or explicitly admitted approximate path only, then gate release. Any wrong-space or unsupported score request drops heap scratch. Fixture: rank-only COS-RANK1 separates cosine from squared-L2 ties; approximate top-k rescoring cannot prove an exact full result. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Verify space/dtype/context and authorization, use only qualified exact/approximate mode; existing IDs REQ-F0BEC6887CB753D8E8CF-9E73E878F3, REQ-F0BEC6887CB753D8E8CF-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Bind authorized space/metric/tie and scope through existing model/types/numeric/security and candidate access via index-api or qualified read port. No direct vector index, AI runtime, network or model inference dependency. Retrieval privately stages ranking and passes envelope to final gate only after required completeness; unknown exact proof refuses rather than relabeling an approximate result.; existing IDs TEST-F0BEC6887CB753D8E8CF-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: Complete authorized exact coverage and admitted space/metric/tie identity permits exact bounded ranking, with TOP zero still requiring bind/rights. Same scored subset from ANN, absent mandatory candidate proof or score disclosure not allowed refuses that role, retires private heap/cursor. Retry only independently qualified exact reference same cut or explicitly permitted approximate profile; never relabel rank-only verdict as numeric score or invent missing neighbors. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: Separately qualified COS-RANK1 uses nonzero q=(1,0), a=(2,0), b=(1,1); independent exact cosine comparison gives a before b whereas squared-L2 ties. Observe only authorized rank output and explicit proof class, not rounded numeric score. An ANN subset containing only a lacks exact cover despite a plausible winner; retain actual qualification/refusal counters, scope and no unauthorized scorer fallback.; existing IDs TEST-F0BEC6887CB753D8E8CF-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F0BEC6887CB753D8E8CF-9E73E878F3, REQ-F0BEC6887CB753D8E8CF-53D0C7ED15 and existing verification identifiers TEST-F0BEC6887CB753D8E8CF-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed model/vector descriptor and scoped snapshot → qualified rank evidence with provenance.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [mod.contract.md](language/vector/mod.contract.md) · [exact_nearest.contract.md](execution/exact_nearest.contract.md).

### Normative behaviour and paired acceptance

**REQ-F0BEC6887CB753D8E8CF-R153-01.** MUST verify semantic space, dtype and selected quality before candidate admission

**TEST-F0BEC6887CB753D8E8CF-R153-01 (NotRun; verifies REQ-F0BEC6887CB753D8E8CF-R153-01).** NotRun: Equal dimensions but mismatched vector descriptor revision and type; verify refusal before ranking.

**REQ-F0BEC6887CB753D8E8CF-R153-02.** MUST keep approximate candidates distinct from exact rank coverage and declared tie comparator

**TEST-F0BEC6887CB753D8E8CF-R153-02 (NotRun; verifies REQ-F0BEC6887CB753D8E8CF-R153-02).** NotRun: Present rescored approximate candidates lacking full cover; exact mode cannot label rank complete even when deterministic ordering locally holds.

### Applicability and remaining decisions

Query retrieval qualification, not index implementation or external model inference.

**Open before D4:** Provider evidence and ranking parity remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep exact complete rankings and approximate candidates as disjoint result/evidence modes. Only qualified comparator, same model space, full candidate scope and final fence allow exact result; do not label recall measurement as completeness. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [135-sdl-v1-fixtures-and-paths.md](../../../docs/implementation/135-sdl-v1-fixtures-and-paths.md) · [49-audit-work-packages.md](../../../docs/implementation/49-audit-work-packages.md) · [F72.md](../../../docs/implementation/features/F72.md) · [RUST-CONTRACT-INDEX.md](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

**REQ-F0BEC6887CB753D8E8CF-R193-01.** Keep exact complete rankings and approximate candidates as disjoint result/evidence modes; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-F0BEC6887CB753D8E8CF-R193-01 (NotRun; verifies REQ-F0BEC6887CB753D8E8CF-R193-01).** Same dimension, differing embedding edition refuses; ANN returns candidate set with recall evidence but not exact complete rank.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Exact/approximate profile distinction and independent comparator/coverage.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-V1-nearest-fixture: Expose only exact complete synthetic top-k artifact after verified supplied fixture coverage and exact score/key ranking. Keep completeness and mode distinguished from approximate candidate list, no score when omitted.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [exact_nearest.contract.md](execution/exact_nearest.contract.md) · [mod.contract.md](language/vector/mod.contract.md) · [132-sdl-v1-exact-vector-profile.md](../../../docs/implementation/132-sdl-v1-exact-vector-profile.md).

**REQ-F0BEC6887CB753D8E8CF-R196-01.** This retrieval role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-F0BEC6887CB753D8E8CF-R196-01 (NotRun; verifies REQ-F0BEC6887CB753D8E8CF-R196-01).** Exact fixture k2 marks requested supplied universe complete; fabricated approximate candidate subset or incomplete eligible extent cannot satisfy exact mode, even if IDs agree. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/retrieval.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-V1-nearest-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F0BEC6887CB753D8E8CF-R197-01.** Preserve exact approved role crates/samueldb-query/src/retrieval.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F0BEC6887CB753D8E8CF-R197-01 (NotRun; verifies REQ-F0BEC6887CB753D8E8CF-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/retrieval.contract.md membership and scope QUERY-V1-nearest-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Expose only complete exact fixture output after enumeration and ranking; suppress distance unless separately permitted, no approximate candidate completeness. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-F0BEC6887CB753D8E8CF-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-F0BEC6887CB753D8E8CF-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
