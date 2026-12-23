---
document_id: "SDB-DOC-3135EE9C72D1F4B176CD"
title: "Contract: crates/samueldb-query/src/execution/exact_nearest.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/exact_nearest.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/exact_nearest.contract.md"
implementation_path: "crates/samueldb-query/src/execution/exact_nearest.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3135EE9C72D1F4B176CD-R152-01","REQ-3135EE9C72D1F4B176CD-R152-02","REQ-3135EE9C72D1F4B176CD-R193-01","REQ-3135EE9C72D1F4B176CD-R196-01","REQ-3135EE9C72D1F4B176CD-R197-01"]
test_ids: ["TEST-3135EE9C72D1F4B176CD-F093B50BD2","TEST-3135EE9C72D1F4B176CD-51EA271BD2","TEST-3135EE9C72D1F4B176CD-R152-01","TEST-3135EE9C72D1F4B176CD-R152-02","TEST-3135EE9C72D1F4B176CD-R193-01","TEST-3135EE9C72D1F4B176CD-R196-01","TEST-3135EE9C72D1F4B176CD-R197-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "d757c48d5a70751876ed2e3364475d2298561c8e6721a31adcfe16edafe3072e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "085cf1be2ee676f037a883d78d6b89ce6c756372dcd78a7c0081bec84f5971eb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-3135EE9C72D1F4B176CD-51EA271BD2"],"verification":["TEST-3135EE9C72D1F4B176CD-51EA271BD2"]}}
paired_requirement_tests: [{"requirement":"REQ-3135EE9C72D1F4B176CD-R152-01","test":"TEST-3135EE9C72D1F4B176CD-R152-01","status":"NotRun"},{"requirement":"REQ-3135EE9C72D1F4B176CD-R152-02","test":"TEST-3135EE9C72D1F4B176CD-R152-02","status":"NotRun"},{"requirement":"REQ-3135EE9C72D1F4B176CD-R193-01","test":"TEST-3135EE9C72D1F4B176CD-R193-01","status":"NotRun"},{"requirement":"REQ-3135EE9C72D1F4B176CD-R196-01","test":"TEST-3135EE9C72D1F4B176CD-R196-01","status":"NotRun"},{"requirement":"REQ-3135EE9C72D1F4B176CD-R197-01","test":"TEST-3135EE9C72D1F4B176CD-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"V1 full scan, comparator, measured bounded retention and release"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-V1-nearest-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/exact_nearest.rs

**Proposed Safe Rust source; not implemented.** Owner: query. [SDL-V1](../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Rank typed authorized candidates by exact squared distance and stable key under one coherent pinned snapshot. Publish only complete result.

## Required acceptance
Filter, ties, large Integer and Rational scores, budget/cancel and incompleteness agree with independent exact oracle.

## Query semantics and completion (R080)

Compute admitted exact squared metric and order by mathematical value plus authorized stable tie. For q=(0,0), (3,4) and (0,5) both have squared distance 25; opposite arrival order preserves stable tie. Positive TOP requires full coverage even when the heap fills early.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M09-045](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m09-045).

A separately qualified zero-fill sparse squared-L2 path merges ordered coordinate streams, using their union under verified complete omission semantics. With q={1:3} and row={4:4} at dimension 5, exact squared distance is 25, not distance over the empty intersection. Unsupported fill or insufficient cover refuses; no unbudgeted densification.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-V1 authorized qualified vector cut, typed query, positive bound k and exact coverage; output ranked private neighbors. Validate shape/space, then exact squared distance and stable key, retain bounded top-k and verify mandatory coverage before release. Refusal releases accumulator/scan. Fixture: (3,4) and (0,5) against zero tie at 25 then order by key; corrupt missing candidate evidence cannot become normal fewer-than-k completion.

## Paired interface R091 · J07

[Integration rule J07](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j07) · [Counterpart](../../../../crates/samueldb-index-vector/src/lib.contract.md).

J07 consumer of optional vector candidate evidence. Exact SDL-V1 reference ranks authorized complete coverage; an optional substitute must independently prove scope/comparator/shape parity and complete coverage. Otherwise select qualified reference before release or refuse. Fixture: approximate provider omitting true nearest cannot make a wrong exact answer by sending perfectly rescored candidates.

## Paired interface R093 · Q27

[Integration rule Q27](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q27) · [Counterpart](../../../../crates/samueldb-query/src/language/vector/mod.contract.md).

Q27 consumer of authorized exact vector request. Rank only admitted verified candidates under bound metric and tie semantics; obviating scan for admitted TOP zero is after binding/authorization, not a shortcut to hidden space probing. Fixture: valid authorized TOP zero returns typed empty, invalid same-dimension space does not.

## Implementation acceptance R094-QUERY-16

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A16 required space at zero bound. In optional exact SDL-V1 use k=0 and a correctly typed query vector under authorized space descriptor E; accepted typed empty needs no score pass after binding. Hold dimensions and numeric values equal, replace descriptor E with unrelated E2; reject before candidate enumeration. Log qualified exactness/space and cutoff in internal evidence, not query-vector contents.

## End-to-end schedule R099-Q04-3

[Implementation schedule Q04](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q04) · [Step 1](../../../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#end-to-end-schedule-r099-q04-1) · [Step 2](../../../../crates/samueldb-index-vector/src/lib.contract.md#end-to-end-schedule-r099-q04-2). Documentary acceptance only; not executed.

Q04/3 exact gate. Verify authoritative complete candidate coverage, exact squared distances both 25, stable admitted ordering a before b; publish only a at active release gate. If complete source unavailable after ANN candidate path refusal, no ordinary row or exact-success marker. Record exactness label, cover and authorized tie comparator, retire scratch on both paths.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Capture qualified vector descriptor, every authorized candidate identity and exact distance, required cover and public release identity for optional SDL-V1. Independent integer reference ranks a=(3,4) before b=(0,5) at query zero, squared distance 25 each with admitted tie key. Accepting a partial provider list, wrong space even with same dimension, or private result published after cover loss blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Bind qualified exact metric, typed space/dimension and authorized stable tie identity before scanning through existing admitted vector/reference access paths. Keep heap and coverage private, then submit sealed exact bounded result to live publisher. Unknown candidate cover, stale space or unavailable bound comparator refuses, not ANN-to-exact upgrade, host float re-scoring or assumption that top-k already found proves full coverage.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Authorized exact same-space query and complete candidate coverage allows verified squared-distance rank or typed TOP 0 after bind. Same dimension wrong space or approximate subset lacking full coverage refuses before ordinary ranking; drop heap and lookup cursor. Retry only same-cut independently adequate reference/qualified index or explicit new exact/approximate request in admitted mode, never automatically lower quality or expose a provisional prefix.

## Master clause reconciliation R120 M09-048

[Pinned master clause M09-048](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L421-L421) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-048). Reviewed-partial; design only, runtime NotRun.

Require a provider's complete eligible-domain cover independent of scoring quality, and separately prove that each returned item uses the admitted exact metric. Rescoring a sampled ANN subset cannot prove full exact top-k even when it matches a prior query's display output. Live release attaches exact quality evidence only after domain closure; otherwise use a separately authorized exact reference at original cut or refuse.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later separately opted-in SDL-V1 exact vector retrieval; G1-V typed scalar relation/key semantics neither enable metrics nor vector descriptors. Require space/type/dimension authorization, independent exact distance/tie oracle and complete candidate-domain evidence including TOP 0 role admission. While gated refuse vector ranking, not a lossy host float or ANN fallback; a valid vector embedding elsewhere doesn't qualify this path.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind authorized typed space/dimension and exact numeric metric through model/types/numeric with candidate evidence only via admitted index-api or pinned reference view. No direct vector provider or hosted model dependency. Stage exact ranked occurrences privately and use ordinary query gate after full coverage; unsupported score role, stale space or incomplete candidates refuses without approximate re-score fallback.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later independent SDL-V1: require runtime observed distance 25 for two exact vectors a=(3,4), b=(0,5) relative to zero; independent arithmetic and scoped stable key tie chooses a at TOP 1. Wrong-space same-dimension and incomplete-candidate controls must refuse exact result, even if an ANN guess matches. Capture actual metric/space/cover scope and gated result, no model/ANN or scalar G1-V qualification inferred.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L31: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L81: Dependency and authority boundary R129 | Review section |
| Requirements | L15: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L67: literal candidate | Review context |
| Dependencies | L57: Build prerequisites and handoff R110 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L21: Implementation handoff R086 | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L21: Implementation handoff R086 | Review section |
| Concurrency | L6: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L49: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L63: Failure decisions R115 | Review section |
| Recovery | L63: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L75: Release qualification relevance R122 | Review section |
| Observability | L51: Implementation sign-off evidence R107 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L15: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-3135EE9C72D1F4B176CD-F093B50BD2 | 51 | evidence_group |
| TEST-3135EE9C72D1F4B176CD-51EA271BD2 | 87 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R086; L26: Input SDL-V1 authorized qualified vector cut, typed query, positive bound k and exact coverage; output ranked private neighbors. Validate shape/space, then exact squared distance and stable key, retain bounded top-k and verify mandatory coverage before release. Refusal releases accumulator/scan. Fixture: (3,4) and (0,5) against zero tie at 25 then order by key; corrupt missing candidate evidence cannot become normal fewer-than-k completion. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L82–87, Dependency and authority boundary R129; L86: Bind authorized typed space/dimension and exact numeric metric through model/types/numeric with candidate evidence only via admitted index-api or pinned reference view. No direct vector provider or hosted model dependency. Stage exact ranked occurrences privately and use ordinary query gate after full coverage; unsupported score role, stale space or incomplete candidates refuses without approximate re-score fallback.; existing IDs TEST-3135EE9C72D1F4B176CD-51EA271BD2 | Review applicability and completeness |
| Failure/recovery | L64–69, Failure decisions R115; L68: Authorized exact same-space query and complete candidate coverage allows verified squared-distance rank or typed TOP 0 after bind. Same dimension wrong space or approximate subset lacking full coverage refuses before ordinary ranking; drop heap and lookup cursor. Retry only same-cut independently adequate reference/qualified index or explicit new exact/approximate request in admitted mode, never automatically lower quality or expose a provisional prefix. | Review applicability and completeness |
| Acceptance evidence | L88–94, Implementation evidence packet R131; L92: Later independent SDL-V1: require runtime observed distance 25 for two exact vectors a=(3,4), b=(0,5) relative to zero; independent arithmetic and scoped stable key tie chooses a at TOP 1. Wrong-space same-dimension and incomplete-candidate controls must refuse exact result, even if an ANN guess matches. Capture actual metric/space/cover scope and gated result, no model/ANN or scalar G1-V qualification inferred.; existing IDs TEST-3135EE9C72D1F4B176CD-51EA271BD2 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

The executor receives a bound, authorized SDL-V1 typed vector query against one coherent pinned cut; it validates coordinate identity and complete candidate evidence, ranks admitted rows by exact squared-L2 followed by stable authorized key, and forwards a private result only after completion.

Related controlling paths: [132-sdl-v1-exact-vector-profile.md](../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [lib.contract.md](../../../samueldb-index-vector/src/lib.contract.md) · [mod.contract.md](../language/vector/mod.contract.md).


**REQ-3135EE9C72D1F4B176CD-R152-01.** MUST apply full binding and authorization even for TOP zero; matching dimension alone is insufficient when coordinate identity differs.

**TEST-3135EE9C72D1F4B176CD-R152-01 (NotRun; verifies REQ-3135EE9C72D1F4B176CD-R152-01).** NotRun: qualified authorized TOP zero for one declared vector space yields typed empty; repeat with equal dimension but mismatched coordinate identity and verify refusal without opening a candidate scan or leaving a snapshot lease.

**REQ-3135EE9C72D1F4B176CD-R152-02.** MUST not treat a filled top-k accumulator as complete when the qualified candidate cover is incomplete; optional vector providers require independently proven equivalent coverage.

**TEST-3135EE9C72D1F4B176CD-R152-02 (NotRun; verifies REQ-3135EE9C72D1F4B176CD-R152-02).** NotRun: rank TOP 1 for vector q=(0,0) with provider returning (3,4) but omitting authorized (0,1); verify the incomplete optional cover cannot publish distance 25 as exact nearest and a qualified complete reference is used or typed refusal returned.

**Applicability:** Applies only to separately qualified SDL-V1 exact squared-L2. Approximate, cosine, vector inference and cross-space conversion are separate capabilities; sparse zero-fill requires separately verified complete omission semantics.

**Open before D4:** The exact reference oracle, provider coverage evidence, resource and cancellation fixtures remain NotRun; do not infer runtime conformance from a proposed ranking algorithm.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Preauthorize filter/projection/key and distance use before scan. Iterate complete candidate coverage; exact comparator ranks score then stable key; no finite k can justify skipping unverified remainder. Maintain results privately until final fence. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [132-sdl-v1-exact-vector-profile.md](../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md).

**REQ-3135EE9C72D1F4B176CD-R193-01.** Preauthorize filter/projection/key and distance use before scan; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-3135EE9C72D1F4B176CD-R193-01 (NotRun; verifies REQ-3135EE9C72D1F4B176CD-R193-01).** Scores tie at keys B and A, independently compare full scan output A then B; inject late malformed row after heap fills and require no ordinary result.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** V1 full scan, comparator, measured bounded retention and release.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-V1-nearest-fixture: Compute full scoped finite fixture scan, budgeted exact L2 and private bounded max-heap rank by score and unique key; materialize complete sorted top k only after enumeration.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](../language/vector/mod.contract.md) · [retrieval.contract.md](../retrieval.contract.md) · [132-sdl-v1-exact-vector-profile.md](../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md).

**REQ-3135EE9C72D1F4B176CD-R196-01.** This execution/exact_nearest role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-3135EE9C72D1F4B176CD-R196-01 (NotRun; verifies REQ-3135EE9C72D1F4B176CD-R196-01).** Input keys 2,1,3 scoring 25,25,1 return keys 3,1 for k2; malformed late candidate returns no completed heap even if ranks unchanged. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/exact_nearest.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-V1-nearest-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3135EE9C72D1F4B176CD-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/exact_nearest.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3135EE9C72D1F4B176CD-R197-01 (NotRun; verifies REQ-3135EE9C72D1F4B176CD-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/exact_nearest.contract.md membership and scope QUERY-V1-nearest-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Full exact Model squared-L2 score evaluation and exact unique Integer-key ordering through a charged bounded max heap; no ANN or early result publication. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-3135EE9C72D1F4B176CD-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-3135EE9C72D1F4B176CD-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
