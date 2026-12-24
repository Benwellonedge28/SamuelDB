---
document_id: "SDB-DOC-44FF266F45B59D9BF562"
title: "Rust contract: crates/samueldb-model/src/relational/view.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/relational/view.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/relational/view.contract.md"
implementation_path: "crates/samueldb-model/src/relational/view.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-44FF266F45B59D9BF562-813FFB0E44","REQ-44FF266F45B59D9BF562-6D2BA34116","REQ-44FF266F45B59D9BF562-R153-01","REQ-44FF266F45B59D9BF562-R153-02","REQ-44FF266F45B59D9BF562-R165-01","REQ-44FF266F45B59D9BF562-R193-01","REQ-44FF266F45B59D9BF562-R196-01","REQ-44FF266F45B59D9BF562-R197-01"]
test_ids: ["TEST-44FF266F45B59D9BF562-A2E94225D0","TEST-44FF266F45B59D9BF562-25FC8B2EAD","TEST-44FF266F45B59D9BF562-D7459C4D65","TEST-44FF266F45B59D9BF562-R153-01","TEST-44FF266F45B59D9BF562-R153-02","TEST-44FF266F45B59D9BF562-R165-01","TEST-44FF266F45B59D9BF562-R193-01","TEST-44FF266F45B59D9BF562-R196-01","TEST-44FF266F45B59D9BF562-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "98c71bb446ed92c0c12b45fdcbabc7b80abcd52b4097efcb5cb1a5e3db5129b6"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e24d9d90af7223bf7af50a6a7d3a726b72c709d14fdfef526b702a7d69d084d4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-44FF266F45B59D9BF562-813FFB0E44","REQ-44FF266F45B59D9BF562-6D2BA34116"],"dependency":["TEST-44FF266F45B59D9BF562-D7459C4D65"],"verification":["TEST-44FF266F45B59D9BF562-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-44FF266F45B59D9BF562-R153-01","test":"TEST-44FF266F45B59D9BF562-R153-01","status":"NotRun"},{"requirement":"REQ-44FF266F45B59D9BF562-R153-02","test":"TEST-44FF266F45B59D9BF562-R153-02","status":"NotRun"},{"requirement":"REQ-44FF266F45B59D9BF562-R165-01","test":"TEST-44FF266F45B59D9BF562-R165-01","status":"NotRun"},{"requirement":"REQ-44FF266F45B59D9BF562-R193-01","test":"TEST-44FF266F45B59D9BF562-R193-01","status":"NotRun"},{"requirement":"REQ-44FF266F45B59D9BF562-R196-01","test":"TEST-44FF266F45B59D9BF562-R196-01","status":"NotRun"},{"requirement":"REQ-44FF266F45B59D9BF562-R197-01","test":"TEST-44FF266F45B59D9BF562-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Incremental-view eligibility, atomic frontier publication and repair profile"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-VIEW1-delta-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-VIEW1-delta-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/relational/view.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/relational/view.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized baseline snapshot and contiguous committed deltas → published derived result + frontier

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

ExactAt resolves only manifest with requested source incarnation and exact cut plus compatible dependency and authorization proof; applied frontier above requested cut is not equality. Use qualified same-cut base recompute or typed unavailable when exact manifest absent. HistoricalAtOrBefore is separate, not an automatic fallback.

## Model façade, authority and relational binding (R082)

A materialized view revision cites exact dependency cut, definition generation and covered source range, not merely a target watermark. Replaying the same proven source delta does not double-count; a different payload under reused identity fails. If exact cut or coverage is lost, refuse that rewrite or use an independently qualified base query at the original cut.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-010](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-010).

An exact-cut materialized-view rewrite must verify ordered dependency roles and their complete covered cut set, including any table for which the output is currently empty. After restart, a durable view at cut 8 cannot serve cut 7 or 9 by comparing monotone watermark alone. The initial optional exact-cut path is read-side only and falls back only to an admissible original-cut reference read.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenDerivedRelation takes immutable view descriptor, scoped source provenance and requested cut, validates qualifier and exactness before returning model shape or verified derived result reference. A materialized value with older cut cannot be relabeled current because row contents appear identical. Fixture stale exact materialization yields eligible same-cut recomputation, wait or typed refusal; never implicit writes to view sources.

## Paired interface R091 · G12

[Integration rule G12](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g12) · [Counterpart](../../../../crates/samueldb-model/src/relational/mod.contract.md).

G12 → crates/samueldb-model/src/relational/mod.contract.md. QualifyDerivedView(viewDescriptor,exactSourceCut,retainedCoverage,generation,scope) exposes typed derived read token only when declared metadata and coverage satisfy requested freshness/cut. Shape equality alone is insufficient to grant a base table or exact-current claim; unqualified views may expose metadata only where authorized.

## Implementation acceptance R096-MODEL-11

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Qualified exact view fixture ready at source cut 21 yields its verified rows for request cut 21 under current policy. Request exact cut 22 after unrelated-looking new event: same cached output bytes do not qualify; exact base recomputation at cut 22, bounded wait or refusal only. Revocation before release invalidates even matching old-cut render, no stale output or published derivation update.

