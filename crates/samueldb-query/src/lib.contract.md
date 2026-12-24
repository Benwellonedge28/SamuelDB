---
document_id: "SDB-DOC-A4787F00AC58D11B42A5"
title: "Rust contract: crates/samueldb-query/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 26
package_revision: 250
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-query/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/lib.contract.md"
implementation_path: "crates/samueldb-query/src/lib.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A4787F00AC58D11B42A5-813FFB0E44","REQ-A4787F00AC58D11B42A5-6D2BA34116","REQ-A4787F00AC58D11B42A5-R153-01","REQ-A4787F00AC58D11B42A5-R153-02","REQ-A4787F00AC58D11B42A5-R164-01","REQ-A4787F00AC58D11B42A5-R165-01","REQ-A4787F00AC58D11B42A5-R166-01","REQ-A4787F00AC58D11B42A5-R167-01","REQ-A4787F00AC58D11B42A5-R168-01","REQ-A4787F00AC58D11B42A5-R169-01","REQ-A4787F00AC58D11B42A5-R170-01","REQ-A4787F00AC58D11B42A5-R171-01","REQ-A4787F00AC58D11B42A5-R172-01","REQ-A4787F00AC58D11B42A5-R189-01","REQ-A4787F00AC58D11B42A5-R192-01","REQ-A4787F00AC58D11B42A5-R194-01","REQ-A4787F00AC58D11B42A5-R197-01","REQ-A4787F00AC58D11B42A5-R216-01","REQ-A4787F00AC58D11B42A5-R218-01","REQ-A4787F00AC58D11B42A5-R219-01","REQ-A4787F00AC58D11B42A5-R219-AGG-01","REQ-A4787F00AC58D11B42A5-R220-01","REQ-A4787F00AC58D11B42A5-R220-02","REQ-A4787F00AC58D11B42A5-R221-JOIN-01","REQ-A4787F00AC58D11B42A5-R221-01","REQ-A4787F00AC58D11B42A5-R240-01","REQ-A4787F00AC58D11B42A5-R241-01","REQ-A4787F00AC58D11B42A5-R249-01","REQ-A4787F00AC58D11B42A5-R250-01"]
test_ids: ["TEST-A4787F00AC58D11B42A5-A2E94225D0","TEST-A4787F00AC58D11B42A5-1559B87472","TEST-A4787F00AC58D11B42A5-462CB555EF","TEST-A4787F00AC58D11B42A5-R153-01","TEST-A4787F00AC58D11B42A5-R153-02","TEST-A4787F00AC58D11B42A5-R164-01","TEST-A4787F00AC58D11B42A5-R165-01","TEST-A4787F00AC58D11B42A5-R166-01","TEST-A4787F00AC58D11B42A5-R167-01","TEST-A4787F00AC58D11B42A5-R168-01","TEST-A4787F00AC58D11B42A5-R169-01","TEST-A4787F00AC58D11B42A5-R170-01","TEST-A4787F00AC58D11B42A5-R171-01","TEST-A4787F00AC58D11B42A5-R172-01","TEST-A4787F00AC58D11B42A5-R189-01","TEST-A4787F00AC58D11B42A5-R192-01","TEST-A4787F00AC58D11B42A5-R194-01","TEST-A4787F00AC58D11B42A5-R197-01","TEST-A4787F00AC58D11B42A5-R216-01","TEST-A4787F00AC58D11B42A5-R218-01","TEST-A4787F00AC58D11B42A5-R219-01","TEST-A4787F00AC58D11B42A5-R219-AGG-01","TEST-A4787F00AC58D11B42A5-R220-01","TEST-A4787F00AC58D11B42A5-R220-02","TEST-A4787F00AC58D11B42A5-R221-JOIN-01","TEST-A4787F00AC58D11B42A5-R221-01","TEST-A4787F00AC58D11B42A5-R240-01","TEST-A4787F00AC58D11B42A5-R241-01","TEST-A4787F00AC58D11B42A5-R249-01","TEST-A4787F00AC58D11B42A5-R250-01"]
referenced_requirement_ids: ["F17","F59","F62","F66","P099"]
prior_document_sha256: "64a80cbf053f94282be51e2055286badcec32a2c23443b32c2057cd770458584"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1a0b92d183578660b3a653ab64efce3b1139a81709bfb77ce952349ab2c8528c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A4787F00AC58D11B42A5-813FFB0E44","REQ-A4787F00AC58D11B42A5-6D2BA34116"],"dependency":["TEST-A4787F00AC58D11B42A5-462CB555EF"],"verification":["TEST-A4787F00AC58D11B42A5-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-A4787F00AC58D11B42A5-R153-01","test":"TEST-A4787F00AC58D11B42A5-R153-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R153-02","test":"TEST-A4787F00AC58D11B42A5-R153-02","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R164-01","test":"TEST-A4787F00AC58D11B42A5-R164-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R165-01","test":"TEST-A4787F00AC58D11B42A5-R165-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R166-01","test":"TEST-A4787F00AC58D11B42A5-R166-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R167-01","test":"TEST-A4787F00AC58D11B42A5-R167-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R168-01","test":"TEST-A4787F00AC58D11B42A5-R168-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R169-01","test":"TEST-A4787F00AC58D11B42A5-R169-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R170-01","test":"TEST-A4787F00AC58D11B42A5-R170-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R171-01","test":"TEST-A4787F00AC58D11B42A5-R171-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R172-01","test":"TEST-A4787F00AC58D11B42A5-R172-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R189-01","test":"TEST-A4787F00AC58D11B42A5-R189-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R192-01","test":"TEST-A4787F00AC58D11B42A5-R192-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R194-01","test":"TEST-A4787F00AC58D11B42A5-R194-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R197-01","test":"TEST-A4787F00AC58D11B42A5-R197-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R216-01","test":"TEST-A4787F00AC58D11B42A5-R216-01","status":"Pass"},{"requirement":"REQ-A4787F00AC58D11B42A5-R219-01","test":"TEST-A4787F00AC58D11B42A5-R219-01","status":"Pass"},{"requirement":"REQ-A4787F00AC58D11B42A5-R219-AGG-01","test":"TEST-A4787F00AC58D11B42A5-R219-AGG-01","status":"Pass"},{"requirement":"REQ-A4787F00AC58D11B42A5-R220-01","test":"TEST-A4787F00AC58D11B42A5-R220-01","status":"Pass"},{"requirement":"REQ-A4787F00AC58D11B42A5-R220-02","test":"TEST-A4787F00AC58D11B42A5-R220-02","status":"Pass"},{"requirement":"REQ-A4787F00AC58D11B42A5-R221-JOIN-01","test":"TEST-A4787F00AC58D11B42A5-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-A4787F00AC58D11B42A5-R221-01","test":"TEST-A4787F00AC58D11B42A5-R221-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R240-01","test":"TEST-A4787F00AC58D11B42A5-R240-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R241-01","test":"TEST-A4787F00AC58D11B42A5-R241-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R249-01","test":"TEST-A4787F00AC58D11B42A5-R249-01","status":"NotRun"},{"requirement":"REQ-A4787F00AC58D11B42A5-R250-01","test":"TEST-A4787F00AC58D11B42A5-R250-01","status":"NotRun"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun. Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun. Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun. Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun."}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/lib.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (cancellation, execution, explain, expression, federation, language, logical_plan, optimizer, parameter, physical_plan and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact observations and bounded native execution (R082)

Maintain separate public admission paths for source submission, scoped bound-plan execution and result handling; none can manufacture the other's permit by conversion or cloning. Imported crate has no runtime start or implicit external access. Compile-test a minimal local feature set for no callable distributed/federated/optional SQL authority, and verify no public unchecked-plan constructor.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M06-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-005), [M56-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-015), [M57-024](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-024).

Native SDL, SQL compatibility and typed adapters lower to a shared bound semantic plan with identical policy, comparator and snapshot authority where their named profiles overlap. A parse-only frontend reports syntax without producing a handle authorized to execute. Compare equivalent local exact reads across admitted frontends, and require unsupported syntax to refuse instead of selecting an alternative language automatically.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedReadCall and configured adapter/provider bundle; output only qualified query result APIs backed by authoritative bind and publication gates. Follow authorized dispatch→typed bind→private execute→publish; no alternate convenience route bypasses ownership or shared binder. Fixture: unbound AST cannot be submitted through a fast path as a provider command; invalidated read pin releases query-owned resources but not unrelated caller state.

## Paired interface R093 · Q20

[Integration rule Q20](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q20) · [Counterpart](../../../crates/samueldb-query/src/execution/mod.contract.md).

Q20 consumer governing external query outcome. Match returned private result to admitted request/scope/generation, invoke final release gate, and only release caller-facing success and projections after passing. Fixture: authorized one-shot read completes; revoked privilege after buffer generation discards envelope without promising recall of already admitted bytes.

## Implementation acceptance R097-QUERY-23

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D23 same output bytes, different grant order. Run qualified bounded read into immutable private ready state; final policy gate admits exact scoped rows in normal case. Control revoke permissions before same ready state attempts publication; no corresponding ordinary rows or new fallback plan. Verify facade gates and actual disposition, and cannot return prior cached envelope under stale grant.

## End-to-end schedule R098-Q06-3

[Implementation schedule Q06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q06) · [Step 1](../../../crates/samueldb-query/src/execution/media_read.contract.md#end-to-end-schedule-r098-q06-1) · [Step 2](../../../crates/samueldb-query/src/execution/policy_barrier.contract.md#end-to-end-schedule-r098-q06-2). Documentary acceptance only; not executed.

Q06/3 façade delivery. Publish only the admitted Q06 envelope; in revoke-first schedule report scope-safe refusal with no partial bytes/cache replay and dispose query-owned range buffer. In gate-first report exact admitted two bytes and don't promise to recall output. Distinguish synchronous gate result from actual delivery/cleanup evidence, preserving caller-owned session resources.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Record the live release ordering separately from queued delivery and query-owned buffer disposal for qualified original-media two-byte fixture. Independent gate schedule permits exactly its immutable admitted envelope if admission precedes revocation, and no prefix or cache replay when revocation wins. Recalling admitted data by assertion or leaking provisional bytes blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build the owned query façade over typed catalog, transaction, security and resource inputs; optional language-api contributes only inert requests. The façade routes to query's binder, then privately stages execution, then delegates actual read release or mutation to the already assigned authority. Do not expose executable parser-origin plans or add a reverse dependency on SDL, server, adaptive or physical providers. Missing qualified adapters remain Unsupported, never a different frontend guessed from text.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Matching verified scoped envelope may become ordinary result only after live owner gate. Revocation before gate or mismatched attempt leaves no completed rows despite privately staged payload; close attempt-owned resources and no cache replay or replacement transaction. Retry a new independently authorized read only where caller invokes it; release-winning result already admitted cannot be recalled or remade as aborted by the façade.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/query.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep public query authority scoped to admitted typed query/command routing, coherent planning and private execution; this entry point receives providers through approved ports rather than importing concrete frontend or storage runtime. Caller retains read pin and core/transaction owners retain authority. No convenience read/result API may return early private rows or use implicit adapter fallback to rescue unsupported scope.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Default G1-V endpoint remains owning typed embedded API; query façade for SQL0/SDL or optional plans is separately gated. Require explicit frontend/profile admission, approved resource/dependency closure and accepted scope-to-private-execute-to-gate evidence before visibility. While disabled no generic query endpoint, auto parser or unbound plan passage; reference typed baseline does not need speculative query runtime.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Expose query-owned typed bind, planning and private execution envelope APIs over actual allowlisted catalog/types/numeric/model/transaction/index-api/security/resource/error, plus optional inert language-api. Host selects frontends/provider assembly; query does not import concrete SDL/adaptive/server/storage backends or own effects. Unsupported qualified scope returns typed refusal without direct-provider or alternate-frontend rescue.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Use admitted optional bounded-read owner path with one approved private envelope and deterministic enqueue/revoke barriers. Independent ordered-event reference expects one ordinary envelope if enqueue wins and none if revoke wins; late revocation cannot recall already admitted delivery, and no fallback reruns the request. Retain scoped façade dispatch, exact gate trace, received envelope count and caller-pin versus query-owned buffer disposal. This tests a separately qualified query/live-access scope, not default G1-V feature reach.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | L65: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A4787F00AC58D11B42A5-813FFB0E44 | 12 | requirement_group |
| REQ-A4787F00AC58D11B42A5-6D2BA34116 | 17 | requirement_group |
| TEST-A4787F00AC58D11B42A5-A2E94225D0 | 22 | evidence_group |
| TEST-A4787F00AC58D11B42A5-1559B87472 | 61 | evidence_group |
| TEST-A4787F00AC58D11B42A5-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Input ScopedReadCall and configured adapter/provider bundle; output only qualified query result APIs backed by authoritative bind and publication gates. Follow authorized dispatch→typed bind→private execute→publish; no alternate convenience route bypasses ownership or shared binder. Fixture: unbound AST cannot be submitted through a fast path as a provider command; invalidated read pin releases query-owned resources but not unrelated caller state. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (cancellation, execution, explain, expression, federation, language, logical_plan, optimizer, parameter, physical_plan and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-A4787F00AC58D11B42A5-813FFB0E44, REQ-A4787F00AC58D11B42A5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Expose query-owned typed bind, planning and private execution envelope APIs over actual allowlisted catalog/types/numeric/model/transaction/index-api/security/resource/error, plus optional inert language-api. Host selects frontends/provider assembly; query does not import concrete SDL/adaptive/server/storage backends or own effects. Unsupported qualified scope returns typed refusal without direct-provider or alternate-frontend rescue.; existing IDs TEST-A4787F00AC58D11B42A5-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: Matching verified scoped envelope may become ordinary result only after live owner gate. Revocation before gate or mismatched attempt leaves no completed rows despite privately staged payload; close attempt-owned resources and no cache replay or replacement transaction. Retry a new independently authorized read only where caller invokes it; release-winning result already admitted cannot be recalled or remade as aborted by the façade. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: Use admitted optional bounded-read owner path with one approved private envelope and deterministic enqueue/revoke barriers. Independent ordered-event reference expects one ordinary envelope if enqueue wins and none if revoke wins; late revocation cannot recall already admitted delivery, and no fallback reruns the request. Retain scoped façade dispatch, exact gate trace, received envelope count and caller-pin versus query-owned buffer disposal. This tests a separately qualified query/live-access  […]; existing IDs TEST-A4787F00AC58D11B42A5-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A4787F00AC58D11B42A5-813FFB0E44, REQ-A4787F00AC58D11B42A5-6D2BA34116 and existing verification identifiers TEST-A4787F00AC58D11B42A5-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed query crate configuration and typed public components → stable owned public facade.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [mod.contract.md](language/mod.contract.md) · [mod.contract.md](execution/mod.contract.md) · [mod.contract.md](optimizer/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-A4787F00AC58D11B42A5-R153-01.** MUST expose only qualified query API and keep private provider/validator objects out of reexports

**TEST-A4787F00AC58D11B42A5-R153-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R153-01).** NotRun: Inspect actual public surface for declared BoundQuery/PhysicalPlan and verify internal spill handle inaccessible.

**REQ-A4787F00AC58D11B42A5-R153-02.** MUST avoid importing or activating optional frontend or provider at default crate scope

**TEST-A4787F00AC58D11B42A5-R153-02 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R153-02).** NotRun: Compile minimal feature configuration with language-api absent; verify no SDL dependency and no implied optional execution/admission.

### Applicability and remaining decisions

Crate root interface, not standalone provider or frontend authority.

**Open before D4:** Compile/public API and actual feature-graph evidence remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

For proposed q0-reference the Rust façade accepts a typed single-use ReadRequest and host-authorized borrowed transaction handle, plus scoped resource/cancellation context. Return CompleteRead owning ordered metadata and prepaid rows or typed failure only; no RowStream, repeated plan execution, attempts/cursors/access grants or provider reexports. Module root declares only the 15 Q0 query companions enumerated in its manifest; do not conditionally compile deferred modules as empty stubs. Query does not create tenant/session/transaction authority.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-A4787F00AC58D11B42A5-R164-01.** The proposed façade MUST compile without optional language/index/sort providers and expose no callable partial-output, mutation or stale bound-plan path.

**TEST-A4787F00AC58D11B42A5-R164-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R164-01).** NotRun: inspect positive public typed read entry and compile-negative access to result cursor, provider, writable path and private plan with only q0-reference selected.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

The public typed Query facade receives only a host-composed checked capability forwarding over the existing Transaction port; it never receives Core private ReadTxn token, concrete storage reader, or privileges. Core generic opt-in read-extension remains distinct from Get/Scan; host forwards owner witnesses, not user assertions.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [executor.contract.md](execution/executor.contract.md).

**REQ-A4787F00AC58D11B42A5-R165-01.** Query facade MUST expose only a borrowed host-composed read capability and treat Transaction-issued opaque Exhausted, drain and final owner transfer as authority. Keep callback comparisons outside any owner gate/lock.

**TEST-A4787F00AC58D11B42A5-R165-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R165-01).** NotRun: Attempt to use a fabricated witness or caller-supplied cursor from another attempt; no owner transfer or exposure. Inject comparison delay and end parent: comparator runs privately without blocking the gate; output not delivered if End wins.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 166 — Architecture and owner boundary reconciliation

