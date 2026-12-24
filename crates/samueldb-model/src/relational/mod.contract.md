---
document_id: "SDB-DOC-FF277379915F6B19599A"
title: "Rust contract: crates/samueldb-model/src/relational/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 158
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/relational/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/relational/mod.contract.md"
implementation_path: "crates/samueldb-model/src/relational/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FF277379915F6B19599A-813FFB0E44","REQ-FF277379915F6B19599A-6D2BA34116","REQ-FF277379915F6B19599A-R153-01","REQ-FF277379915F6B19599A-R153-02"]
test_ids: ["TEST-FF277379915F6B19599A-A2E94225D0","TEST-FF277379915F6B19599A-55116AEEF9","TEST-FF277379915F6B19599A-83E15902D6","TEST-FF277379915F6B19599A-R153-01","TEST-FF277379915F6B19599A-R153-02"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "49d01d1b66aa6c58e8570a25013029b7b200c30605cc03201a3dafe0869543b1"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d444009785f4f20229607eca8010139ddd376bbf3ef344bdaa55f8ec72829e05"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FF277379915F6B19599A-813FFB0E44","REQ-FF277379915F6B19599A-6D2BA34116"],"dependency":["TEST-FF277379915F6B19599A-83E15902D6"],"verification":["TEST-FF277379915F6B19599A-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-FF277379915F6B19599A-R153-01","test":"TEST-FF277379915F6B19599A-R153-01","status":"NotRun"},{"requirement":"REQ-FF277379915F6B19599A-R153-02","test":"TEST-FF277379915F6B19599A-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/relational/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/relational/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (column, constraint, row, table, view), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Provide qualified column descriptors and staged row/table effects via separate doorways; view results are read-only unless a separately registered mutation rule proves the contract. Identical row and view projection names never authorize writing back to sources, and a public façade must not expose a bypass for commit-time validation.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitRelationalModel takes named profile, request class and bound base/view object kind with scope. Return appropriate typed façade without executing source syntax or granting writes. Fixture a readable view with base-table-appearing metadata cannot acquire a D1C writer handle, and a graph carrier cannot be silently interpreted as a relation from matching field names.

## Paired interface R091 · G12

[Integration rule G12](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g12) · [Counterpart](../../../../crates/samueldb-model/src/relational/view.contract.md).

G12 ← crates/samueldb-model/src/relational/view.contract.md. RouteDerivedRead(boundViewToken,profile,operation) checks exact read class and current scope before returning result; it cannot route a derived token as a mutation or serve stale materialization as exact current. Fixture prior view bytes may coincidentally equal current rows, but without current-cut evidence choose only authorized exact recompute/wait/refuse, never a relabeled success.

## Implementation acceptance R097-MODEL-10

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Qualified D1C base relation B and exact materialized view V can expose same declared Integer field. Read B through its authorized read operation, but a Put addressed through V's read/derived handle refuses before acquiring writer or staging. Profile dispatch cannot infer base-table equivalence from shape; preserve both descriptors and clear private request only.

## End-to-end schedule R102-N04-3

[Implementation schedule N04](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n04) · [Step 1](../../../../crates/samueldb-model/src/timeseries/mod.contract.md#end-to-end-schedule-r102-n04-1) · [Step 2](../../../../crates/samueldb-model/src/relational/view.contract.md#end-to-end-schedule-r102-n04-2). Documentary acceptance only; not executed.

N04 role 3/3 · Through an explicitly qualified derived relational reader, exact authorized cut C may return the complete one-row projection with value 7; it has neither base-table mutation authority nor global current-state semantics. Cut C+1 requires authorized same-cut recompute/verified update, wait, or refusal. Fault before release: discard full pending result; keep old lawful immutable derived view distinct from new proof.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For separately qualified R102-N04 relational view handoff, independently reduce authorized source samples 2 and 5 to SUM 7, and verify exact read at pinned C yields that one derived row under scoped authorization. Request C+1 with no new proof or attempt base mutation from the derived handle; no relabeled freshness, writer acquired or any partial projection on refusal. Derived value parity alone cannot attest mutation rights.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Select qualified base-relation read/write or separately scoped derived read using exact model kind and caller's authorized operation. Route typed row/column evidence to the named logical owner and leave writer opening/terminal ownership to transaction. A view with identical shape does not admit base mutation; unsupported profile or stale binding refuses before provider/storage work and cannot route through a broader façade alias.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An admitted base relation may bind its exact operation while a same-shaped derived view only exposes its authorized read role. Unsupported write route or missing writer authority refuses before storage mutation/stage; do not use a base façade as fallback. Clear pending projection/grants only, leaving committed source/view intact; retry through separately qualified base write or fresh lawful read as appropriate.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/32-incremental-exact-views.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep authorized derived view routing distinct from base relation even when descriptor columns and row bytes are identical. An exact view token binds requested source cut, query edition and complete applied coverage, and cannot support a Put or re-label an earlier result current. If requested cut proof is absent, only separately qualified recomputation/wait or refusal is eligible; no implicit stale view result.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Independently qualified D1C typed base relation route: current scoped TableID, mode-2 descriptor generation and typed operation/role evidence gate opening. Derived/same-shaped objects and stale handles cannot reach base writer; leave separate view/profile disabled. Exit with synthetic mode-2 base dispatch parity, wrong-kind/scope refusal and exact row/receipt ownership from [70 d1c typed embedded profile](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [73 d1c rows keys and reads](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Model selects admitted base or derived role after receiving authorized descriptor evidence, using only existing model dependencies. Retain effect ownership at caller/transaction and execution at its owning route, without direct model→query/store/codec dependencies. A readable view cannot issue a base-table write or choose storage fallback by shape; absent role/cut qualification refuses before dispatch.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-READ-CLASS: qualified D1C base row can be read under owner-issued read scope; same-shaped derived view handle cannot authorize base-table Put or DDL, even if its comparator and values match. Independent object-kind/operation matrix, observed no writer stage on wrong-role path and exact positive row identity retained, with no durable outcome inferred from dispatch.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FF277379915F6B19599A-813FFB0E44 | 12 | requirement_group |
| REQ-FF277379915F6B19599A-6D2BA34116 | 17 | requirement_group |
| TEST-FF277379915F6B19599A-A2E94225D0 | 22 | evidence_group |
| TEST-FF277379915F6B19599A-55116AEEF9 | 55 | evidence_group |
| TEST-FF277379915F6B19599A-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: AdmitRelationalModel takes named profile, request class and bound base/view object kind with scope. Return appropriate typed façade without executing source syntax or granting writes. Fixture a readable view with base-table-appearing metadata cannot acquire a D1C writer handle, and a graph carrier cannot be silently interpreted as a relation from matching field names. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (column, constraint, row, table, view), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-FF277379915F6B19599A-813FFB0E44, REQ-FF277379915F6B19599A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Model selects admitted base or derived role after receiving authorized descriptor evidence, using only existing model dependencies. Retain effect ownership at caller/transaction and execution at its owning route, without direct model→query/store/codec dependencies. A readable view cannot issue a base-table write or choose storage fallback by shape; absent role/cut qualification refuses before dispatch.; existing IDs TEST-FF277379915F6B19599A-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: An admitted base relation may bind its exact operation while a same-shaped derived view only exposes its authorized read role. Unsupported write route or missing writer authority refuses before storage mutation/stage; do not use a base façade as fallback. Clear pending projection/grants only, leaving committed source/view intact; retry through separately qualified base write or fresh lawful read as appropriate. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: V134-READ-CLASS: qualified D1C base row can be read under owner-issued read scope; same-shaped derived view handle cannot authorize base-table Put or DDL, even if its comparator and values match. Independent object-kind/operation matrix, observed no writer stage on wrong-role path and exact positive row identity retained, with no durable outcome inferred from dispatch.; existing IDs TEST-FF277379915F6B19599A-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FF277379915F6B19599A-813FFB0E44, REQ-FF277379915F6B19599A-6D2BA34116 and existing verification identifiers TEST-FF277379915F6B19599A-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Model relation façade selecting base read/intent roles and pinned descriptor. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [70-d1c-typed-embedded-profile.md](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [32-incremental-exact-views.md](../../../../docs/implementation/32-incremental-exact-views.md).

### Normative behaviour and paired acceptance

**REQ-FF277379915F6B19599A-R153-01.** MUST prevent derived relation proof from qualifying base writer

**TEST-FF277379915F6B19599A-R153-01 (NotRun; verifies REQ-FF277379915F6B19599A-R153-01).** A view V has same shape as base table T; presenting V handle for T write refuses before staging. (NotRun).

**REQ-FF277379915F6B19599A-R153-02.** MUST not dispatch stale table handles under new comparator automatically

**TEST-FF277379915F6B19599A-R153-02 (NotRun; verifies REQ-FF277379915F6B19599A-R153-02).** Table T e4 handle, e5 comparator changes; e4 authorized read stays e4 if eligible, fresh e5 operation requires new binding. (NotRun).

### Applicability and remaining decisions

Independently qualified D1C table route. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish model relation façade selecting base read/intent roles and pinned descriptor under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### Explicit first G1-V base relation route
The included first-profile facade routes only the admitted catalog-published base Relation role and typed logical point/scan/Put/Delete intents; CreateRelation is the single private staged catalog operation through its owner. Pinned object kind, descriptor, single nonnullable admitted primary and complete row fields are validated before forwarding to the qualified caller. No derived view, wider/composite primary key, ALTER, secondary-index execution or SQL path is qualified by this module import or by matching-shaped descriptors. No direct provider call or independent commit. R153 derived-view and changed-comparator controls remain valid later-profile negatives, while table/row R156/R157 and LV2/LV3 verify the first base relation branch.

Controlling design references: [table.contract.md](table.contract.md) · [row.contract.md](row.contract.md) · [model.contract.md](../model.contract.md) · [object.contract.md](../../../samueldb-catalog/src/object.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 237 — exact selected native implementation handoff

Expose owner-local inert view baseline/successor fixture only under query-view1-delta-fixture.

**REQ-R237-CRATES-SAMUELDB-MODEL-SRC-RELATIONAL-MOD-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-CRATES-SAMUELDB-MODEL-SRC-RELATIONAL-MOD-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