## End-to-end schedule R102-N04-2

[Implementation schedule N04](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n04) · [Step 1](../../../../crates/samueldb-model/src/timeseries/mod.contract.md#end-to-end-schedule-r102-n04-1) · [Step 3](../../../../crates/samueldb-model/src/relational/mod.contract.md#end-to-end-schedule-r102-n04-3). Documentary acceptance only; not executed.

N04 role 2/3 · A separately qualified derived-view adapter stages one typed relational result row derived from N04's exact bucket summary and records the typed source/coverage cut C. Check derived interval, order, type and latest authorization; missing source evidence, nonadmitted cross-model view, or C+1 freshness request must not publish or re-label the cached row. No independent write authority derives from SUM 7.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R102-N04 bind actual source cut C and verified exact typed aggregate row SUM 7 from two authorized Integer samples 2 and 5. Independently recompute with complete source scope, then request exact C+1 or drop required source coverage. A stale or incomplete value cannot be marked current even if bytes equal 7; require authorized independent recompute/wait/refusal and show no derived write authority from read success.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume immutable derived descriptor, exact source coverage/cut and applicable versioned logic through the owning source/transaction evidence. Check requested freshness and current authorization before handing a result reference to the consumer; logical model does not perform direct materialization storage or cross-model promotion. Stale derivation or missing cut proof requires separately qualified exact fallback/wait or refusal, not result relabeling or writer access.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A Ready view at the exact covered authorized cut can serve that cut; stale, Dirty or missing-delta basis cannot become exact current because stored row bytes match. Leave old immutable view only where authorized, withhold new response and release pending work. Use separately qualified same-cut recompute/wait or explicit refusal, not silent frontier advance or an unqualified fallback consistency class.

## Master clause reconciliation R118 M09-010

[Pinned master clause M09-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L368-L368) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-010). Reviewed-partial; design only, runtime NotRun.