Query entry accepts only a Transaction-owned borrowed port façade composed by host from Core checked capability. The opaque concrete adapter implementation may depend on Core inside Transaction; Query names no Core type or concrete storage. Single-use typed request binds before scan and returns Result<CompleteRead, typed error> in process. No public exposure of Attempt, Scan, continuation or exhaustion/drain witnesses; internal executor alone drives the qualified port.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [executor.contract.md](execution/executor.contract.md).

**REQ-A4787F00AC58D11B42A5-R166-01.** The Q0 façade MUST reject plans that cannot bind before scanning, never expose private port typestates, and transfer one charged batch only through Transaction finish.

**TEST-A4787F00AC58D11B42A5-R166-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R166-01).** NotRun: Compile-negative direct Core private txn token, Scan/Exhausted witness export, reusable bound plan or separate publish path; run positive complete batch only with independently assembled checked port.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Ordinary client accepts only one terminal typed result from independently host-checked facade. A captured plan/cursor, owner pending state, duplicate final observation or successful charged transfer whose receiver was disposed does not become a second dispatch, fabricated success or reusable token. Preserve distinction between completed scoped transfer and delivery observation; no new public pending-state/witness type. Verify using separately observed admission, move and drop counters, never forged owner values.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [main.contract.md](../../../examples/embedded/src/main.contract.md).

