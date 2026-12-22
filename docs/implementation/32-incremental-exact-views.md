---
document_id: "SDB-DOC-4FE6BD3616D894AAC1B3"
title: "Incremental exact reports and live views"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/32-incremental-exact-views"
contract_level: 3
design_path: "docs/implementation/32-incremental-exact-views.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4FE6BD3616D894AAC1B3-R196-01"]
test_ids: ["TEST-4FE6BD3616D894AAC1B3-R196-01"]
referenced_requirement_ids: ["F69"]
prior_document_sha256: "4eecfeed298225697425b3e594180717ad5b5e4ac262e3694d111c85254fc9de"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ea06daccbde2ff8fb5027870709823200fc1cc31f5725cab9c7105b280fd9128"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-4FE6BD3616D894AAC1B3-R196-01","test":"TEST-4FE6BD3616D894AAC1B3-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-VIEW1-delta-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# Incremental exact reports and live views

**Revision 055:** [Scoped design refinement](372-r055-data-interchange-contract.md); applies only to the named candidate profiles.
**Feature F69. Gate G6.** Build on [query and indexes](07-query-runtime-and-indexes.md), [change feeds](13-sync-cdc-and-ingestion.md) and [measurement contexts](31-temporal-and-measurement-contexts.md). Result materialization is a derived optimization, never authoritative data or human-facing proof of current values.

## Interface and change semantics
CreateDerivedView(signed or authorized typed plan, source capabilities, retention, freshness class) → ViewDescriptor. Descriptor holds base schema/query fingerprints, operators and exactness/comparator contexts, policy scope/epoch, source snapshot and applied frontier, freshness/catch-up/rebuild state and derivation version. Use at-least-once change batches from committed sources only, with durable dedupe by source incarnation, commit ordinal and change identity. A staged update exposes old-row retraction and new-row insertion together under source transaction semantics. For relational incremental v1 carry signed multiplicities; initial snapshot baseline is full validated refresh at known S. For a two-way join, a commit changing both sides must include ΔL⋈R_old + L_old⋈ΔR + ΔL⋈ΔR (or an equivalent sequential staged update) with signed multiplicities; self-joins match qualified semantics or fall back to full recompute. Join/group deltas apply at next verified contiguous frontier and publish new view plus frontier atomically; drop duplicates, detect gaps and require resnapshot. No unseen-source changes until proven authorized. Never use floating approximation for exact SUM, averaging context or reconciliation. Averages are exact sum/count or explicit rounded presentation.

State transition Ready@S → CatchingUp → Ready@frontier or Dirty/ResnapshotRequired/Quarantined. For one authoritative commit domain, publish exactly one frontier. Cross-source/federated views have only individually labeled frontiers, not a global authoritative snapshot, and need separately qualified semantics. If a query requests exact current view and frontier not reached, wait within budget, use policy-authorized recomputation over base at same snapshot, or fail staleness. Plan or schema changes invalidate materialization unless an explicit transition is verified. New policies may block serving prior derivations until rebuild; never let former permission surface in cache. Old view retains qualified historical frontier while pinned and policy allows, otherwise deny. Display stale/current/partial labels and origin per exported report/receipt.

COUNT, SUM and grouped min/max approved after exact change semantics checked; maintaining MIN/MAX requires retained multiset/count or rebuild on deleting current extreme. For non-invertible ops, do not silently pretend to retract: mark dirty and switch to exact recompute. Time-window mode after bounded late-event policy supports update/retraction markers for already completed windows. Statistical/DP outputs are not exact materialized reports and controlled elsewhere. Prior art: [Differential Dataflow](https://www.microsoft.com/en-us/research/publication/differential-dataflow/) informs incremental computation; this contract doesn't claim its algorithms/implementation.

**Acceptance A-69:** differential compare all frontiers against full exact query on insert, update, duplicate, delete, retraction of minimum and overlapping join. Inject crash between applying delta and frontier update, detect missing source commit, revoke field access, and explicitly reject falsely current report when allowed policy context changed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L4: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L4: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: Incremental exact reports and live views | Review section |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L13: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L7–16, Interface and change semantics; L8: CreateDerivedView(signed or authorized typed plan, source capabilities, retention, freshness class) → ViewDescriptor. Descriptor holds base schema/query fingerprints, operators and exactness/comparator contexts, policy scope/epoch, source snapshot and applied frontier, freshness/catch-up/rebuild state and derivation version. Use at-least-once change batches from committed sources only, with durable dedupe by source incarnation, commit ordinal and change identity. A staged update exposes old-row  […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

QUERY-VIEW1-delta-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Pure one-source Integer aggregate view transition from fully supplied exact synthetic baseline at frontier F and one contiguous successor stage F+1 with complete distinct per-key original-before/final-after images. Narrow no-group global COUNT_ROWS, COUNT_VALUES(Integer nullable), SUM(Integer) exact, no join/min/max/window. Input baseline includes complete admitted source fixture plus independent aggregate expectation; recompute from source before accepting stored state (COUNT exact; non-null count, sum accumulator canonical zero and seen count); if mismatch reject not choose one. For each admitted delta verify exact unique key and before-image equality with original source (Absent sentinel distinct, Null field explicit), retractions decrement count and nonnull count/sum then additions increment. Coalesced before/after images one per key, exact arithmetic and nonnegative counts; if non-null count zero result SUM typed Null; nonnull exact sum zero remains zero. Stage private new immutable aggregate + frontier candidate, no mutation of original baseline, no public frontier/promotion/receipt. Complete successor only, gap or duplicate/mismatched before-stage refuse; earlier duplicate not reapplied; no durable dedupe or actual committed evidence from fixture. Verify independently by full recompute over supplied constructed after fixture before returning stage; resource/cancel fails without new stage.

Select separate default-off query-view1-delta-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/incremental_view.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [incremental_view.contract.md](../../crates/samueldb-query/src/execution/incremental_view.contract.md) · [view.contract.md](../../crates/samueldb-model/src/relational/view.contract.md).

**REQ-4FE6BD3616D894AAC1B3-R196-01.** The selected QUERY-VIEW1-delta-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-4FE6BD3616D894AAC1B3-R196-01 (NotRun; verifies REQ-4FE6BD3616D894AAC1B3-R196-01).** Baseline rows A=2,B=Null at F8 => count2,nonnull1,sum2. F9 before A2→A−2, delete BNull, insert C2 => count2,nonnull2,sum0 (not Null). F10 absent F9 refuses. Failed delta leaves original F8 unchanged. Wrong before or duplicate key refuses. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-VIEW1-delta-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
