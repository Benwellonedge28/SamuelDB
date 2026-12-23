---
document_id: "SDB-DOC-F02D51EB99ED50E403C5"
title: "Rust contract: crates/samueldb-query/src/profile.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-query/src/profile.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/profile.contract.md"
implementation_path: "crates/samueldb-query/src/profile.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F02D51EB99ED50E403C5-813FFB0E44","REQ-F02D51EB99ED50E403C5-6D2BA34116","REQ-F02D51EB99ED50E403C5-R153-01","REQ-F02D51EB99ED50E403C5-R153-02","REQ-F02D51EB99ED50E403C5-R164-01","REQ-F02D51EB99ED50E403C5-R168-01","REQ-F02D51EB99ED50E403C5-R169-01","REQ-F02D51EB99ED50E403C5-R170-01","REQ-F02D51EB99ED50E403C5-R171-01","REQ-F02D51EB99ED50E403C5-R172-01","REQ-F02D51EB99ED50E403C5-R187-01","REQ-F02D51EB99ED50E403C5-R192-01","REQ-F02D51EB99ED50E403C5-R194-01","REQ-F02D51EB99ED50E403C5-R215-01","REQ-F02D51EB99ED50E403C5-R216-01","REQ-F02D51EB99ED50E403C5-R219-01","REQ-F02D51EB99ED50E403C5-R220-01","REQ-F02D51EB99ED50E403C5-R220-02","REQ-F02D51EB99ED50E403C5-R221-01"]
test_ids: ["TEST-F02D51EB99ED50E403C5-A2E94225D0","TEST-F02D51EB99ED50E403C5-E56B962EE5","TEST-F02D51EB99ED50E403C5-F6E841C861","TEST-F02D51EB99ED50E403C5-R153-01","TEST-F02D51EB99ED50E403C5-R153-02","TEST-F02D51EB99ED50E403C5-R164-01","TEST-F02D51EB99ED50E403C5-R168-01","TEST-F02D51EB99ED50E403C5-R169-01","TEST-F02D51EB99ED50E403C5-R170-01","TEST-F02D51EB99ED50E403C5-R171-01","TEST-F02D51EB99ED50E403C5-R172-01","TEST-F02D51EB99ED50E403C5-R187-01","TEST-F02D51EB99ED50E403C5-R192-01","TEST-F02D51EB99ED50E403C5-R194-01","TEST-F02D51EB99ED50E403C5-R215-01","TEST-F02D51EB99ED50E403C5-R216-01","TEST-F02D51EB99ED50E403C5-R219-01","TEST-F02D51EB99ED50E403C5-R220-01","TEST-F02D51EB99ED50E403C5-R220-02","TEST-F02D51EB99ED50E403C5-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "57640674a0db577702671d7e3b2d6d21eed84bda92ec740485b9ec5a515a730e"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a68b41127fedb94946525fcff18b647d6321919311241d8c0d53b3655aa1936b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F02D51EB99ED50E403C5-813FFB0E44","REQ-F02D51EB99ED50E403C5-6D2BA34116"],"dependency":["TEST-F02D51EB99ED50E403C5-F6E841C861"],"verification":["TEST-F02D51EB99ED50E403C5-F6E841C861"]}}
paired_requirement_tests: [{"requirement":"REQ-F02D51EB99ED50E403C5-R153-01","test":"TEST-F02D51EB99ED50E403C5-R153-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R153-02","test":"TEST-F02D51EB99ED50E403C5-R153-02","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R164-01","test":"TEST-F02D51EB99ED50E403C5-R164-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R168-01","test":"TEST-F02D51EB99ED50E403C5-R168-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R169-01","test":"TEST-F02D51EB99ED50E403C5-R169-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R170-01","test":"TEST-F02D51EB99ED50E403C5-R170-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R171-01","test":"TEST-F02D51EB99ED50E403C5-R171-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R172-01","test":"TEST-F02D51EB99ED50E403C5-R172-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R187-01","test":"TEST-F02D51EB99ED50E403C5-R187-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R192-01","test":"TEST-F02D51EB99ED50E403C5-R192-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R194-01","test":"TEST-F02D51EB99ED50E403C5-R194-01","status":"NotRun"},{"requirement":"REQ-F02D51EB99ED50E403C5-R215-01","test":"TEST-F02D51EB99ED50E403C5-R215-01","status":"Pass"},{"requirement":"REQ-F02D51EB99ED50E403C5-R216-01","test":"TEST-F02D51EB99ED50E403C5-R216-01","status":"Pass"},{"requirement":"REQ-F02D51EB99ED50E403C5-R219-01","test":"TEST-F02D51EB99ED50E403C5-R219-01","status":"Pass"},{"requirement":"REQ-F02D51EB99ED50E403C5-R220-01","test":"TEST-F02D51EB99ED50E403C5-R220-01","status":"Pass"},{"requirement":"REQ-F02D51EB99ED50E403C5-R220-02","test":"TEST-F02D51EB99ED50E403C5-R220-02","status":"Pass"},{"requirement":"REQ-F02D51EB99ED50E403C5-R221-01","test":"TEST-F02D51EB99ED50E403C5-R221-01","status":"NotRun"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/profile.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/profile.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Named requested profile and actual measured capabilities → supported effective scope

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate safe provider, approximation, resources and policy, keep intentional nonapplicable mode separate

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or ScopeDenied; do not advertise unavailable providers

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Requested exact durable profile rejects memory-only and unverified native provider
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact binary SQL set operations (R077)

SQL-SET1 is explicit optional read-only profile for one coherently pinned local snapshot. Require exact typed set equality and authorization across both operands. No implicit widening of SQL0, SQL-J1, SDL or federated semantics.

## Query semantics and completion (R080)

Qualify exactness, effects, provider semantics and isolation conjunctively. Local comparator P plus remote source Q without comparator evidence does not constitute a qualified P-over-Q profile.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RequestedFrontend, ActualTypedSource and semantic capability bundle; output admitted SQL0/SDL profile signature or Unsupported, with no provider effects. Match explicit opt-in and full scope/provider semantics before frontend normalization or execution. No default enablement, downgrade, listener or durable authority. Fixture: opt-in SQL0 over authorized G1-V source can bind; base G1-V with no SQL0 enablement rejects the same request.

## Paired interface R091 · J11

[Integration rule J11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j11) · [Counterpart](../../../crates/samueldb-query/src/execution/executor.contract.md).

J11 producer for execution/executor. Provide explicit admission basis matching requested optional frontend/operator, qualified provider/semantics, scope and exactness; never use advertised capabilities in isolation. Fixture: authorized explicitly selected SQL0 may receive an admission witness; base G1-V or D1C without SQL0 opt-in cannot.

## Implementation acceptance R097-QUERY-28

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D28 no mixture across profiles. With server hosting optional exact local SQL0 and separately known remote connector, approve local read only when fully admitted. Request same SQL0 guarantees across remote connector lacking comparator/snapshot proof; reject conjoint capability rather than union individual flags. Record exact profile conjunction and zero remote dispatch on refusal.

## End-to-end schedule R101-Q01-1

[Implementation schedule Q01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q01) · [Step 2](../../../crates/samueldb-query/src/statement.contract.md#end-to-end-schedule-r101-q01-2) · [Step 3](../../../crates/samueldb-query/src/language/sql/mod.contract.md#end-to-end-schedule-r101-q01-3). Documentary acceptance only; not executed.

Q01 role 1. Admit intentionally selected SQL0 only if matching local G1-V/D1C typed read source and caller scope are independently qualified. Positive fixture authorized local G1-V reader R and registered QuerySql0 capability produce effective admission; control identical source without SQL0 opt-in refuses before parser. Evidence records profile conjunction and zero provider effects on refusal.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Collect selected QuerySql0 capability, actual provider/local typed profile, original caller read scope and admitted conjunction. Independent capability matrix accepts explicitly enabled SQL0 over qualified local G1-V and rejects default G1-V/D1C or mixed remote connector using unverified comparator. Syntax success used as capability proof or automatic frontend/provider fallback blocks signoff.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Derive effective query profile by intersecting explicitly requested frontend/operator mode, independently qualified typed provider guarantees, captured scope, resource bounds and current authorization. Hand immutable admitted basis to binder/executor; a flag alone is no effect or release permission. Unsupported conjunction, missing frontend opt-in or stale matching witness refuses before dispatch rather than mixing separate plan capabilities or silently reducing isolation/quality.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Explicit SQL0/SDL opt-in alongside qualified original provider semantics can return a scoped effective profile. Missing adapter capability or incompatible exactness/authorization is Unsupported rather than a weaker combined path; clear private selection inputs and never call provider. Retry only on independently admitted requested bundle or explicit different operation, not retrying one frontend under another or silently widening durability/isolation.

## Master clause reconciliation R120 M09-001

[Pinned master clause M09-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L356-L356) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-001). Reviewed-partial; design only, runtime NotRun.

Qualify a mixed-model request by the conjunction of each required operator's exact semantics, common authority basis and allowed cross-model interaction—not the union of enabled model flags. A provider admitting a graph read and a separate document read does not imply that it can join or mutate both at one snapshot. If a common scoped proof or supported composition is missing, the entire request refuses unless a separately admitted result explicitly declares independent roles.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

G1-V requires explicit synthetic volatile local typed mode and LV1 durable-open refusal before storage/grants; not proof of optional frontend semantics. Query SQL0/SDL profiles remain separate conjunctions over the qualified typed source and actual exact policy/provider context. A missing opt-in or unqualified capacity returns Unsupported without mixed-mode composition, listener or fallback to volatile after durable request.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Assemble profile eligibility from explicitly selected host capability, catalog/type/model evidence and bound resource/security context through approved edges; no query dependency on runtime parser, storage implementation or adaptive controller. A builder/display flag cannot authorize methods or writes. Missing qualified conjunction refuses dispatch and cannot combine individually enabled features into a more permissive composite operation.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Treat typed G1-V mode admission as a separate observation from QuerySql0/SDL opt-in. Record explicit volatile request plus provider capability and no disk/WAL/network event; run a durable-only request and require refusal before reservations. Independent capability oracle can list admitted typed Get/Put/Scan only, then confirm a SQL request cannot be accepted without its own mode even if allowed data shape matches.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R123 | Review section |
| Observability | L59: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F02D51EB99ED50E403C5-813FFB0E44 | 12 | requirement_group |
| REQ-F02D51EB99ED50E403C5-6D2BA34116 | 17 | requirement_group |
| TEST-F02D51EB99ED50E403C5-A2E94225D0 | 22 | evidence_group |
| TEST-F02D51EB99ED50E403C5-E56B962EE5 | 59 | evidence_group |
| TEST-F02D51EB99ED50E403C5-F6E841C861 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: Input RequestedFrontend, ActualTypedSource and semantic capability bundle; output admitted SQL0/SDL profile signature or Unsupported, with no provider effects. Match explicit opt-in and full scope/provider semantics before frontend normalization or execution. No default enablement, downgrade, listener or durable authority. Fixture: opt-in SQL0 over authorized G1-V source can bind; base G1-V with no SQL0 enablement rejects the same request. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate safe provider, approximation, resources and policy, keep intentional nonapplicable mode separate; existing IDs REQ-F02D51EB99ED50E403C5-813FFB0E44, REQ-F02D51EB99ED50E403C5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: Assemble profile eligibility from explicitly selected host capability, catalog/type/model evidence and bound resource/security context through approved edges; no query dependency on runtime parser, storage implementation or adaptive controller. A builder/display flag cannot authorize methods or writes. Missing qualified conjunction refuses dispatch and cannot combine individually enabled features into a more permissive composite operation.; existing IDs TEST-F02D51EB99ED50E403C5-F6E841C861 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: Explicit SQL0/SDL opt-in alongside qualified original provider semantics can return a scoped effective profile. Missing adapter capability or incompatible exactness/authorization is Unsupported rather than a weaker combined path; clear private selection inputs and never call provider. Retry only on independently admitted requested bundle or explicit different operation, not retrying one frontend under another or silently widening durability/isolation. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R131; L100: Treat typed G1-V mode admission as a separate observation from QuerySql0/SDL opt-in. Record explicit volatile request plus provider capability and no disk/WAL/network event; run a durable-only request and require refusal before reservations. Independent capability oracle can list admitted typed Get/Put/Scan only, then confirm a SQL request cannot be accepted without its own mode even if allowed data shape matches.; existing IDs TEST-F02D51EB99ED50E403C5-F6E841C861 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F02D51EB99ED50E403C5-813FFB0E44, REQ-F02D51EB99ED50E403C5-6D2BA34116 and existing verification identifiers TEST-F02D51EB99ED50E403C5-F6E841C861 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Named requested profile plus actual scoped capabilities and policy → supported effective scope or safe refusal.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [mod.contract.md](language/mod.contract.md) · [retrieval.contract.md](retrieval.contract.md).

### Normative behaviour and paired acceptance

**REQ-F02D51EB99ED50E403C5-R153-01.** MUST leave optional feature disabled until actual approved capability evidence matches request

**TEST-F02D51EB99ED50E403C5-R153-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R153-01).** NotRun: Compile vector module but provide no qualified SDL-V1 evidence; request exact vector read and verify Unsupported rather than advertised support.

**REQ-F02D51EB99ED50E403C5-R153-02.** MUST retain explicit exactness and resource limits without silent mode substitution

**TEST-F02D51EB99ED50E403C5-R153-02 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R153-02).** NotRun: Request exact search under insufficient resources while approximate mode available; refuse rather than replace requested profile.