**REQ-A4787F00AC58D11B42A5-R167-01.** MUST prevent a result delivery retry or witness export after an attempt has spent its transfer right.

**TEST-A4787F00AC58D11B42A5-R167-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R167-01).** Proposed NotRun: attempt to compile user construction of charged output or Exhausted/Drained, then discard original already-transferred result in trusted observer fixture; no public confirmation or second transfer and receiver disposal occurs once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed in-process `QuerySql0Q0` semantic entry: existing transaction-authorized borrowed Q0 port, one scoped typed RelationID/read capability, bounded UTF-8 SQL, exactly ordered typed host parameters, admitted resource/cancel context → same owned CompleteRead or typed admission/syntax/unsupported/bind/Q0 failure. This is a separately named entry; not the original broader SQL0 invocation. Carry sanitized input-origin half-open byte spans for parse/bind; native read errors preserve category and phase: never attach SQL source samples, hidden field data or substitute a parser error for execution failure. Parse whole input only after general local Q0 authority, feature and input-grant checks; metadata grant must validate before name comparison. Query decides translation but cannot produce a new scanner, alternate profile, receipt or result transfer. No client network, protocol, exported AST or profile sniffing.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [97-sql0-dialect-and-entry.md](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A4787F00AC58D11B42A5-R168-01.** The SQL0-Q0 façade MUST borrow the same scoped local read and forward exactly one typed Q0 request only after complete authorized translation; return original complete Q0 result or typed refusal.

**TEST-A4787F00AC58D11B42A5-R168-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R168-01).** NotRun: unauthorized preadmission with malformed text yields owner refusal/no parser work; valid qualified request cancels after private scan and maps to native Q0 refusal without delivering a partial SQL buffer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

