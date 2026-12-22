---
document_id: "SDB-DOC-066041B3BCC265AA4B2D"
title: "SDL-T1 historical snapshot binding and read isolation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/117-sdl-t1-authorized-snapshot-binding"
contract_level: 3
design_path: "docs/implementation/117-sdl-t1-authorized-snapshot-binding.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-066041B3BCC265AA4B2D-R166-01","REQ-066041B3BCC265AA4B2D-R197-01"]
test_ids: ["TEST-066041B3BCC265AA4B2D-R166-01","TEST-066041B3BCC265AA4B2D-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "3b6ecad2d4e228cef7f1072b45a1a5b3a54ffdd7e8fccf59710cee56d729fe29"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b3d88c0568dae743a98d7135d43d2dc8c1ac67c06fdc428cfea8a4a84e5933fd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-066041B3BCC265AA4B2D-R166-01","test":"TEST-066041B3BCC265AA4B2D-R166-01","status":"NotRun"},{"requirement":"REQ-066041B3BCC265AA4B2D-R197-01","test":"TEST-066041B3BCC265AA4B2D-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun."}
---

# SDL-T1 historical snapshot binding and read isolation

The [SDL-T1 frontend](116-sdl-t1-historical-query-profile.md) parses a selector, not a store address or authenticated recovery reference. The engine binds the query through an injected typed read-only view. The [B1/H1 resolver](95-d1c-h1-exact-target-restore.md) alone verifies cutoff and completeness; query and frontend do not open, verify or promote archives independently.

## End-to-end admission

1. Host supplies an authorized immutable history-source handle under an active current principal, resource grant and trust scope. Trust comes through independent expected B1/H1 digest and authorized source binding. Do not reveal presence of the history, its cutoff or collection to a caller without access. Select exactly one validated base/extent or refuse; a digest assertion in the query is not a trust decision.
2. Resolve the selector against the approved snapshotted archive. Verify required structural, semantic, policy and cutoff evidence in an isolated read-only state. Pin effective StoreID, accepted history/lineage, exact coverage, source catalogue epoch and old policy evidence; current policy is supplied by the authorized principal outside the archive. Historical policy is context, never a grant. The hosted view must not restart itself against a live store or a different archive on unexpected EOF.
3. Bind table and field names against the **historical** catalog snapshot paired with the chosen data cut. Bind types/comparators as of that snapshot. Check current access on the resolved immutable object and field identities, including projections, predicate-use and implicit ordering. Two different objects that happen to reuse a name must not be joined by that name. Unknown/unmappable rights for historical IDs fail closed. If resource does not exist at cutoff, outward absence vs denial stays nondisclosing as in the live binder.
4. Execute the existing SDL-0 typed single-relation reads on the pinned historical view and buffer only a budgeted complete result. Stable primary-key order and typed exact comparisons still hold. Query-owned resources and pins release on refusal/cancellation. Check current authority/epoch again at publication; a concurrent revocation before publication cannot leak buffered data. If current-policy enforcement with linearized publication cannot be proved, the profile remains disabled for that configuration.
5. Return exact typed rows and scoped evidence (language/profile, effective selected data frontier and catalogue version; exact authorized coverage reference). A terminal cut and a commit cut may produce identical rows with different receipt coverage. SDL SELECT does not list transaction outcomes or expose later record existence. Only an independently authorized receipt-lookup operation may consult recorded outcomes within that chosen view. No later outcome from the full extent becomes visible by running an earlier query.

## Fail-closed distinctions

| Situation | Result |
|---|---|
| Role denied or history existence sensitive | Non-disclosing Denied, no target/descriptor/position disclosure |
| Cut outside the verified extent | TargetNotCovered, never a nearest-available or live result |
| Untrusted/stale extent or unsupported cursor edition | UnverifiedHistory / UnsupportedCapability before ordinary reads |
| View opens but stored typed data differs from required schema | Treat as history corruption/unavailable, never as a null or default |
| Budget/cancellation during verification/query | No successful partial result, no source mutation, no hidden fallback |

Reuse authoritative [backup target selection](../../crates/samueldb-backup/src/point_in_time.contract.md), [query validation](../../crates/samueldb-query/src/validation.contract.md), [MVCC snapshot identity](../../crates/samueldb-mvcc/src/snapshot.contract.md) and current [authorization](../../crates/samueldb-security/src/authorization.contract.md). Planned query history adapter uses an injected sealed view interface; query acquires no dependency on backup implementation or disk formats.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Dependencies | L23: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L23: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L1: SDL-T1 historical snapshot binding and read isolation | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L10: literal candidate | Review context |
| Recovery | L3: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L8: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L7: literal candidate | Review context |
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

Controlling design references: [116-sdl-t1-historical-query-profile.md](116-sdl-t1-historical-query-profile.md) · [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md).

**REQ-066041B3BCC265AA4B2D-R166-01.** SDL-T1 binder MUST retain only its explicitly admitted BASE/COMMIT/TERMINAL syntax and never infer an AllocationThrough mapping from archive capability discovery, physical ordinal or equal F/E.

