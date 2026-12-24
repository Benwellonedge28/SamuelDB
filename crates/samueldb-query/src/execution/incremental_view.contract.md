---
document_id: "SDB-DOC-0A4A9926469926ACA486"
title: "Rust contract: crates/samueldb-query/src/execution/incremental_view.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/incremental_view.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/incremental_view.contract.md"
implementation_path: "crates/samueldb-query/src/execution/incremental_view.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0A4A9926469926ACA486-813FFB0E44","REQ-0A4A9926469926ACA486-6D2BA34116","REQ-0A4A9926469926ACA486-R153-01","REQ-0A4A9926469926ACA486-R153-02","REQ-0A4A9926469926ACA486-R193-01","REQ-0A4A9926469926ACA486-R196-01","REQ-0A4A9926469926ACA486-R197-01"]
test_ids: ["TEST-0A4A9926469926ACA486-A2E94225D0","TEST-0A4A9926469926ACA486-FAA3E4B4D5","TEST-0A4A9926469926ACA486-26A923AB66","TEST-0A4A9926469926ACA486-R153-01","TEST-0A4A9926469926ACA486-R153-02","TEST-0A4A9926469926ACA486-R193-01","TEST-0A4A9926469926ACA486-R196-01","TEST-0A4A9926469926ACA486-R197-01"]
referenced_requirement_ids: ["F69","P099"]
prior_document_sha256: "0582c9ef65cfa8a4ef2e184209a68f694086329cef00210bdafe6fc43bc1e3d8"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5c1e57124b99fe1229c02507f33bd57376f732dc08699b39fa33723ebcb43ac7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0A4A9926469926ACA486-813FFB0E44","REQ-0A4A9926469926ACA486-6D2BA34116"],"dependency":["TEST-0A4A9926469926ACA486-26A923AB66"],"verification":["TEST-0A4A9926469926ACA486-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-0A4A9926469926ACA486-R153-01","test":"TEST-0A4A9926469926ACA486-R153-01","status":"NotRun"},{"requirement":"REQ-0A4A9926469926ACA486-R153-02","test":"TEST-0A4A9926469926ACA486-R153-02","status":"NotRun"},{"requirement":"REQ-0A4A9926469926ACA486-R193-01","test":"TEST-0A4A9926469926ACA486-R193-01","status":"NotRun"},{"requirement":"REQ-0A4A9926469926ACA486-R196-01","test":"TEST-0A4A9926469926ACA486-R196-01","status":"NotRun"},{"requirement":"REQ-0A4A9926469926ACA486-R197-01","test":"TEST-0A4A9926469926ACA486-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"F69 view publication authority, delta completeness and supported reducer set"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-VIEW1-delta-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-VIEW1-delta-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/execution/incremental_view.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/incremental_view.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** [35-advanced-features-work-packages](../../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F69](../../../../docs/implementation/features/F69.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized baseline snapshot and contiguous committed deltas → published derived result + frontier

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Deduplicate batches, apply retractions and exact groups under scope, atomically mark frontier, re-evaluate on gap

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Dirty/ResnapshotRequired before falsely current result

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash before frontier update leaves old view intact; replay matches full exact query
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact-cut materialized view selection (R075)

Pin one verified immutable stripe manifest and coverage at admission. Resolve every subsequent batch from that exact generation under current release permission. Later view refresh never switches an in-flight reader. Revocation or integrity loss prevents complete result and invalidates pending rows.

## Exact observations and bounded native execution (R082)

Treat same multi-input commit as one atomic delta relative to old multiplicities, including the cross-term when both join inputs change. Replayed identical committed batches must not double-apply; a gap may not advance the derived frontier, and a changed policy basis blocks old publication. Fixture: inserting one matching row into both initially empty sides in commit D creates one join row exactly at D; failing between staged delta and frontier must leave only the prior ready state or the full new state.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-228](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-228).

The optional exact-local analytics slice binds definition and fully covered source cut; replayed delta identity cannot double-apply retraction. Removing the last nonnull contribution restores SUM=NULL or removes a now-absent grouped row per the admitted mode. Lagging view coverage cannot be served as exact-current.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FrozenDefinition, contiguous committed deltas and prior exact frontier; output private staged view revision with matching applied cut. Validate scope/coverage and dedupe exact delta identity, apply retractions/inserts and commit new result only through owner. A gap drops staged effects, retaining old revision. Fixture: replay identity with same digest has no duplicate effect; contradictory replay or unproven next commit refuses advance.

## Paired interface R093 · Q18

[Integration rule Q18](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q18) · [Counterpart](../../../../crates/samueldb-query/src/optimizer/mod.contract.md).