QuerySdl0Q0 takes the same checked Q0 borrowed read and typed single relation scope, approved in-process edition/profile neutral request, exact named typed argument sequence (preserving duplicates until rejected), admitted resource and cancel context. Returns original CompleteRead or phase-appropriate typed refusal, never raw UIR, permission, cursor or second result. Validate inert tree bounds/source provenance, foreign/oversized packet unsupported and no extra reads. Host uses only registered chosen frontend; neither arbitrary packet nor successful parse proves authority.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [105-sdl-foundation-and-workspace.md](../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A4787F00AC58D11B42A5-R169-01.** The SDL ingress MUST bind exactly one checked neutral request against the same scoped read and forward at most one existing Q0 attempt under current owner checks.

**TEST-A4787F00AC58D11B42A5-R169-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R169-01).** NotRun: give exact syntax and wrong relation scope, or second transfer after complete attempt. Neither opens new read/transfer; control releases one complete result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Named QuerySqlJ1Local takes borrowed original G1-V owner read port, two explicitly preauthorized relation role capabilities at that exact read and catalog epoch, single bounded SQL-J1 text, typed parameters and grant/cancellation. Role names are parsed aliases, never catalog authority. Return one ordered, owned CompleteRead shape or scoped typed failure. Reject broad ORDER BY or LIMIT before read. Exactly one JoinAttempt for both roles, no provider rebind, second Q0 attempt, partial/public cursor, historical transfer, or fallback. Self-join may repeat the immutable object but not role and owner proof identity.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A4787F00AC58D11B42A5-R170-01.** The local join façade MUST admit both role bindings on one original coherent read and delegate exactly one complete ordered result transfer to its original owner.

