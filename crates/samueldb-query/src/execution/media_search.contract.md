---
document_id: "SDB-DOC-7ECD47677420A9D6BFB3"
title: "Contract: crates/samueldb-query/src/execution/media_search.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/media_search.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/media_search.contract.md"
implementation_path: "crates/samueldb-query/src/execution/media_search.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7ECD47677420A9D6BFB3-R153-01","REQ-7ECD47677420A9D6BFB3-R153-02","REQ-7ECD47677420A9D6BFB3-R193-01","REQ-7ECD47677420A9D6BFB3-R196-01","REQ-7ECD47677420A9D6BFB3-R196-02","REQ-7ECD47677420A9D6BFB3-R197-01"]
test_ids: ["TEST-7ECD47677420A9D6BFB3-8280448FF8","TEST-7ECD47677420A9D6BFB3-718F0724C7","TEST-7ECD47677420A9D6BFB3-R153-01","TEST-7ECD47677420A9D6BFB3-R153-02","TEST-7ECD47677420A9D6BFB3-R193-01","TEST-7ECD47677420A9D6BFB3-R196-01","TEST-7ECD47677420A9D6BFB3-R196-02","TEST-7ECD47677420A9D6BFB3-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "e8a60f2983a5c6b0dd7ad0751ac1876c89ce5581f455f7b7f92df707c58737ba"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bb64f04482645c899b4f4923ce11354f53a17d192a82f276118559a0b3916b43"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-7ECD47677420A9D6BFB3-718F0724C7"],"verification":["TEST-7ECD47677420A9D6BFB3-718F0724C7"]}}
paired_requirement_tests: [{"requirement":"REQ-7ECD47677420A9D6BFB3-R153-01","test":"TEST-7ECD47677420A9D6BFB3-R153-01","status":"NotRun"},{"requirement":"REQ-7ECD47677420A9D6BFB3-R153-02","test":"TEST-7ECD47677420A9D6BFB3-R153-02","status":"NotRun"},{"requirement":"REQ-7ECD47677420A9D6BFB3-R193-01","test":"TEST-7ECD47677420A9D6BFB3-R193-01","status":"NotRun"},{"requirement":"REQ-7ECD47677420A9D6BFB3-R196-01","test":"TEST-7ECD47677420A9D6BFB3-R196-01","status":"NotRun"},{"requirement":"REQ-7ECD47677420A9D6BFB3-R196-02","test":"TEST-7ECD47677420A9D6BFB3-R196-02","status":"NotRun"},{"requirement":"REQ-7ECD47677420A9D6BFB3-R197-01","test":"TEST-7ECD47677420A9D6BFB3-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"MEDIAQ1 exact rank/fusion and complete scoped coverage"}
r196_review: {"disposition":"Joint owner scope and private test attachment proposal","remaining_gate":"Actual source and test graph NotRun."}
approved_design_scopes: ["QUERY-MEDIAQ1-fusion-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/media_search.rs

**Proposed Safe Rust source, not implemented.** Owner: query. [Profile](../../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [Response fence](../../../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Enumerate authorized members of one pinned snapshot, rank exact lanes, fuse and gate full envelope at publication.

## Required acceptance
Q01–Q12: provenance, ranking, completeness and revocation are invariant to traversal order.

## Current-source derivative publication (R068)

Recheck index hints against authoritative active slots. Eligible authorized required Pending prevents exact completion, but hidden Pending does not gate or disclose. Independent index coverage proof or qualified exact scan is mandatory. Whole membership generation gates release even when changed asset was not in top-k.

## Exact observations and bounded native execution (R082)

Gather evidence for each required authorized lane at the same pinned membership generation before exact fusion; lane exhaustion and duplicate observations are validated independently from k. Treat pending as required only under the authorized selector, not proof that an unseen candidate would rank last. Fixture: a newly eligible authorized member outside prior top-k invalidates stale membership release, but a hidden pending derivative never supplies a lane failure witness.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ExactCurrentMediaSearch, pinned source/candidate scope and declared ranking role; output fully verified authorized ranking under the admitted profile. Verify candidate semantic space, complete authorized manifests and relevant source revisions before scoring and gating release. Drop bounded heap/pins on refusal. Fixture: an unchanged embedding tied only to a superseded original source is not automatically eligible; unresolved mandatory current-source evidence yields no complete result.

## Paired interface R090 · C11

[Integration rule C11](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c11) · [Counterpart](../../../../crates/samueldb-query/src/retrieval.contract.md).

C11 consumer of compatible retrieval scoring/quality contract. Within the distinct exact-current media profile qualify every modality lane, current-source evidence and required coverage before fusion; do not reuse an ANN-only neighbor subset as proof. Fixture: current authorized exact lane can contribute; stale source lineage or absent required lane prevents complete media result.

## Implementation acceptance R096-QUERY-16

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C16 current lineage versus exact old bytes. In optional exact-current cross-modal search, approved current revision r2 and covered artifact derived from r2 qualifies for scoring. Swap artifact to equal embedding bytes tied to historical r1; do not infer exact-current eligibility from matching bytes. If needed manifest is unavailable, refuse normal complete result rather than counting candidate absent. Preserve policy-safe linkage and release ranking scratch on negative.

## End-to-end schedule R100-Q06-3

[Implementation schedule Q06](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q06) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#end-to-end-schedule-r100-q06-1) · [Step 2](../../../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#end-to-end-schedule-r100-q06-2). Documentary acceptance only; not executed.

Q06 role 3. Optional exact-current ranked query checks each required lane and source revision under authorized complete coverage. Candidate a using matching current lineage can proceed to exact rank and gated bounded result. Control identical embedding tied solely to superseded source cannot attest current eligibility; unknown required lane/source cover refuses whole result, retiring heap and read pins privately. Never substitute approximate data or expose hidden lineage diagnostics.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Capture each authorized exact-current lane, source revision evidence, required coverage, ranking context and ordinary release status; compare authorized candidates to an independent full fixture enumeration using current-source lineage and admitted exact lane order. Same bytes from superseded revision do not establish eligibility, and missing mandatory lane cannot yield complete results or implicit approximation. Either outcome blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Bind authorized typed media roles from model view and the selected exact search profile before enumerating verified current-source candidates. Rank only qualified complete lanes within bounded private buffers then hand immutable envelope to live gate; no OCR/model runtime link or external inference. Wrong lineage, unsupported metric space or incomplete required lane/cut refuses ordinary ranked result, not ANN downgrade or partial best effort.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Under qualified exact-current profile with complete required lanes and same-source revisions, stage then release approved ranking through live gate. Byte-equal embedding tied only to superseded source, unverified coverage or missing authorized lane does not prove current exclusion or allow complete score order. Drop heap and owned read pins; retry only fully qualified same-cut reference/cover or explicit new read, never ANN or synthesized ranking.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind per-lane lineage identity and expected current-source revision independently before comparing candidate scores for exact fusion. A stale derivative may remain authorized historical evidence without meeting current-search eligibility. Treat unknown required source freshness/coverage as loss of exact completion, not zero effect in a lane or successful displayable subset, and recheck current asset/projection rights before gate.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later optional exact-current scoped multimodal MEDIAQ1 query with role/version/candidate complete proofs and current publication. G1-V has no media/embedding runtime, and optional vector path alone cannot certify media lineage or fusion. Require independent full candidate/source role coverage, exact semantic/version context and safe release. While gated no extraction/model/network call, historical artifact substitution or approximate ranking reported exact.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use authorized model asset/revision and typed query proof inputs, resource budget and private candidate scopes. No direct embedding inference, extraction/runtime, remote service or concrete index implementation is permitted. Query owns exact eligible-lane ranking and final release gate enforces current scope. Unknown current lineage or missing mandatory proof refuses normal completion rather than creating hidden inference or replacing required lane with approximate data.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

In optional exact-current retrieval fixture, freeze current asset revision r2 and authorized embedding space. Derived candidate a from r2 qualifies, b with equal embedding bytes solely from old r1 is historical and not exact-current. Independent source-role manifest enumeration and exact scoring verifies eligible domain only; absent mandatory lane proof refuses rather than declaring empty. Review lineage/cut/coverage and actual ranking/release under controlled policy, not synthetic model inference output quality.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L23: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R129 | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R111 | Review section |
| Data model | L53: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R087 | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L19: Implementation handoff R087 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L23: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L57: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R114 | Review section |
| Recovery | L55: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R123 | Review section |
| Observability | L43: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L11: Current-source derivative publication (R068) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-7ECD47677420A9D6BFB3-8280448FF8 | 43 | evidence_group |
| TEST-7ECD47677420A9D6BFB3-718F0724C7 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R087; L24: Input ExactCurrentMediaSearch, pinned source/candidate scope and declared ranking role; output fully verified authorized ranking under the admitted profile. Verify candidate semantic space, complete authorized manifests and relevant source revisions before scoring and gating release. Drop bounded heap/pins on refusal. Fixture: an unchanged embedding tied only to a superseded original source is not automatically eligible; unresolved mandatory current-source evidence yields no complete result. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R129; L78: Use authorized model asset/revision and typed query proof inputs, resource budget and private candidate scopes. No direct embedding inference, extraction/runtime, remote service or concrete index implementation is permitted. Query owns exact eligible-lane ranking and final release gate enforces current scope. Unknown current lineage or missing mandatory proof refuses normal completion rather than creating hidden inference or replacing required lane with approximate data.; existing IDs TEST-7ECD47677420A9D6BFB3-718F0724C7 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R114; L60: Under qualified exact-current profile with complete required lanes and same-source revisions, stage then release approved ranking through live gate. Byte-equal embedding tied only to superseded source, unverified coverage or missing authorized lane does not prove current exclusion or allow complete score order. Drop heap and owned read pins; retry only fully qualified same-cut reference/cover or explicit new read, never ANN or synthesized ranking. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R132; L84: In optional exact-current retrieval fixture, freeze current asset revision r2 and authorized embedding space. Derived candidate a from r2 qualifies, b with equal embedding bytes solely from old r1 is historical and not exact-current. Independent source-role manifest enumeration and exact scoring verifies eligible domain only; absent mandatory lane proof refuses rather than declaring empty. Review lineage/cut/coverage and actual ranking/release under controlled policy, not synthetic model inferen […]; existing IDs TEST-7ECD47677420A9D6BFB3-718F0724C7 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped authorized membership cut and required exact lanes → complete fused private rank.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [media_read.contract.md](media_read.contract.md) · [policy_barrier.contract.md](policy_barrier.contract.md).

### Normative behaviour and paired acceptance

**REQ-7ECD47677420A9D6BFB3-R153-01.** MUST require complete eligible authorized lane evidence before exact fusion

**TEST-7ECD47677420A9D6BFB3-R153-01 (NotRun; verifies REQ-7ECD47677420A9D6BFB3-R153-01).** NotRun: An authorized required candidate is Pending beyond current top-k; verify no normal exact completion despite filled accumulator.

**REQ-7ECD47677420A9D6BFB3-R153-02.** MUST gate release against whole membership generation without disclosing hidden pending

**TEST-7ECD47677420A9D6BFB3-R153-02 (NotRun; verifies REQ-7ECD47677420A9D6BFB3-R153-02).** NotRun: Add eligible member after pin but outside original top-k; assert stale release fails; separately hidden Pending does not supply a visible failure witness.

### Applicability and remaining decisions

Exact scoped search, not model inference or derivative promotion.

**Open before D4:** Exact fusion and generation/candidate coverage oracle remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind exact lane spaces, selectors, coverage and candidate identity before ranking. Fusion uses only complete qualified lane ranks. Revoked authorization before publication must stop even a completed internal fusion. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [164-sdl-mediaq1-exact-cross-modal-search.md](../../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [166-mediaq1-policy-publication-and-compatibility.md](../../../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

**REQ-7ECD47677420A9D6BFB3-R193-01.** Bind exact lane spaces, selectors, coverage and candidate identity before ranking; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-7ECD47677420A9D6BFB3-R193-01 (NotRun; verifies REQ-7ECD47677420A9D6BFB3-R193-01).** One lane has missing tail evidence while top results agree; fused result is incomplete; revoked scope stops final output.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** MEDIAQ1 exact rank/fusion and complete scoped coverage.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-MEDIAQ1-fusion-fixture: Compute exact positive text matches wholly inside supplied segment boundaries and exact vector scores over complete synthetic eligible pairs; rank each complete lane then sum reciprocal ranks exact before TOP.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [165-mediaq1-exact-ranking-and-resources.md](../../../../docs/implementation/165-mediaq1-exact-ranking-and-resources.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-7ECD47677420A9D6BFB3-R196-01.** This execution/media_search role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-7ECD47677420A9D6BFB3-R196-01 (NotRun; verifies REQ-7ECD47677420A9D6BFB3-R196-01).** r1/r2 reversed ranks tie exact 1/61+1/62 and canonical pair breaks; segments a,b do not match ab across boundary; no raw score/snippet output or partial fusion. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-MEDIAQ1-fusion-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Propose one private cfg(test) child attachment of tests/integration/media_search.rs (relative ../../../../tests/integration/media_search.rs) to crates/samueldb-query/src/execution/media_search.rs only under exact named query-mediaq1-fusion-fixture unit selector. Same Rev196 owner proposal QUERY-MEDIAQ1-fusion-fixture and this test attachment require JOINT explicit approval; no previously approved public runtime role or graph broadened. Preserve prior owner inline fixtures. No separate Cargo target, edges, new path, public exposure, or ordinary module inclusion; reject duplicate same-path target.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [media_search.contract.md](../../../../tests/integration/media_search.contract.md).

**REQ-7ECD47677420A9D6BFB3-R196-02.** crates/samueldb-query/src/execution/media_search.contract.md MUST select only exact private tests/integration/media_search.rs source under query-mediaq1-fusion-fixture and never export it.

**TEST-7ECD47677420A9D6BFB3-R196-02 (NotRun; verifies REQ-7ECD47677420A9D6BFB3-R196-02).** NotRun: validate query-mediaq1-fusion-fixture ordinary versus unit source graph; duplicate separate tests/integration/media_search.rs target or ordinary include fails.

**Design handoff disposition:** Joint owner scope and private test attachment proposal.

**Remaining gate:** Actual source and test graph NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/media_search.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-MEDIAQ1-fusion-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7ECD47677420A9D6BFB3-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/media_search.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-7ECD47677420A9D6BFB3-R197-01 (NotRun; verifies REQ-7ECD47677420A9D6BFB3-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/media_search.contract.md membership and scope QUERY-MEDIAQ1-fusion-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Complete exact text lane segment matching, Model vector ranking and exact Numeric Rational reciprocal fusion; return only pair identities and no live authority. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-7ECD47677420A9D6BFB3-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-7ECD47677420A9D6BFB3-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