Retain one immutable view revision per proven cut and exact definition/policy generation; duplicate application evidence is keyed to source identity and commit rather than computed values. If a newer dependency definition changes aggregation, an equal resulting row does not qualify the old view for the new generation. Advance coverage and view together through owner publication, and serve earlier exact proof only for its lawful requested cut or use a separately qualified exact recompute.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified exact incremental view: protected source descriptor, exact covered cut and source/provenance policy agreement are prerequisites to published use. Missing delta or stale definition/cut withholds exact-current success; lawful older view remains distinct, with explicit independently qualified base fallback only where allowed. Exit via delta/recompute parity and crash/staleness/revocation controls under [32 incremental exact views](../../../../docs/implementation/32-incremental-exact-views.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use model's allowed interfaces for logical view descriptor and authorized role, with exact input-cut/coverage proof supplied by owning source or materializer through caller. Do not add storage/CDC/query dependency to build a parallel cache watermark. Missing eligible derived cut cannot become exact-current; only a separately qualified same-cut recompute or refusal is available, and a view result cannot grant base authority.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-EXACT-VIEW: qualified view at cut 30 accepts two exact Integer inputs 4 and 8, SUM 12 with verified complete coverage. Independent base oracle still gives 12 after unrelated-looking cut 31 change, but cached cut-30 envelope cannot claim exact 31 without new proof or admitted same-cut recomputation. Record exact cut, authorization, failure/old-view retention and no advance after preterminal cancellation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L31: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L57: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-44FF266F45B59D9BF562-813FFB0E44 | 12 | requirement_group |
| REQ-44FF266F45B59D9BF562-6D2BA34116 | 17 | requirement_group |
| TEST-44FF266F45B59D9BF562-A2E94225D0 | 22 | evidence_group |
| TEST-44FF266F45B59D9BF562-25FC8B2EAD | 65 | evidence_group |
| TEST-44FF266F45B59D9BF562-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R087; L46: OpenDerivedRelation takes immutable view descriptor, scoped source provenance and requested cut, validates qualifier and exactness before returning model shape or verified derived result reference. A materialized value with older cut cannot be relabeled current because row contents appear identical. Fixture stale exact materialization yields eligible same-cut recomputation, wait or typed refusal; never implicit writes to view sources. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Deduplicate batches, apply retractions and exact groups under scope, atomically mark frontier, re-evaluate on gap; existing IDs REQ-44FF266F45B59D9BF562-813FFB0E44, REQ-44FF266F45B59D9BF562-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Use model's allowed interfaces for logical view descriptor and authorized role, with exact input-cut/coverage proof supplied by owning source or materializer through caller. Do not add storage/CDC/query dependency to build a parallel cache watermark. Missing eligible derived cut cannot become exact-current; only a separately qualified same-cut recompute or refusal is available, and a view result cannot grant base authority.; existing IDs TEST-44FF266F45B59D9BF562-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R113; L82: A Ready view at the exact covered authorized cut can serve that cut; stale, Dirty or missing-delta basis cannot become exact current because stored row bytes match. Leave old immutable view only where authorized, withhold new response and release pending work. Use separately qualified same-cut recompute/wait or explicit refusal, not silent frontier advance or an unqualified fallback consistency class. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: V133-EXACT-VIEW: qualified view at cut 30 accepts two exact Integer inputs 4 and 8, SUM 12 with verified complete coverage. Independent base oracle still gives 12 after unrelated-looking cut 31 change, but cached cut-30 envelope cannot claim exact 31 without new proof or admitted same-cut recomputation. Record exact cut, authorization, failure/old-view retention and no advance after preterminal cancellation.; existing IDs TEST-44FF266F45B59D9BF562-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-44FF266F45B59D9BF562-813FFB0E44, REQ-44FF266F45B59D9BF562-6D2BA34116 and existing verification identifiers TEST-44FF266F45B59D9BF562-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Baseline and contiguous committed deltas → verified derived result/frontier. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [32-incremental-exact-views.md](../../../../docs/implementation/32-incremental-exact-views.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [mod.contract.md](mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-44FF266F45B59D9BF562-R153-01.** MUST keep exact result and frontier atomically coherent

**TEST-44FF266F45B59D9BF562-R153-01 (NotRun; verifies REQ-44FF266F45B59D9BF562-R153-01).** At c10 count=5, delta c11 adds one. Crash before activation must expose c10 count 5, never c11 count 5 or c10 count 6. (NotRun).

**REQ-44FF266F45B59D9BF562-R153-02.** MUST refuse current qualification if contiguous delta evidence missing

**TEST-44FF266F45B59D9BF562-R153-02 (NotRun; verifies REQ-44FF266F45B59D9BF562-R153-02).** Baseline c10, c12 delta present, c11 absent; return dirty/resnapshot rather than current c12; independent full query after qualified resnapshot verifies exact result. (NotRun).

### Applicability and remaining decisions

Later exact incremental view. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish baseline and contiguous committed deltas under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [06-catalog-schema-and-constraints.md](../../../../docs/implementation/06-catalog-schema-and-constraints.md).

**REQ-44FF266F45B59D9BF562-R165-01.** Materialized view MUST compare the exact previous derived frontier and apply each complete ordered authoritative effect once, publishing derived data and successor frontier atomically; a valid duplicated or skipped delta cannot advance it.

**TEST-44FF266F45B59D9BF562-R165-01 (NotRun; verifies REQ-44FF266F45B59D9BF562-R165-01).** NotRun: Reapply committed D8 and then deliver D10 without D9; result remains at D8 and freshness is unproved, no duplicate rows or count advancement.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Bind each staged derived revision to complete baseline and next contiguous delta frontier. Do not publish derived rows before joint row/frontier decision; missing delta cannot be repaired by treating it as empty. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-44FF266F45B59D9BF562-R193-01.** Bind each staged derived revision to complete baseline and next contiguous delta frontier; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-44FF266F45B59D9BF562-R193-01 (NotRun; verifies REQ-44FF266F45B59D9BF562-R193-01).** Apply deltas at 8 and 10 but not 9; retain old visible state marked non-current rather than publish frontier 10.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Incremental-view eligibility, atomic frontier publication and repair profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-VIEW1-delta-fixture: Validate immutable supplied baseline descriptor/aggregate and contiguous exact proposed frontier, retain prior original view and stage exact replacement only. No authority to publish current report or mark commit.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [32-incremental-exact-views.md](../../../../docs/implementation/32-incremental-exact-views.md) · [Cargo.toml.contract.md](../../../samueldb-query/Cargo.toml.contract.md) · [incremental_view.contract.md](../../../samueldb-query/src/execution/incremental_view.contract.md).

**REQ-44FF266F45B59D9BF562-R196-01.** This relational/view role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-44FF266F45B59D9BF562-R196-01 (NotRun; verifies REQ-44FF266F45B59D9BF562-R196-01).** New synthetic F9 proposal and prior F8 baseline distinct; failed/gapped delta leaves old baseline marked unchanged, never Ready@F9 authority. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-VIEW1-delta-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/relational/view.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-VIEW1-delta-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-44FF266F45B59D9BF562-R197-01.** Preserve exact approved role crates/samueldb-model/src/relational/view.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-44FF266F45B59D9BF562-R197-01 (NotRun; verifies REQ-44FF266F45B59D9BF562-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/relational/view.contract.md membership and scope QUERY-VIEW1-delta-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — exact selected native implementation handoff

Validate exact original descriptor scope, version, Integer aggregate and same owner custody. Successor is checked frontier +1 only. Return independently charged replacement; no Query delta calculation, receipt, state mutation or authoritative current report.

**REQ-R237-CRATES-SAMUELDB-MODEL-SRC-RELATIONAL-VIEW-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-CRATES-SAMUELDB-MODEL-SRC-RELATIONAL-VIEW-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