### Applicability and remaining decisions

Query profile qualification, not capability issuance or actual provider activation.

**Open before D4:** Actual approved capability/runtime evidence and effective-mode fixture remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [347-r051-query-engine-contract.md](../../../docs/implementation/347-r051-query-engine-contract.md) · [357-r053-query-depth-contract.md](../../../docs/implementation/357-r053-query-depth-contract.md).

**REQ-F02D51EB99ED50E403C5-R164-01.** The profile MUST keep Scan/Filter/Project local to one G1-V snapshot and one requested effective grant; parsing, SQL/SDL, federation, remote providers, D1C, joins, spills, resumable/partial outputs, and optimizer gates remain outside this selected cell.

**TEST-F02D51EB99ED50E403C5-R164-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R164-01).** NotRun: Submit a valid local plan with added spill request or remote relation hint; refuse unsupported before allocation or cursor construction instead of using a default path.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed local SQL0-to-G1-V-Q0 intersection only. Full historical SQL0 design and native typed Q0 entry remain unmodified. No new dependencies, provider, public metadata surface or parsed authority granted.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](../../../docs/implementation/99-sql0-reference-plan-and-results.md).

**REQ-F02D51EB99ED50E403C5-R168-01.** MUST keep opt-in local SQL0 scenario distinct from native Q0 and broader SQL0, with authority supplied only by the existing host control and no remote/profile fallback. Explicit activation request is not evidence that graph/host/runtime qualification passed.

