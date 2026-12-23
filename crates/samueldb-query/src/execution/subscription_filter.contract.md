---
document_id: "SDB-DOC-13CB4503B796851FCA8A"
title: "Contract: crates/samueldb-query/src/execution/subscription_filter.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/subscription_filter.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/subscription_filter.contract.md"
implementation_path: "crates/samueldb-query/src/execution/subscription_filter.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-13CB4503B796851FCA8A-R153-01","REQ-13CB4503B796851FCA8A-R153-02","REQ-13CB4503B796851FCA8A-R193-01","REQ-13CB4503B796851FCA8A-R196-01","REQ-13CB4503B796851FCA8A-R197-01"]
test_ids: ["TEST-13CB4503B796851FCA8A-8280448FF8","TEST-13CB4503B796851FCA8A-718F0724C7","TEST-13CB4503B796851FCA8A-R153-01","TEST-13CB4503B796851FCA8A-R153-02","TEST-13CB4503B796851FCA8A-R193-01","TEST-13CB4503B796851FCA8A-R196-01","TEST-13CB4503B796851FCA8A-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "8a7e617268fbf3ed9f5df1a36b77de31d5228a4fbdc0672bdf7443c1c8ef1e45"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0d946ef11be0103bd56c98e3e65158e00fca60c69689aaecd06d6c09834d8ff8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-13CB4503B796851FCA8A-718F0724C7"],"verification":["TEST-13CB4503B796851FCA8A-718F0724C7"]}}
paired_requirement_tests: [{"requirement":"REQ-13CB4503B796851FCA8A-R153-01","test":"TEST-13CB4503B796851FCA8A-R153-01","status":"NotRun"},{"requirement":"REQ-13CB4503B796851FCA8A-R153-02","test":"TEST-13CB4503B796851FCA8A-R153-02","status":"NotRun"},{"requirement":"REQ-13CB4503B796851FCA8A-R193-01","test":"TEST-13CB4503B796851FCA8A-R193-01","status":"NotRun"},{"requirement":"REQ-13CB4503B796851FCA8A-R196-01","test":"TEST-13CB4503B796851FCA8A-R196-01","status":"NotRun"},{"requirement":"REQ-13CB4503B796851FCA8A-R197-01","test":"TEST-13CB4503B796851FCA8A-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"STREAM1 authorized image coverage and CDC acknowledgement authority"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-STREAM1-transition-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-STREAM1-transition-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/subscription_filter.rs

**Proposed Safe Rust source; not implemented.** Owner: query. [SDL-STREAM1](../../../../docs/implementation/124-sdl-stream1-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Bind and evaluate authorized predicate for before and after images, then project membership transitions. Use scope-safe exact values; CDC and stream own evidence and delivery.

## Required acceptance
Unknown required image stops ordinary batches; terminal receipt and authorization are never produced by this module.

## Private progress through filtered stream history (R071)

Return private VerifiedEmpty only after checking the complete ordered committed envelope, required image and transform coverage, authorized filter use and pinned definition/schema/policy. FALSE or UNKNOWN after valid evaluation may contribute to empty; absent before image, denied dependency, unsupported field, cancel or expired pin never does. No public count or reason for private nonmatches.

## Query semantics and completion (R080)

Determine membership from authorized before/after images and TRUE-only evaluation. TRUE to not-TRUE is exit; if required before image is unavailable do not treat it as false or report a successful empty filter.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input VerifiedCommittedChange and authorized pinned filter/schema; output only logical membership projection or private qualified empty. Verify required image roles and exact predicate use, evaluate before/after membership, then pass projection to independent delivery owner. Missing image throws away private projection, never advances cursor. Fixture: TRUE→UNKNOWN exits qualified filter membership; absent required before image is not a nonmatch.

## Paired interface R093 · Q22

[Integration rule Q22](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q22) · [Counterpart](../../../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md).

Q22 consumer of bound subscription semantics and verified change images. Require exact role and version, evaluate before/after authorized membership, and emit private transition or verified empty to delivery owner. Fixture: TRUE to UNKNOWN can be qualified exit; missing required before-image is not UNKNOWN and must not advance public cursor.

## Implementation acceptance R096-QUERY-17

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C17 membership versus missing. In admitted filtered stream same scoped commit and ordered images before TRUE and after FALSE generate a private exit projection; delivery owner retains receipts. Control remove mandatory before image; no exit, private verified-empty marker or next frontier publication. Evidence includes source/cut roles and filter manifest, with proof of no owner cursor advance on control.

## End-to-end schedule R099-Q07-3

[Implementation schedule Q07](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q07) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#end-to-end-schedule-r099-q07-1) · [Step 2](../../../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#end-to-end-schedule-r099-q07-2). Documentary acceptance only; not executed.

Q07/3 private change classification. Under qualified filter and verified scoped committed before TRUE and after FALSE, produce exit projection only for delivery owner. Control omit required before image: refusal, no tick, public success or cursor advance. Retire filter attempt resources and verify delivery owner remains responsible for per-batch publication and acknowledgement.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record before/after image roles and verified committed frontier, private TRUE→FALSE exit, terminal outcome class and delivery-owner cursor position before/after. Independent truth table classifies fully typed images only; missing required before image is not FALSE or UNKNOWN. Any invented exit, VerifiedEmpty or cursor advance under missing/denied image failure blocks signoff, even if no publicly visible data rows were emitted.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive verified scoped committed change plus pinned authorized filter/schema from independent delivery owner; query evaluates typed before/after membership and returns private transition or qualified empty evidence. Never own terminal receipt, subscriber ACK or public cursor. Missing required image/permission fails without using null/false fallback or forwarding delivery progress; existing stream/CDC owner alone controls release and resume.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Verified before TRUE and after FALSE under scoped committed images yields only an exit projection for owner delivery. Missing required before image or denied dependency refuses private classification, never VerifiedEmpty or cursor advance. Close working buffers without mutating delivery ownership; retry permitted only under requalified image coverage and same authorized definition, otherwise owner separately follows established resnapshot/stop rules.

## Master clause reconciliation R117 M39-229

[Pinned master clause M39-229](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2758-L2758) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m39-229). Reviewed-partial; design only, runtime NotRun.

For opted-in exact filtering of a verified logical change, freeze before/after field-role dependencies and precedence of transition semantics with the definition generation. Do not compare projected payload equality to bypass evaluating either required image: an unprojected predicate field may change membership. A replay with same projected bytes but different image identity requires ordinary verified evidence and cannot advance delivery cursor from projection alone.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified streaming subscription profile, not G1-V reader cursor and not SQL0. Need verified image roles and ordering, filter/terminal reconciliation and current per-batch publication by delivery owner, including missing-image stop and permitted resume. While gated no subscription handle, progress marker or frontier advance; typed runtime can still offer admitted local Scan but not changefeed semantics.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive exact scoped verified change-role evidence through authorized caller and typed query/security bindings, not stream transport or CDC persistence ownership. Query filter returns provisional classified images/transition, while independently qualified delivery owner handles queue fence, cursors and ACKs. Missing before image or denied role refuses; no ordinary empty marker or advancing resume state from filter alone.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

In independently qualified stream filter, verify committed images before TRUE and after UNKNOWN under one authorized definition. Independent profile truth table gives exit of previous membership; missing before image cannot count as UNKNOWN or FALSE. Retain both typed image witnesses, private transition output and independent delivery owner's unchanged cursor/ack on negative, demonstrating no filter-owned delivery advancement.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R129 | Review section |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R110 | Review section |
| Data model | L13: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R087 | Review section |
| Behaviour | L13: literal candidate | Review context |
| Integration | L19: Implementation handoff R087 | Review section |
| Concurrency | L77: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L71: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R113 | Review section |
| Recovery | L55: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R123 | Review section |
| Observability | L43: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-13CB4503B796851FCA8A-8280448FF8 | 43 | evidence_group |
| TEST-13CB4503B796851FCA8A-718F0724C7 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R087; L24: Input VerifiedCommittedChange and authorized pinned filter/schema; output only logical membership projection or private qualified empty. Verify required image roles and exact predicate use, evaluate before/after membership, then pass projection to independent delivery owner. Missing image throws away private projection, never advances cursor. Fixture: TRUE→UNKNOWN exits qualified filter membership; absent required before image is not a nonmatch. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R129; L78: Receive exact scoped verified change-role evidence through authorized caller and typed query/security bindings, not stream transport or CDC persistence ownership. Query filter returns provisional classified images/transition, while independently qualified delivery owner handles queue fence, cursors and ACKs. Missing before image or denied role refuses; no ordinary empty marker or advancing resume state from filter alone.; existing IDs TEST-13CB4503B796851FCA8A-718F0724C7 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R113; L60: Verified before TRUE and after FALSE under scoped committed images yields only an exit projection for owner delivery. Missing required before image or denied dependency refuses private classification, never VerifiedEmpty or cursor advance. Close working buffers without mutating delivery ownership; retry permitted only under requalified image coverage and same authorized definition, otherwise owner separately follows established resnapshot/stop rules. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R132; L84: In independently qualified stream filter, verify committed images before TRUE and after UNKNOWN under one authorized definition. Independent profile truth table gives exit of previous membership; missing before image cannot count as UNKNOWN or FALSE. Retain both typed image witnesses, private transition output and independent delivery owner's unchanged cursor/ack on negative, demonstrating no filter-owned delivery advancement.; existing IDs TEST-13CB4503B796851FCA8A-718F0724C7 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted predicate and before/after scoped images → membership transition projection.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [filter.contract.md](filter.contract.md) · [incremental_view.contract.md](incremental_view.contract.md).

### Normative behaviour and paired acceptance

**REQ-13CB4503B796851FCA8A-R153-01.** MUST distinguish entering, leaving and nonmembership without creating stream delivery evidence

**TEST-13CB4503B796851FCA8A-R153-01 (NotRun; verifies REQ-13CB4503B796851FCA8A-R153-01).** NotRun: Change authorized row from predicate false to true then true to false; assert enter/leave transitions and no receipt emitted.

**REQ-13CB4503B796851FCA8A-R153-02.** MUST stop ordinary batches when required image is unknown

**TEST-13CB4503B796851FCA8A-R153-02 (NotRun; verifies REQ-13CB4503B796851FCA8A-R153-02).** NotRun: Supply unknown before-image and admitted after-image true; assert no fabricated enter transition and no normal batch completion.

### Applicability and remaining decisions

Predicate and membership computation only; CDC/stream own frontier/evidence/delivery.

**Open before D4:** Before/after provider and current scope fixtures remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Evaluate before and after independently under exact predicate and permissions; only known memberships permit enter/leave/retain transitions. Never infer absent before image from UNKNOWN or denied. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [124-sdl-stream1-profile.md](../../../../docs/implementation/124-sdl-stream1-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md).

**REQ-13CB4503B796851FCA8A-R193-01.** Evaluate before and after independently under exact predicate and permissions; only known memberships permit enter/leave/retain transitions; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-13CB4503B796851FCA8A-R193-01 (NotRun; verifies REQ-13CB4503B796851FCA8A-R193-01).** Before true, after false permits leave; unknown before and false after refuses ordinary batch rather than no-op.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** STREAM1 authorized image coverage and CDC acknowledgement authority.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-STREAM1-transition-fixture: Evaluate complete explicitly supplied before/after fixture images with exact typed predicate; derive one membership transition and permitted projection, no CDC or cursor/receipt.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [125-sdl-stream1-change-semantics.md](../../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-13CB4503B796851FCA8A-R196-01.** This execution/subscription_filter role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-13CB4503B796851FCA8A-R196-01 (NotRun; verifies REQ-13CB4503B796851FCA8A-R196-01).** Absent→1 Enter, 1→2 Exit, 1→1 Update, Null→2 None; missing/denied old image fails instead of classifying absent. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-STREAM1-transition-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/subscription_filter.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-STREAM1-transition-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-13CB4503B796851FCA8A-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/subscription_filter.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-13CB4503B796851FCA8A-R197-01 (NotRun; verifies REQ-13CB4503B796851FCA8A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/subscription_filter.contract.md membership and scope QUERY-STREAM1-transition-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-13CB4503B796851FCA8A-R236-01.** Exact original synthetic BEFORE/AFTER key and descriptor, explicit absent vs missing evidence, authorized local typed equality and projection; Enter/Exit/Update/None complete transition only. Existing actual provider, authorization and release scopes held independently.

**TEST-13CB4503B796851FCA8A-R236-01 (NotRun in design; verifies REQ-13CB4503B796851FCA8A-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