**TEST-066041B3BCC265AA4B2D-R166-01 (NotRun; verifies REQ-066041B3BCC265AA4B2D-R166-01).** NotRun: Host supplies a verified H1-ID1 reserve cursor as TERMINAL; bind refuses type mismatch, and no reserve existence is inferred from absent results.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 197 — Candidate design closure

QUERY-T1-base-fixture: This narrow positive role is a real deterministic private typed operation on an admitted complete synthetic fixture; not mocked EnginePort, actual network, history archive, live source, provider proof, policy grant, clock, receipt or publicly authorized database result. Fixture authority freezes expected identity/type/use context independently of arrived material. Hold original input immutable until complete semantic result or refusal; use original admitted Resource-owned grant, RetainedTicket and ChargedBuffer for exact logical backing, checked host conversions only after extent admission, measured fallible allocation, prepay output/copy/scratch and exact comparison/numeric limb work. No implicit fallback, partial success, provider activation, I/O or secret disclosure. Candidate/result remains fixture-owned and local. Actual implementation, selected build graph and runtime NotRun; live authority independently held.

Positive exact BASE-only historical typed fixture selection and evaluation. Prior archive-id1/B1/H1 is structural and exact cutoff coverage design, not this typed view or actual archived source authority. Do not construct HistorySource, invent B1 digest, terminal cursor, verified transaction/recovery receipt or use live catalog/provider. Independently supplied finite fixture history inventory contains exactly one named expected BASE identity and cut metadata (fixture source/incarnation, original data frontier/catalog epoch, descriptor and typed complete expected ordered primary key inventory); original immutable typed base material separately supplied, plus optional later fixture revisions for negative controls, each tied to its exact own source/cut/catalog descriptor. Selection explicitly BASE only (typed selector or pre-parsed neutral equivalent; no language runtime edge), compare expected immutable base ID/source/incarnation/frontier/catalog and paired row extent/descriptor before any field binding. No nearest/latest fallback or implicit read of another revision. Use exact historical catalog descriptor (not current/later) to resolve one Relation and explicit unique scalar projection, optional direct typed same-domain equality predicate, implicit typed Integer primary-key order; bind all synthetic field-use permissions against original immutable object/field identity, including order/filter before zero-row consideration. Current fixture authorization input separate from historical metadata, old historical grant never a current permission. Unknown/unmappable original historical ID refuses. Scope narrow no COMMIT/TERMINAL/timestamp/replay or cursor; no LIMIT/order syntax altered. Validate complete selected base rows exact ascending unique typed primary keys against independently expected inventory, required field type/nullability and immutable descriptor; source extent mismatch not ordinary absence. Evaluate exact predicate, Null→UNKNOWN, only TRUE passes; project allowed fields and preserve exact original typed results, produce fully staged fixture result with exact chosen BASE cut and original catalog epoch only. No public history/source/cut claim beyond synthetic supplied inventory. Real approved B1/H1 typed HistorySource port, verified immutable archive lineage/digest/cut mapping, lease/pin/current authorization release must be separately qualified to execute actual historical query.

Default-off query-t1-base-fixture selector uses exact existing 146 normal-library paths from owner-approved QUERY-REPRO1-semantic-fixture excluding only reproducibility.rs and selects only additional Query execution/historical.rs. Query direct normal edges unchanged catalog/types/numeric/model/transaction/security/resource/error; same inherited G1-V normal source closure, no optional neutral/parser, distributed/client/backup implementation edge, storage-memory/provider, executable host, testkit or new external/build/dev dependency. Shared exact Q0 reference source roles available internally but live Query/Transaction/EnginePort route not invoked. Existing Model/Types/Resource owner types unchanged. Exact selected source roles in scope inventory; no actual selected build claim.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [historical.contract.md](../../crates/samueldb-query/src/execution/historical.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [116-sdl-t1-historical-query-profile.md](116-sdl-t1-historical-query-profile.md) · [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [point_in_time.contract.md](../../crates/samueldb-backup/src/point_in_time.contract.md).

**REQ-066041B3BCC265AA4B2D-R197-01.** The QUERY-T1-base-fixture private role MUST implement the positive exact typed algorithm and demonstrate complete scoped fixture evidence without claiming a live provider or broader authority.

**TEST-066041B3BCC265AA4B2D-R197-01 (NotRun; verifies REQ-066041B3BCC265AA4B2D-R197-01).** Independent fixture expects BASE b1 at cut2 catalog epoch3 with relation original ID R1 name items and keys1,2 old values 10,20. Later snapshot cut5 reuses items name with different R2 or value99. BASE b1 selects exactly R1/10,20 (predicate value=20 yields 20), never 99; selected record carries cut2 epoch3. Base descriptor/cut mismatch, later R2 binding, expected key missing, denied historical-ID mapping or selector COMMIT/TERMINAL refuses, no nearest/latest fallback. Governing acceptance checks all semantic/custody negative controls; actual runtime NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