**TEST-F02D51EB99ED50E403C5-R168-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R168-01).** NotRun: Same existing typed Q0 plan runs under its independent fixture; with SQL0 bridge unavailable, SQL call returns Unsupported, never silently executing the native or broader language adapter from text.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Candidate SDL-0 edition 0.1 → local G1-V-Q0 only. Existing native Q0, SQL0 bridge, wider SDL design and dependency graph unchanged. No runtime admission or result qualification claimed.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [108-sdl-capabilities-and-adapters.md](../../../docs/implementation/108-sdl-capabilities-and-adapters.md) · [frontend.contract.md](../../languages/samueldb-language-api/src/frontend.contract.md).

**REQ-F02D51EB99ED50E403C5-R169-01.** MUST preserve independent capability state and no reverse Query→SDL dependency; neutral inert input is not evidence of enabled frontend, wider operators, or new catalog route. Only complete already-owned native Q0 result or its original scoped refusal may return.

**TEST-F02D51EB99ED50E403C5-R169-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R169-01).** NotRun: Enable native typed fixture but not SDL bridge; valid SDL text is unsupported without native reinterpretation. Separately enable proposed bridge and revoke before Q0 Finish: exact scoped refusal, no renderer-owned prefix or alternate adapter.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md).

**REQ-F02D51EB99ED50E403C5-R170-01.** MUST select only the opt-in local exact two-role candidate, with shared reference execution only where independently proved. No provider probing, cross-model/D1C/remote path, implicit optimizer activation, or widening old SQLJ1, SQL0 and native Q0 behavior.