**TEST-A4787F00AC58D11B42A5-R170-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R170-01).** NotRun: give authenticated left role from one read and role-right from another read with identical root values; no scanner and no standalone partial result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Add a separate optional typed QueryGlobalAggregate0 entry: the original checked borrowed local Q0 read port, one explicitly admitted RelationID scope with pinned exact descriptor, ordered nonempty reducer-role list, existing grant/cancellation. Reducers: CountRows, CountField(FieldID), SumInteger(FieldID). Duplicate reducers permitted as distinct positional output roles and are not silently merged. No filter, raw arithmetic expression, groups, SQL/SDL, sort, DEFAULT coercion, repeat semantics or aggregate-only backend. Existing role guards include exact row-enumeration, implicit typed PK order, each operand usage and output allowance; CountRows is not a wildcard expansion. Result is a private typed CompleteAggregate body with ordered synthetic output positions 0..n-1 plus separately typed scope identity (no new FieldID, stored row key, serialization layout or database mutation). Column tag is arbitrary-width Integer; nullable iff SumInteger. Success has exactly one row even over an authorized exhausted zero-row input. Transfer the same resource-owner charge envelope type with this distinct body using the existing generic Q0 final release, with no second publication, metadata fetch or read. Fail all on source, scope or resource denial.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A4787F00AC58D11B42A5-R171-01.** The typed aggregate entry MUST return one fully authorized charged result of exactly the requested ordered synthetic roles or a typed refusal, with no row/field identity fabrication or new transfer gate.

**TEST-A4787F00AC58D11B42A5-R171-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R171-01).** NotRun: request repeat CountRows and SumInteger over a proved empty source. Both distinct counts are zero and SUM NULL with three typed ordered slots; neither stored IDs nor partial results exist on cancellation.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Independent optional typed QueryGroupedAggregate0: original borrowed local Q0 read, one trusted descriptor and Integer group FieldID, nonempty ordered reducer roles, original bounded admission and cancel. Return disjoint CompleteGroupedAggregate with synthetic output positions: slot 0 is the bound Integer grouping role (nullable according to source descriptor), subsequent positions are requested reducer roles with Integer outputs, SUM nullable, COUNT non-null. Each group contributes exactly one ordered row, zero for exhausted empty relation. No new storage/wire/row/schema IDs; provenance may identify original FieldID but cannot serve as new projected field identity or independent grant. Existing CompleteAggregate is unchanged and remains one row. Reuse opaque original charged transfer; owner verifies the underlying complete scan, not output type/row count. Failure terminal is no result, not 0 groups.

