---
document_id: "SDB-DOC-832EC1BF7FE4C76F292C"
title: "Contract: tests/integration/media_search.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/media_search.rs"
contract_level: 5
design_path: "tests/integration/media_search.contract.md"
implementation_path: "tests/integration/media_search.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-832EC1BF7FE4C76F292C-R154-01","REQ-832EC1BF7FE4C76F292C-R154-02","REQ-832EC1BF7FE4C76F292C-R193-01","REQ-832EC1BF7FE4C76F292C-R196-01","REQ-832EC1BF7FE4C76F292C-R197-01"]
test_ids: ["TEST-832EC1BF7FE4C76F292C-BED7DE933A","TEST-832EC1BF7FE4C76F292C-0DE88809FB","TEST-832EC1BF7FE4C76F292C-R154-01","TEST-832EC1BF7FE4C76F292C-R154-02","TEST-832EC1BF7FE4C76F292C-R193-01","TEST-832EC1BF7FE4C76F292C-R196-01","TEST-832EC1BF7FE4C76F292C-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "6cd5978c6d1953f9aa49d0a9596241694f442aff4f8b9a936a064b6ccff7033c"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5506ec2d8b08515a749c0cc4c974cc52f3703ecc4de4e3f56ee41155fe618b2d"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-832EC1BF7FE4C76F292C-0DE88809FB"],"verification":["TEST-832EC1BF7FE4C76F292C-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-832EC1BF7FE4C76F292C-R154-01","test":"TEST-832EC1BF7FE4C76F292C-R154-01","status":"NotRun"},{"requirement":"REQ-832EC1BF7FE4C76F292C-R154-02","test":"TEST-832EC1BF7FE4C76F292C-R154-02","status":"NotRun"},{"requirement":"REQ-832EC1BF7FE4C76F292C-R193-01","test":"TEST-832EC1BF7FE4C76F292C-R193-01","status":"NotRun"},{"requirement":"REQ-832EC1BF7FE4C76F292C-R196-01","test":"TEST-832EC1BF7FE4C76F292C-R196-01","status":"NotRun"},{"requirement":"REQ-832EC1BF7FE4C76F292C-R197-01","test":"TEST-832EC1BF7FE4C76F292C-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"MEDIAQ1 exact cross-modal scoring and complete authorization; no approximate fallback."}
r196_review: {"disposition":"Positive narrow candidate with joint pending Rev196 owner scope and private test-source approval; runtime NotRun","remaining_gate":"Actual protected search, embedding provider and live final fence remain held."}
approved_design_scopes: ["VERIFY-MEDIA_SEARCH: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/media_search.rs

**Proposed Safe Rust source, not implemented.** Owner: testkit. [Profile](../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [Response fence](../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Verify scoped OCR and transcript text, cross-modal embeddings, exact fusion and error-without-output under faults.

## Required acceptance
Q01–Q12 plus independent oracle and fault schedule.

## Independent integration oracles (R082)

Index literal composed é in one current eligible slot and decomposed e + combining acute in another. A matching single term selects only identical scalars; repeated identical terms refuse. Equal-dimensional vectors registered under incompatible space identity must not affect ranking.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Media collection admits a reviewed TEXT slot for revision R1; unreviewed sibling and stale R2 slot also contain same literal `cat`. Query with authorized text rank use and return only R1, no score or hidden slot count. Remove rank-use while keeping basic projection permission and require refusal even at TOP 0. Emit licensed lane, policy/collection snapshot and emitted exact pair set.

## Paired interface R089 · V07

[Integration rule V07](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v07) · [Counterpart](../../tests/integration/media_extraction.contract.md).

V07 consumption half paired with media_extraction: register current-eligible members with R5 dog and an independently qualified historical R4 cat. Under current-only collection, exact query cat cannot return R5 or chase R4; dog returns R5 once. Separate explicit authorized historical collection may return R4 when qualified. Remove rank-use before final release and require no list even if ranking produced candidate; emit profile, collection cut, pair and denial classes.

## Implementation acceptance R094-TESTS-24

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A24 condition: exact approved literal lane data cat for revision R5 and authorized result pair prepared. Interrupt at final rank-use revalidation and revoke use-only right while keeping asset projection. No ordered pairs or hidden counts; zero automatic processor calls; release private results/pins after drain. Stable-rights control yields R5 only. Emit binding/cut, policy decision and output count, no raw unapproved text.

## End-to-end schedule R098-V07-3

[Implementation schedule V07](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v07) · [Step 1](../../tests/integration/multimodal_assets.contract.md#end-to-end-schedule-r098-v07-1) · [Step 2](../../tests/integration/media_extraction.contract.md#end-to-end-schedule-r098-v07-2). Documentary acceptance only; not executed.

V07 independent observable: current-only exact literal search cat never upgrades staged R1 derivative into R2 result; separately authorized explicit historical listing may return R1 only with qualified adopted slot. Withdraw rank-use before final response and require no pair/count even if metadata projection remains permitted. Compare collection cut and pair IDs, zero processor calls from search, exact cleanup of staged results.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R098-V07-3 sign-off binds exact MEDIAQ1 target, authorized collection cut and independently selected R1/R2 slots. Literal cat tests current R2 and separately approved historical R1 without slot substitution; rank-use revoke must yield no successful pairs or hidden counts. Missing actual rank fence, complete response observation or processor sentinel makes Incomplete rather than acceptable empty result.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wait for authorized immutable slots from samueldb-model/src/media/review.rs and exact lane execution/publication through samueldb-query/src/execution/media_search.rs. Freeze independent collection membership, embedding/text grant and slot-version fixtures before invoking typed query; supply scoped pair-only evidence to multimodal qualification. Missing rank-use or coverage observer blocks exact result signoff, not permission to run extractors automatically.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R098-V07-3: current-only cat may yield no authorized pair and unadmitted rank-use must refuse; full response with unauthorized R1/R2 or hidden count after reached revoke is Fail. Missing collection/current-fence or independent egress witness is Incomplete. Retain approved scoped project IDs and exact traversal cut, clean private result allocations, then rerun same authorized projection and separately qualified historical control.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A still-authorized asset projection with revoked rank-use right cannot release a ranked typed pair list even without explicit score. Use independently described same-space and exact current-slot controls, then remove rank-use immediately before qualified publication; check no hidden modality, candidate counts or derivative fallback. TOP 0 still proves admitted bindings/authority rather than being the security workaround.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-MEDIAQ1 exact lane profile. Query/media/security owners independently check approved revision/slot, exact domain and ranking completeness, live authorization and result projection. Missing or revoked rank-use emits no successful ordered result and never substitutes stale derivative/approximation. Requalify feature tuple, comparison space or current representation proof; exact original media read does not imply cross-modal retrieval readiness.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

samueldb-query/src/execution/media_search.rs consumes admitted active slots and final authority, while samueldb-model/src/media/review.rs supports independently checked governed result eligibility. Search suite must not call processor directly or guess slot from bytes to turn absence into matching text. Withhold approved R2 slot while retaining R1 text and observe no unauthorized hit or processor call; no fixture grants rank-use outside admitted scope.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ17 rank worksheet: registered current collection marks R2 latest approved membership with reviewed literal dog, R1 cat only historical. Exact current cat cannot borrow R1 derivative; admitted dog lane returns R2 once, and separate historic profile may expose R1 subject to scope. Revoke rank-use before final fence and compare zero output versus reviewed control, retaining cut/slot/policy identifiers without raw protected text. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L73: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R126 | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L49: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L19: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/media_search.rs | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L37: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R115 | Review section |
| Recovery | L51: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R125 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Contract: tests/integration/media_search.rs | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-832EC1BF7FE4C76F292C-BED7DE933A | 39 | evidence_group |
| TEST-832EC1BF7FE4C76F292C-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Media collection admits a reviewed TEXT slot for revision R1; unreviewed sibling and stale R2 slot also contain same literal `cat`. Query with authorized text rank use and return only R1, no score or hidden slot count. Remove rank-use while keeping basic projection permission and require refusal even at TOP 0. Emit licensed lane, policy/collection snapshot and emitted exact pair set. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R126; L74: samueldb-query/src/execution/media_search.rs consumes admitted active slots and final authority, while samueldb-model/src/media/review.rs supports independently checked governed result eligibility. Search suite must not call processor directly or guess slot from bytes to turn absence into matching text. Withhold approved R2 slot while retaining R1 text and observe no unauthorized hit or processor call; no fixture grants rank-use outside admitted scope.; existing IDs TEST-832EC1BF7FE4C76F292C-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R115; L56: R098-V07-3: current-only cat may yield no authorized pair and unadmitted rank-use must refuse; full response with unauthorized R1/R2 or hidden count after reached revoke is Fail. Missing collection/current-fence or independent egress witness is Incomplete. Retain approved scoped project IDs and exact traversal cut, clean private result allocations, then rerun same authorized projection and separately qualified historical control. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: VQ17 rank worksheet: registered current collection marks R2 latest approved membership with reviewed literal dog, R1 cat only historical. Exact current cat cannot borrow R1 derivative; admitted dog lane returns R2 once, and separate historic profile may expose R1 subject to scope. Revoke rank-use before final fence and compare zero output versus reviewed control, retaining cut/slot/policy identifiers without raw protected text. NotRun.; existing IDs TEST-832EC1BF7FE4C76F292C-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

MEDIAQ1 exact search harness checks literal-scalar term matching, compatible typed spaces and scoped publication against independent candidate oracle.

Controlling and related design paths: [164-sdl-mediaq1-exact-cross-modal-search.md](../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [166-mediaq1-policy-publication-and-compatibility.md](../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md).

### Normative behaviour and paired acceptance

**REQ-832EC1BF7FE4C76F292C-R154-01.** Exact text profile MUST NOT equate composed and decomposed scalars without a qualified rule.

**TEST-832EC1BF7FE4C76F292C-R154-01 (NotRun; verifies REQ-832EC1BF7FE4C76F292C-R154-01).** NotRun: Index composed é in slot A and e+combining acute in B; search exact composed scalar; assert A eligible and B not matched.

**REQ-832EC1BF7FE4C76F292C-R154-02.** Equal-dimensional vectors in different registered space identities MUST NOT participate in cross-space ranking.

**TEST-832EC1BF7FE4C76F292C-R154-02 (NotRun; verifies REQ-832EC1BF7FE4C76F292C-R154-02).** NotRun: Register two 2-dim spaces X and Y, submit query in X; assert high-scoring Y vector omitted/refused as incompatible and no cross-space ranking result.

### Applicability and remaining decisions

Profile-specific matching and publication scopes remain separate from approximate retrieval.

**Open before D4:** Actual index/query oracle, revocation and descriptor validation remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use sealed eligible media IDs and independently scored part contributions under one exact profile. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [164-sdl-mediaq1-exact-cross-modal-search.md](../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [166-mediaq1-policy-publication-and-compatibility.md](../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [media_extraction.contract.md](media_extraction.contract.md) · [425-r094-implementation-acceptance-cards.md](../../docs/implementation/425-r094-implementation-acceptance-cards.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [multimodal_assets.contract.md](multimodal_assets.contract.md).

**REQ-832EC1BF7FE4C76F292C-R193-01.** A denied media candidate MUST not leak through fusion rank, count, or redacted-but-identifiable output.

**TEST-832EC1BF7FE4C76F292C-R193-01 (NotRun; verifies REQ-832EC1BF7FE4C76F292C-R193-01).** Synthetic admitted assets A/B plus denied C with strongest score. Compute eligible order from exact qualified scoring fixture for A/B; C absent from result and diagnostics. Inject missing required component and require no full result. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** MEDIAQ1 exact cross-modal scoring and complete authorization; no approximate fallback..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Exact synthetic finite eligible revision ranking fusion; no actual search engine or processor. Propose one private cfg(test) child attachment of tests/integration/media_search.rs (relative ../../../../tests/integration/media_search.rs) to crates/samueldb-query/src/execution/media_search.rs only under exact named query-mediaq1-fusion-fixture unit selector. Same Rev196 owner proposal QUERY-MEDIAQ1-fusion-fixture and this test attachment require JOINT explicit approval; no previously approved public runtime role or graph broadened. Preserve prior owner inline fixtures. No separate Cargo target, edges, new path, public exposure, or ordinary module inclusion; reject duplicate same-path target.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [media_search.contract.md](../../crates/samueldb-query/src/execution/media_search.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-832EC1BF7FE4C76F292C-R196-01.** Complete authorized fixture fusion MUST retain exact rational tie semantics, canonical pair comparison and segment boundaries; no intermediate scores/output on incomplete coverage.

**TEST-832EC1BF7FE4C76F292C-R196-01 (NotRun; verifies REQ-832EC1BF7FE4C76F292C-R196-01).** NotRun: selected Q lane r1/r2 reversed ranks produce tie 1/61+1/62 independently by rational addition; canonical pair comparator selects stable result. Separate segments a,b cannot match ab across boundary. Missing required evidence or work prevents complete fusion, no raw score/snippet output or real provider.

**Design handoff disposition:** Positive narrow candidate with joint pending Rev196 owner scope and private test-source approval; runtime NotRun.

**Remaining gate:** Actual protected search, embedding provider and live final fence remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/media_search.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-MEDIA_SEARCH. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-832EC1BF7FE4C76F292C-R197-01.** Preserve exact approved role tests/integration/media_search.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-832EC1BF7FE4C76F292C-R197-01 (NotRun; verifies REQ-832EC1BF7FE4C76F292C-R197-01).** RV197-APPROVAL: compare exact tests/integration/media_search.contract.md membership and scope VERIFY-MEDIA_SEARCH with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected private test implementation

Private cfg(test) child of Query media search only, checks exact literal segment boundaries and canonical pair ranking; no ordinary integration target or dependency.

**REQ-832EC1BF7FE4C76F292C-R237-01.** Keep this source only inside the existing approved private media fixture test branch.

**TEST-832EC1BF7FE4C76F292C-R237-01 (NotRun in contract).** Independent exact text ranking and malformed extent refusal; actual local evidence separate.