**TEST-F02D51EB99ED50E403C5-R170-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R170-01).** NotRun: Request local candidate while only SQL0 and native Q0 are admitted. Return Unsupported, no automatic single-side or broader execution; an explicitly enabled narrow candidate refuses ORDER/LIMIT rather than silently dropping them.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-F02D51EB99ED50E403C5-R171-01.** MUST admit this opt-in typed serial global exact aggregation only under qualified G1-V local reference owner ports and publish one complete charged result after qualified Last, successful Close and existing current-authority Finish. No optimizer, parallel reducers, group/window, spill, partial/resumable results, D1C or SQL/SDL activation is implied.

**TEST-F02D51EB99ED50E403C5-R171-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R171-01).** NotRun: At read exhaustion after producing private exact SUM, child Close reports ambiguity or Finish loses live grant. Both return original typed refusal, not partial sum, successful empty or newer snapshot retry.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [statement.contract.md](statement.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-F02D51EB99ED50E403C5-R172-01.** MUST keep GROUP0 separately opt-in over an already authorized single same-cut local typed relation, with only complete charged output after verified finish. Neither sorted group presentation nor AGG0 convergence admits ORDER BY, standalone sort path, SQL/SDL, partial output, windows, spilling or parallel reduction.

**TEST-F02D51EB99ED50E403C5-R172-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R172-01).** NotRun: Run no-group AGG0 while GROUP0 unavailable; grouped request returns Unsupported, without global fallback. When enabled, resource exhaustion after staging one finished group must return no output prefix.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