Q18 producer of materialized read evidence for optimizer admission. Emit exact-cut immutable coverage and definition/epoch only after verified complete apply; never credit unknown delta or trim source dependencies. Fixture: view sealed for cut 9 can attest only its qualified cover, not cut 8 or a partial path toward cut 10.

## Implementation acceptance R095-QUERY-18

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B18 empty frontier still advances only by proof. In qualified exact-cut optional view, apply already scoped no-row-effect commit cut 8→9 only with contiguous terminal evidence; covered empty observation distinct from source gap. Control provide cut label 9 with missing terminal, do not publish new view cut even if rows unchanged. Record descriptor, base/new cover and one authoritative view update receipt; discard private staged frontiers on failure.

## End-to-end schedule R100-Q05-1

[Implementation schedule Q05](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q05) · [Step 2](../../../../crates/samueldb-query/src/optimizer/mod.contract.md#end-to-end-schedule-r100-q05-2) · [Step 3](../../../../crates/samueldb-query/src/reproducibility.contract.md#end-to-end-schedule-r100-q05-3). Documentary acceptance only; not executed.

Q05 role 1. Under optional qualified exact view path publish complete derived revision at cut 8 for frozen grouped exact aggregate with [NULL,7,−7]. Merge exact dependencies and cover evidence; prove SUM 0 and known nonnull count. Control missing terminal-delta coverage at next cut cannot publish view cut 9 even if cached result happens equal.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record source/window definition digest, matched exact cut, applied delta identities and committed view/reducer state before and after replay. Independently recompute [NULL,7,−7] at cut 8 to verify SUM zero and two nonnull contributions, then remove cut 9 terminal evidence. A visible cut advance, duplicate application, or successful exact-current status with missing proof blocks signoff even when row values appear unchanged.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume immutable definition identity, proven source cover and committed delta evidence through existing query/transaction scope. Verify continuity and dedupe before privately applying exact changes, hand staged view version plus matched frontier to owning publication path; no catalog write/replay ownership here. Contradictory replay, stale definition or lost coverage refuses advance and leaves previous qualified view untouched rather than serving as exact-current.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Matching verified same-definition deltas through cut 9 can stage exact new view while duplicate same identity is acknowledged according to existing dedupe, without double applying. Missing required terminal proof or contradictory repeated identity blocks publication; discard staged deltas and retain prior qualified cut lease. Owner may resume from verified prior cover or authorized rebuild, never claim cut 9 on unchanged-looking values.

## Master clause reconciliation R120 M09-009

[Pinned master clause M09-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L367-L367) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-009). Reviewed-partial; design only, runtime NotRun.

Bind the immutable view definition, field/role dependencies and governing visible-cut basis before exposing its typed result contract. For an optional exact materialized view, record complete applied source cut separately from definition identity; a matching definition alone cannot certify read eligibility. If coverage lags or rights change, preserve owner state, and allow only independently qualified original-cut reference or refusal.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional exact-cut materialized view path, not G1-V catalog publication or SQL0 baseline. Block release until exact source/definition/cut cover, delta dedupe, NULL/zero semantics and gap/crash parity prove owner-controlled application. While disabled retain qualified base query or refusal; later watermark or same visible result cannot stand for requested-cut eligibility.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing transaction/source decision evidence, model descriptors and query-owned view-definition scope to stage bounded delta application, not CDC append or catalog publication APIs outside approved edges. Publish only through owning coordinated view/catalog/transaction path. Gap, contradictory replay or wrong role key stops advancement; complete mismatched-cut cached values do not authorize a successful view update.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under optional exact view, recompute aggregate [NULL,7,−7] at verified cut 8 via independent full source fold: SUM zero and nonnull count 2. Submit incomplete delta toward 9 whose displayed values look unchanged; owner must not advance eligible cut or serve exact-current via stale view. Retain source and definition manifest, cover, stage/commit dispositions, and evidence duplicate intended delta cannot be counted twice.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L99: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0A4A9926469926ACA486-813FFB0E44 | 12 | requirement_group |
| REQ-0A4A9926469926ACA486-6D2BA34116 | 17 | requirement_group |
| TEST-0A4A9926469926ACA486-A2E94225D0 | 22 | evidence_group |
| TEST-0A4A9926469926ACA486-FAA3E4B4D5 | 65 | evidence_group |
| TEST-0A4A9926469926ACA486-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input FrozenDefinition, contiguous committed deltas and prior exact frontier; output private staged view revision with matching applied cut. Validate scope/coverage and dedupe exact delta identity, apply retractions/inserts and commit new result only through owner. A gap drops staged effects, retaining old revision. Fixture: replay identity with same digest has no duplicate effect; contradictory replay or unproven next commit refuses advance. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Deduplicate batches, apply retractions and exact groups under scope, atomically mark frontier, re-evaluate on gap; existing IDs REQ-0A4A9926469926ACA486-813FFB0E44, REQ-0A4A9926469926ACA486-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R129; L100: Use existing transaction/source decision evidence, model descriptors and query-owned view-definition scope to stage bounded delta application, not CDC append or catalog publication APIs outside approved edges. Publish only through owning coordinated view/catalog/transaction path. Gap, contradictory replay or wrong role key stops advancement; complete mismatched-cut cached values do not authorize a successful view update.; existing IDs TEST-0A4A9926469926ACA486-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R113; L82: Matching verified same-definition deltas through cut 9 can stage exact new view while duplicate same identity is acknowledged according to existing dedupe, without double applying. Missing required terminal proof or contradictory repeated identity blocks publication; discard staged deltas and retain prior qualified cut lease. Owner may resume from verified prior cover or authorized rebuild, never claim cut 9 on unchanged-looking values. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R132; L106: Under optional exact view, recompute aggregate [NULL,7,−7] at verified cut 8 via independent full source fold: SUM zero and nonnull count 2. Submit incomplete delta toward 9 whose displayed values look unchanged; owner must not advance eligible cut or serve exact-current via stale view. Retain source and definition manifest, cover, stage/commit dispositions, and evidence duplicate intended delta cannot be counted twice.; existing IDs TEST-0A4A9926469926ACA486-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0A4A9926469926ACA486-813FFB0E44, REQ-0A4A9926469926ACA486-6D2BA34116 and existing verification identifiers TEST-0A4A9926469926ACA486-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized baseline plus contiguous committed deltas → derived result and matching frontier.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [aggregation.contract.md](aggregation.contract.md) · [subscription_filter.contract.md](subscription_filter.contract.md).