Controlling design references: [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [aggregation.contract.md](execution/aggregation.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-A4787F00AC58D11B42A5-R172-01.** Grouped facade MUST preserve full qualified typed layout including empty metadata, never returning the global singleton, fabricated FieldID, partial ordered prefix, or alternate read.

**TEST-A4787F00AC58D11B42A5-R172-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R172-01).** NotRun: same empty complete scan, compare grouped zero rows with metadata vs global one identity row; charge on each and reject stale late fence without either output.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

A separate proposed ordered typed facade accepts the statement shape in Doc361 only through the original checked host port. Successful response is a distinct complete ordered typed projection using unchanged original projection field descriptors, order and row-count semantics; even zero rows retain metadata. No exposed ranking key, internal cursor, ordinal or comparator. Return scoped refusal with no result if final gate denied; no conversion to aggregate, text or baseline unsorted output.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [statement.contract.md](statement.contract.md) · [mod.contract.md](execution/mod.contract.md) · [executor.contract.md](execution/executor.contract.md) · [capability.contract.md](../../samueldb-core/src/capability.contract.md).

**REQ-A4787F00AC58D11B42A5-R189-01.** The ordered facade MUST preserve complete typed projection semantics without exposing internal ranking state or bypassing host authority.

**TEST-A4787F00AC58D11B42A5-R189-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R189-01).** O-32: valid exhausted empty returns exact projected metadata and zero rows; stale final gate returns no empty result.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-A4787F00AC58D11B42A5-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-A4787F00AC58D11B42A5-R192-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Take one sealed neutral lookup and original borrowed Read with existing owner-bound KV proof; route via registered trusted point extension only. Query owns typed binding, not owner attempt/result release; no intermediate public Get.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A4787F00AC58D11B42A5-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-A4787F00AC58D11B42A5-R194-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R194-01).** Stale binding yields zero Get; valid original descriptor routes one private native point and one Core terminal selection.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

QUERY-DIST1-fragment-merge-fixture: Expose exact separately selected QUERY-DIST1-fragment-merge-fixture fixture operation using original shared typed Value/presence/resource roles, no public EnginePort, arbitrary injected backend, or activation by default.

QUERY-FED1-observation-fixture: Expose exact separately selected QUERY-FED1-observation-fixture fixture operation using original shared typed Value/presence/resource roles, no public EnginePort, arbitrary injected backend, or activation by default.

QUERY-T1-base-fixture: Expose exact separately selected QUERY-T1-base-fixture fixture operation using original shared typed Value/presence/resource roles, no public EnginePort, arbitrary injected backend, or activation by default.