Q0-ORDER1 is a separately proposed typed local profile, not a flag on existing Q0. The requested profile and host evidence must name the same exact ordered cell; native Q0, SQL0, SDL, GROUP0 and J1 eligibility are neither cumulative nor authority to combine operations. Match the single immutable Relation, Integer key and existing bounded local read capability before invoking validation. No change to active profile or dependency graph.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [logical_plan.contract.md](logical_plan.contract.md).

**REQ-F02D51EB99ED50E403C5-R187-01.** A proposed ordered request MUST be refused when only baseline Q0 is enabled or when any required ordered-cell eligibility is absent.

**TEST-F02D51EB99ED50E403C5-R187-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R187-01).** O-08: present an otherwise admissible typed ordered request against baseline Q0 alone; zero scans, no fallback, and unchanged baseline behavior.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-F02D51EB99ED50E403C5-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-F02D51EB99ED50E403C5-R192-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Distinct sdl-k1-local selector with existing G1-V Read and k1-read-extension. Mixed profile, missing authorized binding or durable/archive/remote provider refuses.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-F02D51EB99ED50E403C5-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-F02D51EB99ED50E403C5-R194-01 (NotRun; verifies REQ-F02D51EB99ED50E403C5-R194-01).** SDL-Q0 alone does not select LOOKUP, K1 with wrong source kind returns unavailable before dispatch.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-F02D51EB99ED50E403C5-R215-01.** Recognize only the literal inert q0-reference selector; mismatch returns Unsupported without activating another profile or deriving a grant.