### Normative behaviour and paired acceptance

**REQ-0A4A9926469926ACA486-R153-01.** MUST apply retractions and deduplicate verified delta identity before frontier advances

**TEST-0A4A9926469926ACA486-R153-01 (NotRun; verifies REQ-0A4A9926469926ACA486-R153-01).** NotRun: Starting count 2, receive one retraction twice with same committed identity; assert count 1 and single frontier advancement.

**REQ-0A4A9926469926ACA486-R153-02.** MUST mark result Dirty or ResnapshotRequired for a gap instead of claiming freshness

**TEST-0A4A9926469926ACA486-R153-02 (NotRun; verifies REQ-0A4A9926469926ACA486-R153-02).** NotRun: Skip frontier n+1 and deliver n+2; verify result not labeled current and no gap-crossing frontier update.

### Applicability and remaining decisions

Derived query state; not source transaction commit or stream retention authority.

**Open before D4:** Atomic frontier/result evidence and replay fixtures remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Stage exact retractions and additions against one published prior frontier. Commit derived output and advanced frontier together using owner; a repeated exact delta is one advancement, divergence requires resolution. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [35-advanced-features-work-packages.md](../../../../docs/implementation/35-advanced-features-work-packages.md) · [F69.md](../../../../docs/implementation/features/F69.md) · [RUST-CONTRACT-INDEX.md](../../../../docs/implementation/RUST-CONTRACT-INDEX.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-0A4A9926469926ACA486-R193-01.** Stage exact retractions and additions against one published prior frontier; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-0A4A9926469926ACA486-R193-01 (NotRun; verifies REQ-0A4A9926469926ACA486-R193-01).** Duplicate delta at position 8 leaves one application; missing 9 then 10 leaves old frontier marked dirty; no current view assertion.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** F69 view publication authority, delta completeness and supported reducer set.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-VIEW1-delta-fixture: Apply exact before-retractions and after-additions from complete supplied synthetic one-successor delta, independently recompute result, return private aggregate/frontier proposal only.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [32-incremental-exact-views.md](../../../../docs/implementation/32-incremental-exact-views.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [view.contract.md](../../../samueldb-model/src/relational/view.contract.md).

**REQ-0A4A9926469926ACA486-R196-01.** This execution/incremental_view role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-0A4A9926469926ACA486-R196-01 (NotRun; verifies REQ-0A4A9926469926ACA486-R196-01).** Baseline A2/BNull F8; replace A−2, remove B, insert C2 F9 yields count2,countvalue2,sum0; gap or mismatched before refuses no private new frontier. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-VIEW1-delta-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/incremental_view.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-VIEW1-delta-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0A4A9926469926ACA486-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/incremental_view.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0A4A9926469926ACA486-R197-01 (NotRun; verifies REQ-0A4A9926469926ACA486-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/incremental_view.contract.md membership and scope QUERY-VIEW1-delta-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Recompute complete prior and successor aggregates independently; verify coalesced per-key before/after images and exact coverage before Model successor proposal, no durable frontier. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-0A4A9926469926ACA486-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-0A4A9926469926ACA486-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