QUERY-SPILL0-volatile-run-fixture: Expose exact separately selected QUERY-SPILL0-volatile-run-fixture fixture operation using original shared typed Value/presence/resource roles, no public EnginePort, arbitrary injected backend, or activation by default.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [42-elastic-sharding-and-distributed-query.md](../../../docs/implementation/42-elastic-sharding-and-distributed-query.md) · [distributed.contract.md](execution/distributed.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [query.contract.md](../../samueldb-distributed/src/query.contract.md) · [358-r053-model-depth-contract.md](../../../docs/implementation/358-r053-model-depth-contract.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [247-p087-federated-predicate-pushdown.md](../../../docs/implementation/247-p087-federated-predicate-pushdown.md) · [federation.contract.md](federation.contract.md) · [foreign_source.contract.md](../../samueldb-client/src/foreign_source.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [historical.contract.md](execution/historical.contract.md) · [116-sdl-t1-historical-query-profile.md](../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [point_in_time.contract.md](../../samueldb-backup/src/point_in_time.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [spill.contract.md](execution/spill.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-A4787F00AC58D11B42A5-R197-01.** Facade MUST select only the named QUERY-DIST1-fragment-merge-fixture fixture interface without admitting unqualified live source or broader capability. Facade MUST select only the named QUERY-FED1-observation-fixture fixture interface without admitting unqualified live source or broader capability. Facade MUST select only the named QUERY-T1-base-fixture fixture interface without admitting unqualified live source or broader capability. Facade MUST select only the named QUERY-SPILL0-volatile-run-fixture fixture interface without admitting unqualified live source or broader capability.

**TEST-A4787F00AC58D11B42A5-R197-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R197-01).** Invoke positive selected fixture operation via planned library surface, then request analogous live operation; no provider/owner dispatch and no live result. NotRun. Invoke positive selected fixture operation via planned library surface, then request analogous live operation; no provider/owner dispatch and no live result. NotRun. Invoke positive selected fixture operation via planned library surface, then request analogous live operation; no provider/owner dispatch and no live result. NotRun. Invoke positive selected fixture operation via planned library surface, then request analogous live operation; no provider/owner dispatch and no live result. NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun. Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun. Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun. Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-A4787F00AC58D11B42A5-R216-01.** Expose only inert native Q0 request/intent types and immutable reviewed executor; activate exactly 15 existing selected module positions under q0-reference. All plan/source/row/result staging functions remain private; actual caller obtains complete result only from independent owner facade.

**TEST-A4787F00AC58D11B42A5-R216-01 (Pass; verifies REQ-A4787F00AC58D11B42A5-R216-01).** Selected native library and its unit cases compiled and ran. Other profiles are outside this selected build.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 218 — Explicit SQL0 selection

**REQ-A4787F00AC58D11B42A5-R218-01.** Expose only the existing language module when explicit sql0-q0 is selected; the Q0-only module tree and authority remain unchanged. No other language or aggregate selector.

**TEST-A4787F00AC58D11B42A5-R218-01 (scoped evidence; verifies REQ-A4787F00AC58D11B42A5-R218-01).** Compile the four selected profiles and verify exact extra six planned Query source modules, complete SQL fixture calls and default-off behaviour. Results are recorded separately; broad runtime remains NotRun.


## Revision 219 — owner-approved untrusted neutral SDL0 ingress

**REQ-A4787F00AC58D11B42A5-R219-01.** The Query facade MUST expose Q0NamedArgument only under sdl0-q0; its public neutral ingress accepts the data-only LocalRead under existing registered Q0 scope, never a frontend origin attestation. SQL parser namespace remains absent in SDL-only scope. No direct SDL parser import or new Query source leaf.

**TEST-A4787F00AC58D11B42A5-R219-01 (Pass; verifies REQ-A4787F00AC58D11B42A5-R219-01, selected local scope only).** Selected SDL unit and SQL regression checks passed and actual host native selected SDL tests exercised new Q0Statement ingress. General arbitrary neutral carriers remain untrusted data, not proof of text parsing or database authorization.

No broader design maturity, hosted CI, durable/remote execution or source publication follows from this scoped evidence.


## Revision 219 — typed AGG0 approved owner interface

**REQ-A4787F00AC58D11B42A5-R219-AGG-01.** Only the selected agg0-global facade exposes Agg0Intent, Agg0Reducer, Agg0Statement, Agg0ReferenceExecutor, AggregateSlot, AggregateOutputRow, CompleteAggregate and explicit release_aggregate. None grants authority or makes a raw row, source capability, cancel right or final transfer token; preserve existing Q0 and SQL0 exports.

**TEST-A4787F00AC58D11B42A5-R219-AGG-01 (Pass; verifies REQ-A4787F00AC58D11B42A5-R219-AGG-01; local scope).** Compile selected aggregate public typed host entry, negative construction/clone of aggregate row and absence of aggregate exports in an ordinary-only build.

Pass: selected aggregate Query builds, compile-fail doctest denies AggregateOutputRow clone, independent compiler rejects ordinary Q0 import Agg0Intent (E0432 configured out) and selected aggregate direct access to private values (E0616). Actual host qualification remains separate.

This is the narrow approved typed local global aggregate cell. Broader GROUP0, parallel, spill, SQL/SDL aggregate, durable and hosted evidence remain separate.


## Revision 220 — exact GROUP0 narrow typed owner handoff

**REQ-A4787F00AC58D11B42A5-R220-01.** Under agg0-grouped expose exact Group0Intent, Group0Statement, Group0ReferenceExecutor, inert shared Agg0Reducer, Group0Prepared, Group0Slot, GroupedOutputRow, GroupedAggregateResult, CompleteGroupedAggregate and explicit checked release_grouped_aggregate. None conveys owner authorization, physical borrow, cancellation or result transfer. Global-only interfaces remain absent in grouped-only selected build, no data-row projection conversion.

**TEST-A4787F00AC58D11B42A5-R220-01 (Pass; verifies REQ-A4787F00AC58D11B42A5-R220-01; scoped).** Selected Query compiles; compile-fail doctest denies GroupedOutputRow clone, independent aggregate-only compiler denies four global-only imports (E0432 configured out) and direct access to private GroupedOutputRow.values and Group0Prepared.table fields (E0616). Scope is compile/privacy, not owner runtime evidence.

Broader grouped SQL/SDL, window, sorting, spill, remote/durable, parallel and hosted CI/release remain separately gated.


## Revision 220 — selected Q0-ORDER1 fixed measured permutation implementation

**REQ-A4787F00AC58D11B42A5-R220-02.** The selected Query facade MUST expose only distinct inert Order1Intent, Order1Statement and immutable Order1ReferenceExecutor for the narrow ordered reference cell. No public key buffer, index permutation, row identity or authority handle exported; other feature activations are independent.

**TEST-A4787F00AC58D11B42A5-R220-02 (Pass; verifies REQ-A4787F00AC58D11B42A5-R220-02, selected Query scope only).** Selected q0-order1 compile, unit fixtures and all-target Clippy passed; exported typed order branch is distinct from typed Q0/SQL/SDL/AGG.

No wider ordering capability, durable/remote provider, hosted CI or repository publication follows from this evidence. Prior broad historical maturity/runtime status unchanged.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-A4787F00AC58D11B42A5-R221-JOIN-01.** Only sqlj1-local exposes explicit SqlJ1Statement, fixed SqlJ1ReferenceExecutor, inert JoinResolved and the disjoint typed CompleteJoin backing, JoinOutput/JoinOutputRow/JoinColumn and checked release_join. Same shared parser syntax owner, SQL0 public entry absent in join-only profile. None grants access to source capability, execution ticket, result or cancellation authority.

**TEST-A4787F00AC58D11B42A5-R221-JOIN-01 (Pass; verifies REQ-A4787F00AC58D11B42A5-R221-JOIN-01; local scope).** Selected Query compilation and private JoinOutputRow compile-fail clone doctest pass; exact feature/dependency/source inventory independent evidence. Shared parser join-only does not export SQL0 entry. Actual host authorization remains separate.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-A4787F00AC58D11B42A5-R221-01.** Expose exact K1 intent, neutral statement, existing named typed argument as K1NamedArgument and separately static K1ReferenceExecutor only under sdl-k1-local. No scanner or native Get result authority exposed by Query.

**TEST-A4787F00AC58D11B42A5-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Rev236 — exact selected fixture source

**REQ-A4787F00AC58D11B42A5-R236-01.** Exact separate default-off fixture selectors, each preserves shared Q0 roles but no live Q0 execution; reject fixture unions and active optional Q0 combinations. Shared immutable typed fixture helper has no independent live authority. Existing actual provider, authorization and release scopes held independently.

**TEST-A4787F00AC58D11B42A5-R236-01 (NotRun in design; verifies REQ-A4787F00AC58D11B42A5-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.


Consolidated Rev236 integration check: selected fixture counting uses exact zero/nonzero and 0-or-1 matching, preserving identical compile-time refusal semantics while allowing strict Clippy under the original ordinary Q0 selection (constant zero). No runtime authority or selected role changes.


## Revision 237 — Selected native reference candidate

Preserve existing Q0 refusal for all selected synthetic fixture profiles; eight additional selectors mutually exclusive with each other and live Q0 composition. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-A4787F00AC58D11B42A5-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-A4787F00AC58D11B42A5-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.


## Revision 240 — Narrow historical point design boundary

**REQ-A4787F00AC58D11B42A5-R240-01.** Design-only proposed historical Commit point feature separate from all G1V fixture profiles, actual static owner binding and Core release not generic public query execution. Existing source positions lib/execution/mod/historical/policy_barrier proposed; exact ABI and gate/graph require independent review. No new source path or broad export.

**TEST-A4787F00AC58D11B42A5-R240-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R240-01).** Negative source/feature/authority checks and independent live owner result only after reviewed static binding; do not expose other query or live writer operation.

Controlling proposal: [Temporal master](../../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.


## Revision 241 — Private historical typed point projection candidate

**REQ-A4787F00AC58D11B42A5-R241-01.** Select historical.rs only in exact test-private mode3 projection fixture; no production API/export, dispatch, host source, historical authorization or release. Preserve original G1-V BASE fixture source and public shape; reject feature union. No new Rust role.

**TEST-A4787F00AC58D11B42A5-R241-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R241-01).** Exact selected native isolated graph, independent typed value oracles, refusal and measured original lineage/candidate settlement. Local actual evidence separately registered; ordinary G1V BASE and default-off regressions. No historical execution/publication/production qualification.

### Rev241 owner decision and restored local candidate

On 23 December 2026 the owner approved isolated historical query candidate and internal edges. Only the necessary optional Query-to-StorageAPI internal edge is introduced; no direct Core dependency or external package. The lock has exactly a single existing StorageAPI name added to Query. No production authorization, public result release, writable recovery, deployment, hosted CI or encryption activated. Earlier proposed-edge statements remain historical and are superseded only for the test-private local projection scope. Restored from the exact Rev240 baseline after interrupted working-disk reset, independently reverified before handoff.


## Revision 249 — Private output boundary

**REQ-A4787F00AC58D11B42A5-R249-01.** No ordinary public comparison output type or runtime Query result. Compile-negative `use samueldb_query::PendingComparisonAnswer` remains refused, including selected history comparison output fixture. Private source-linked host is not ordinary library public API.

**TEST-A4787F00AC58D11B42A5-R249-01 (NotRun in design; verifies REQ-A4787F00AC58D11B42A5-R249-01).** Selected compile-negative rejects private output import, previous private point tests regress, no new public surface.


## R250 Private single live historical projection result

**REQ-A4787F00AC58D11B42A5-R250-01.** The selected single point candidate and output custody remain only inside the test-private historical module. No public PendingLiveProjection, AcceptedLiveProjection, TransferredLiveProjection, ordinary historical row or source registration export. The existing static linked host may independently verify evidence; it cannot convert a fixture into normal Query authority.

**TEST-A4787F00AC58D11B42A5-R250-01 (NotRun; verifies REQ-A4787F00AC58D11B42A5-R250-01).** Compile-fail external PendingLiveProjection import; selected unit and actual owner linked fixtures verify result visibility only after exact original current owner and physical cleanup. Actual selected source and host evidence tracked separately.