**TEST-F02D51EB99ED50E403C5-R215-01 (Pass; verifies REQ-F02D51EB99ED50E403C5-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: profile::tests::exact_opt_in_no_fallback. Explicit typed intent and exact selector succeed; neighboring profiles, casing, suffix and union variants refuse.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-F02D51EB99ED50E403C5-R216-01.** Retain exact literal selector q0-reference, with no auto-selection or fallback from unrelated profile strings. Exposed Q0Intent is inert and cannot admit, open or release a query.

**TEST-F02D51EB99ED50E403C5-R216-01 (Pass; verifies REQ-F02D51EB99ED50E403C5-R216-01).** profile::tests::exact_opt_in_no_fallback passed; adjacent spellings and union selectors refuse.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 219 — typed AGG0 approved owner interface

**REQ-F02D51EB99ED50E403C5-R219-01.** Agg0Intent is a separate private marker constructible from the exact selector agg0-global only; never accept ordinary typed or textual Q0, whitespace/case normalization, grouped or implicit modes as this intent. Construction remains inert.

**TEST-F02D51EB99ED50E403C5-R219-01 (Pass; verifies REQ-F02D51EB99ED50E403C5-R219-01; local scope).** The actual agg0_exact_intent_and_synthetic_backing_shape_are_disjoint unit test checks exact alternate selector refusal; host static registration remains separate.

Pass: actual agg0_exact_intent_and_synthetic_backing_shape_are_disjoint explicitly rejects empty, ordinary Q0, grouped, case and whitespace labels; exact agg0-global selected. Owner static registration remains independently qualified.

This is the narrow approved typed local global aggregate cell. Broader GROUP0, parallel, spill, SQL/SDL aggregate, durable and hosted evidence remain separate.


## Revision 220 — exact GROUP0 narrow typed owner handoff

**REQ-F02D51EB99ED50E403C5-R220-01.** Group0Intent is a separate private marker constructible only from the exact agg0-grouped selector. No global/textual fallback or normalized spelling, no implicit grouped mode. Construction conveys inert intent only.

**TEST-F02D51EB99ED50E403C5-R220-01 (Pass; verifies REQ-F02D51EB99ED50E403C5-R220-01; scoped).** group0_request_exact_selector_and_separate_same_key_operand passed exact selector acceptance and empty/global/Q0/SQL0/uppercase/trailing-space refusal. Static registration and owner authorization are separate.

Broader grouped SQL/SDL, window, sorting, spill, remote/durable, parallel and hosted CI/release remain separately gated.


## Revision 220 — selected Q0-ORDER1 fixed measured permutation implementation

**REQ-F02D51EB99ED50E403C5-R220-02.** Order1Intent MUST accept exact q0-order1 selector only, never infer from native query text, alternate profile or wider ordering operation; the selected host must separately register the immutable ordered evaluator and independently qualify authority.

**TEST-F02D51EB99ED50E403C5-R220-02 (Pass; verifies REQ-F02D51EB99ED50E403C5-R220-02, selected Query scope only).** Selected compile and independent Query sort tests passed. The exact host-selector and actual static adapter checks remain separately assessed under the host/Core/Registry scope.

No wider ordering capability, durable/remote provider, hosted CI or repository publication follows from this evidence. Prior broad historical maturity/runtime status unchanged.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-F02D51EB99ED50E403C5-R221-01.** Explicit exact K1Intent admits only sdl-k1-local selected cell; mixed SQL0, SDL0, AGG0, GROUP0 or ORDER1 features reject rather than selecting silently. Intent inert, not effective capability or authority.

**TEST-F02D51EB99ED50E403C5-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.
