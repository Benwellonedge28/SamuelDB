---
document_id: "SDB-DOC-439F30F4B0C59E0CD9B0"
title: "P079: scope-safe optimizer explanation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/262-p079-explainable-optimizer"
contract_level: 3
design_path: "docs/implementation/262-p079-explainable-optimizer.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-439F30F4B0C59E0CD9B0-R166-01","REQ-439F30F4B0C59E0CD9B0-R196-01"]
test_ids: ["TEST-439F30F4B0C59E0CD9B0-R166-01","TEST-439F30F4B0C59E0CD9B0-R196-01"]
referenced_requirement_ids: ["F52","F74","P079"]
prior_document_sha256: "e500e1a140a0437a8c9541c5c0a7a13fa24117f5464dc36f674a45744259c69e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fe5e5be824f758398c3193686769b70b6a82f57e947ee8e6ddd795fdfccc0679"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-439F30F4B0C59E0CD9B0-R166-01","test":"TEST-439F30F4B0C59E0CD9B0-R166-01","status":"NotRun"},{"requirement":"REQ-439F30F4B0C59E0CD9B0-R196-01","test":"TEST-439F30F4B0C59E0CD9B0-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# P079: scope-safe optimizer explanation

**F52/F74 candidate.** ExplainRequest binds authorized typed statement, session/tenant, schema/stats/policy epochs, requested explanation mode and disclosure budget. Plan is compile-only. AnalyzeRead requires separate qualified effect-free read capability and budget on a pinned snapshot; refuse write, locking read, external side effect or volatile operator before execution. No meaningful timing guarantee inferred.

Return versioned operator tree, eligible/rejected alternatives with typed reason class, estimated cost units, stats freshness and adaptive generation, sanitized to current policy. Explain mandatory policy barrier presence, not protected predicate source, literal, hidden table/column name, per-tenant stats or unseen counts unless independently entitled. Use stable structural traversal and tie break; actual measured metrics flagged observational and scoped. Truncation explicit, never mark incomplete tree as full. Revalidate permission at release, invalidated stats/epoch produce typed stale/refusal rather than bogus estimate.

Fixtures: absent/unqualified index gets redacted ineligible class; policy revoke before result blocks explain detail; AnalyzeRead of mutation refuses; plan-only has zero execution or effects; stale estimates labelled. Sensitive workload counters require independent isolation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: P079: scope-safe optimizer explanation | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L3: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L3: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L5: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [322-r048-query-index-contract.md](322-r048-query-index-contract.md) · [399-r059-advisory-index-contract.md](399-r059-advisory-index-contract.md).

**REQ-439F30F4B0C59E0CD9B0-R166-01.** Explain MUST distinguish nonselected advisory eligibility from actual physical operator execution, redacting only after current authorization and preserving separate Analyze admission; proof cannot imply provider open, observed cost, or changed plan.

**TEST-439F30F4B0C59E0CD9B0-R166-01 (NotRun; verifies REQ-439F30F4B0C59E0CD9B0-R166-01).** NotRun: A proof-only descriptor qualifies hypothetically alongside a reference scan; Explain reports no executed index/cost and later authorization loss reveals no details.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 196 — Candidate design closure

QUERY-OPT1-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Positive deterministic compile-only reference over a complete inert supplied fixture of two or more physical alternative descriptors and plan annotations. Same explicit plan identity/scope profile, exactness, order, multiplicity, type, policy-use and coverage roles; no actual physical operation or optimizer activation. Statistics uses exact counts from complete supplied authorized synthetic row list (distinct occurrence identity), record source fixture ID/descriptor epoch and cohort units; estimate vs observation separate, stale/missing cohort cannot compare. Cost subcell accepts supplied nonnegative exact Integer abstract work-unit estimates under same declared cost model/version/cohort (not actual latency, measured cost or currency); reject negative/unknown/incomparable cost. Eligibility requires all required plan semantic and policy roles independently match; never promote approximate mode or unqualified provider. Rules narrowly prove removing a direct literal TRUE conjunct from bound scalar exact predicate only after all operand-field-use authorizations are already complete and retained, left-first evaluation error semantics preserved (TRUE total/no effects, no hidden short circuit); retain original unchanged if proof unavailable. No broader rewrite or provider pushdown. Plan selection considers only eligible comparable estimates, choose minimum exact work units, ties by admitted stable canonical alternative ID comparator, qualified reference fallback only if named eligible and unknown costs prevent valid comparison; no arbitrary measured latency or installation. Explain compile-only traverses supplied selected immutable tree in deterministic preorder, mark estimate vs observation, retain only safe operator/reason/cost labels explicitly projected by supplied fixture disclosure map; protected predicates/fields/counts excluded, no truncated output marked complete. No AnalyzeRead, live statistics, adaptive generation, policy call, execution or public plan authority. Stage complete bounded explanation, no sensitive details in errors; typed refusal on unknown or incomplete safe description.

Select separate default-off query-opt1-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles optimizer/statistics.rs, optimizer/cost.rs, optimizer/rules.rs, optimizer/plan_selection.rs, optimizer/mod.rs, explain.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [statistics.contract.md](../../crates/samueldb-query/src/optimizer/statistics.contract.md) · [cost.contract.md](../../crates/samueldb-query/src/optimizer/cost.contract.md) · [rules.contract.md](../../crates/samueldb-query/src/optimizer/rules.contract.md) · [plan_selection.contract.md](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/optimizer/mod.contract.md) · [explain.contract.md](../../crates/samueldb-query/src/explain.contract.md).

**REQ-439F30F4B0C59E0CD9B0-R196-01.** The selected QUERY-OPT1-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-439F30F4B0C59E0CD9B0-R196-01 (NotRun; verifies REQ-439F30F4B0C59E0CD9B0-R196-01).** Fixture candidates refA cost100 exact qualified, alternative B cost20 approximate ineligible, C cost30 exact qualified, D cost30 exact qualified larger canonical ID. Select C; mixed cohort C reveals unknown and chooses only admitted reference A. Authorized AND TRUE rewrite parity across TRUE/FALSE/UNKNOWN, explicit field permission unchanged. Explain includes chosen safe reason, no denied field name or hidden sample count. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
