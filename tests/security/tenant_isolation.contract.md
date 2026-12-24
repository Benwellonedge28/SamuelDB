---
document_id: "SDB-DOC-168D30E553B0A74F9AA8"
title: "Rust contract: tests/security/tenant_isolation.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "tests/security/tenant_isolation.rs"
contract_level: 5
design_path: "tests/security/tenant_isolation.contract.md"
implementation_path: "tests/security/tenant_isolation.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-168D30E553B0A74F9AA8-813FFB0E44","REQ-168D30E553B0A74F9AA8-6D2BA34116","REQ-168D30E553B0A74F9AA8-R153-01","REQ-168D30E553B0A74F9AA8-R153-02","REQ-168D30E553B0A74F9AA8-R163-01","REQ-168D30E553B0A74F9AA8-R165-01","REQ-168D30E553B0A74F9AA8-R193-01","REQ-168D30E553B0A74F9AA8-R195-01","REQ-168D30E553B0A74F9AA8-R196-01","REQ-168D30E553B0A74F9AA8-R236-01"]
test_ids: ["TEST-168D30E553B0A74F9AA8-A2E94225D0","TEST-168D30E553B0A74F9AA8-8B424E012D","TEST-168D30E553B0A74F9AA8-462CB555EF","TEST-168D30E553B0A74F9AA8-R153-01","TEST-168D30E553B0A74F9AA8-R153-02","TEST-168D30E553B0A74F9AA8-R163-01","TEST-168D30E553B0A74F9AA8-R165-01","TEST-168D30E553B0A74F9AA8-R193-01","TEST-168D30E553B0A74F9AA8-R195-01","TEST-168D30E553B0A74F9AA8-R196-01","TEST-168D30E553B0A74F9AA8-R236-01"]
referenced_requirement_ids: ["F21","F23","F28","P099"]
prior_document_sha256: "67ea615838ce53380f5b82cfe4940a4a4c4871608e617e373cb0a3c5c1bda6ae"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e318f31385db08da99b176941350665e1a6a2da38dad99e78d189a43ef7da55a"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-168D30E553B0A74F9AA8-813FFB0E44","REQ-168D30E553B0A74F9AA8-6D2BA34116"],"dependency":["TEST-168D30E553B0A74F9AA8-462CB555EF"],"verification":["TEST-168D30E553B0A74F9AA8-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-168D30E553B0A74F9AA8-R153-01","test":"TEST-168D30E553B0A74F9AA8-R153-01","status":"NotRun"},{"requirement":"REQ-168D30E553B0A74F9AA8-R153-02","test":"TEST-168D30E553B0A74F9AA8-R153-02","status":"NotRun"},{"requirement":"REQ-168D30E553B0A74F9AA8-R163-01","test":"TEST-168D30E553B0A74F9AA8-R163-01","status":"NotRun"},{"requirement":"REQ-168D30E553B0A74F9AA8-R165-01","test":"TEST-168D30E553B0A74F9AA8-R165-01","status":"NotRun"},{"requirement":"REQ-168D30E553B0A74F9AA8-R193-01","test":"TEST-168D30E553B0A74F9AA8-R193-01","status":"NotRun"},{"requirement":"REQ-168D30E553B0A74F9AA8-R195-01","test":"TEST-168D30E553B0A74F9AA8-R195-01","status":"NotRun"},{"requirement":"REQ-168D30E553B0A74F9AA8-R196-01","test":"TEST-168D30E553B0A74F9AA8-R196-01","status":"NotRun"},{"requirement":"REQ-168D30E553B0A74F9AA8-R236-01","test":"TEST-168D30E553B0A74F9AA8-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified selected tenant isolation across owner-specific surfaces, no shared-scope fallback."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Production tenant service, cache/shared backup and remote scope equivalence"}
approved_design_scopes: ["VERIFY-EMBEDDED-g1-v: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/security/tenant_isolation.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/security/tenant_isolation.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../docs/implementation/features/F21.md), [F23](../../docs/implementation/features/F23.md), [F28](../../docs/implementation/features/F28.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Multi-tenant scope/access fixture: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Other tenant cannot learn existence through row counts, cache, cursor or backup file.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Place same logical key under A and B with distinct values. Alternate authorized sessions and cached projections; each returns only own value. Unavailable foreign reference and not-observable foreign reference must share nondisclosing projection; verify no hidden count through paging or metrics.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M44-011](../../docs/implementation/414-r083-master-clause-contract-audit.md#m44-011).

Give a resource grant to tenant A only and hold A at a controlled arena exhaustion point. Reuse equal object key and unrelated authorized budget in tenant B. No synthetic metric, cache result or diagnostic available to B may include A request identity or debt unless an independently authorized aggregate interface covers it.

## Implementation handoff R088

[Build order and qualification evidence](../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Place same visible key K under A and B with values 7 and 8. Pause A after pinned page staging, independently run authorized B against B's cut and prove its result doesn't consume A's charge. Revoke A before next page and assert no further A response plus no change in B's payload or scoped evidence; a retained cursor cannot cross tenant or use B's live grants. Emit scoped fixture IDs and ownership/charge observations without foreign payload in refusal traces.

## Paired interface R089 · V09

[Integration rule V09](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v09) · [Counterpart](../../tests/integration/resource_isolation.contract.md).

V09 observable half paired with resource_isolation: independently authorize B and read known B key K=9 during A exhaustion. Under the fixed separately admitted global headroom, B's response and self-scope metrics remain equal to a run with A inactive. Request foreign A diagnostics with an unprivileged B caller and compare to inaccessible reference control. Emit noninterference results for these traces, not a claim about arbitrary timing side channels.

## Implementation acceptance R096-TESTS-24

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C24 fixture: authorized A and B both use logical key K under distinct scoped identities, admitted B result exactly 5. Block A response at current scope check after A query moves to denied rights while B continues. Expected no A payload, unchanged B payload and independent pin/grant counts; denied A cannot reuse B cursor. Report bounded scopes and no inferred timing guarantee.

## End-to-end schedule R101-V06-3

[Implementation schedule V06](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v06) · [Step 1](../../tests/integration/multimodal_qualification.contract.md#end-to-end-schedule-r101-v06-1) · [Step 2](../../tests/integration/security_isolation.contract.md#end-to-end-schedule-r101-v06-2). Documentary acceptance only; not executed.

V06 independent observable: B sees own admitted original content only, identical across A active/revoked controls under same independent global headroom. Foreign-scope synthetic reference remains nondisclosing and B has zero processor invocations. Compare scoped result counts, active pins/grants and release evidence; no global timing noninterference result from this fixture. NotRun.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V06-3 run same qualified synthetic provider/profile and explicit independent headroom while varying only A's staged/revoked authority. B shows already admitted original-only payload and zero processor launches in both controls, foreign reference cannot disclose A's existence. Missing scoped receiver or processor-call instrumentation is Incomplete rather than a general noninterference claim.

## Build prerequisites and handoff R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Wire under synthetic scopes using samueldb-security/src/principal.rs and current scoped admission through samueldb-security/src/policy_fence.rs before constructing equal label/distinct value fixtures. Admit both legitimate reads independently, then observe refusal, egress and child release when A is revoked. Privacy/security readiness must see B result and A scoped counters separately; missing per-scope authorization or accounting trace blocks this evidence rather than claiming arbitrary timing noninterference.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R101-V06-3: B's admitted original result cannot change or invoke a processor when A is revoked. Reached foreign disclosure, reusing A's cursor in B or shared-identity readiness is Fail; missing receiver, invocation or scoped-accounting observer is Incomplete. Preserve only synthetic isolated payload digests and separate scope traces, drain A-owned work without touching B, rerun identical controlled headroom and scoped authorization.

## Master clause reconciliation R117 M44-004

[Pinned master clause M44-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2876-L2876) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m44-004). Reviewed-partial; design only, runtime NotRun.

Tenant-isolation fixture owner pairs synthetic scope A and B with same key K and distinct values, and runs B while A's projection is admitted and while A is revoked before release. B's authorized data and self-scope counters must be unchanged within fixed independent headroom, while denied A has no payload/token egress. Scope proof and nondisclosing error comparison do not establish universal timing side-channel resistance.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later cross-tenant profile and specific governed negative controls. First narrow G1-V scope-binding denial must be verified independently, but that is not multi-tenant isolation or timing proof. Missing matched tenant/capacity/observer evidence leaves isolation claim unqualified; enforce documented disabled profile and nondisclosing refusal rather than test using live data or substitute unscoped caches.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Scope A/B test setup via samueldb-security/src/principal.rs and authorized record access through samueldb-security/src/policy_fence.rs only. Fixture oracle may compare eligible receiver observations but never read foreign backing state or share a synthetic handle beyond its exact owner. Absent current binding refuses, and absent scoped counter/egress witness leaves Incomplete without any sweeping noninterference claim.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR31 fixture: equal logical key K in synthetic tenants A/B with values 7/8 and independent qualified grants. Revoke A while staging next page; B's authorized observed payload and own-scope counters unchanged in stable headroom control. A cannot borrow B's cursor or report hidden metrics. Preserve bounded fixture scope/provenance and per-tenant egress/charge ledgers, no timing guarantee inferred. NotRun.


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
| Dependencies | L67: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L1: Rust contract: tests/security/tenant_isolation.rs | Review section |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: tests/security/tenant_isolation.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Rust contract: tests/security/tenant_isolation.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-168D30E553B0A74F9AA8-813FFB0E44 | 12 | requirement_group |
| REQ-168D30E553B0A74F9AA8-6D2BA34116 | 17 | requirement_group |
| TEST-168D30E553B0A74F9AA8-A2E94225D0 | 22 | evidence_group |
| TEST-168D30E553B0A74F9AA8-8B424E012D | 61 | evidence_group |
| TEST-168D30E553B0A74F9AA8-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Place same visible key K under A and B with values 7 and 8. Pause A after pinned page staging, independently run authorized B against B's cut and prove its result doesn't consume A's charge. Revoke A before next page and assert no further A response plus no change in B's payload or scoped evidence; a retained cursor cannot cross tenant or use B's live grants. Emit scoped fixture IDs and ownership/charge observations without foreign payload in refusal traces. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-168D30E553B0A74F9AA8-813FFB0E44, REQ-168D30E553B0A74F9AA8-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Scope A/B test setup via samueldb-security/src/principal.rs and authorized record access through samueldb-security/src/policy_fence.rs only. Fixture oracle may compare eligible receiver observations but never read foreign backing state or share a synthetic handle beyond its exact owner. Absent current binding refuses, and absent scoped counter/egress witness leaves Incomplete without any sweeping noninterference claim.; existing IDs TEST-168D30E553B0A74F9AA8-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: R101-V06-3: B's admitted original result cannot change or invoke a processor when A is revoked. Reached foreign disclosure, reusing A's cursor in B or shared-identity readiness is Fail; missing receiver, invocation or scoped-accounting observer is Incomplete. Preserve only synthetic isolated payload digests and separate scope traces, drain A-owned work without touching B, rerun identical controlled headroom and scoped authorization. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: WR31 fixture: equal logical key K in synthetic tenants A/B with values 7/8 and independent qualified grants. Revoke A while staging next page; B's authorized observed payload and own-scope counters unchanged in stable headroom control. A cannot borrow B's cursor or report hidden metrics. Preserve bounded fixture scope/provenance and per-tenant egress/charge ledgers, no timing guarantee inferred. NotRun.; existing IDs TEST-168D30E553B0A74F9AA8-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-168D30E553B0A74F9AA8-813FFB0E44, REQ-168D30E553B0A74F9AA8-6D2BA34116 and existing verification identifiers TEST-168D30E553B0A74F9AA8-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic multi-tenant fixture binds two unrelated scoped principals/grants and exact operation/cursor/cache/backup identities; observes own-scope output and accounting, redacted refusal and no unauthorized access.

Controlling and related design paths: [173-auth1-row-field-and-plan-obligations.md](../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [174-auth1-live-revocation-and-publication.md](../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [288-p050-tenant-resource-abuse-controls.md](../../docs/implementation/288-p050-tenant-resource-abuse-controls.md).

### Normative behaviour and paired acceptance

**REQ-168D30E553B0A74F9AA8-R153-01.** MUST distinguish identity and per-tenant authorization before protected lookup or diagnostics even for equal key/display/raw identity. Do not expose foreign row existence, cursor validity or resource counts through error/path selection.

**TEST-168D30E553B0A74F9AA8-R153-01 (NotRun; verifies REQ-168D30E553B0A74F9AA8-R153-01).** Tenants A/B equal key K, own values 7/8. A attempts B cursor and key identity; refusal before protected lookup, public shape indistinguishable for B exists vs absent. A own authorized result remains exact 7; B own 8; no global counts or raw labels disclosed.

**REQ-168D30E553B0A74F9AA8-R153-02.** MUST observe authorized own-scope egress under independent grant while another tenant loses access; revocation and cleanup must not release other tenant reservations or alter its committed state. No stronger timing guarantee from one synthetic observation.

**TEST-168D30E553B0A74F9AA8-R153-02 (NotRun; verifies REQ-168D30E553B0A74F9AA8-R153-02).** Pause A staging page then revoke A under stable headroom; B eligible read and own-scope counters unchanged, A no further egress; duplicate stale A cleanup does not credit B. Independently compare per-tenant ledger, output, cursor and protected backup references, no hidden cross-scope metadata.

### Applicability and remaining decisions

Verification only with synthetic identities, no real service policy changes or storage reads outside approved fixture.

**Open before D4:** Actual tenant authority/policy, cache/backup isolation proof and runtime resource tests NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Use two inert synthetic scope descriptors with equal display labels but distinct qualified identity and authority references. Check expected nondisclosing refusal for foreign archive/lookup evidence, including reserve-only existence, count and historical terminal status. Authorized local inspection still requires current scoped authenticated range proof. No real tenant data or access operations.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../../docs/implementation/354-r052-protected-custody-evidence.md) · [iterator.contract.md](../../crates/samueldb-storage-api/src/iterator.contract.md) · [instance.contract.md](../../crates/samueldb-storage-api/src/instance.contract.md).

**REQ-168D30E553B0A74F9AA8-R163-01.** MUST keep allocation evidence and original-key resolution confined to exact currently authorized scope without leaking foreign existence.

**TEST-168D30E553B0A74F9AA8-R163-01 (NotRun; verifies REQ-168D30E553B0A74F9AA8-R163-01).** Proposed NotRun: expected local scope A receives a scope-B allocation reference with equal displayed name; return nondisclosing refusal and no count or terminal information.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Tenant isolation fixtures MUST verify no protected archive presence, member-count or post-cut allocation metadata reaches a wrong-scope reader, including after correct private verification. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [409-r067-restore-governance-barrier.md](../../docs/implementation/409-r067-restore-governance-barrier.md) · [79-d1c-restore-and-promotion.md](../../docs/implementation/79-d1c-restore-and-promotion.md).

**REQ-168D30E553B0A74F9AA8-R165-01.** Tenant isolation fixtures MUST verify no protected archive presence, member-count or post-cut allocation metadata reaches a wrong-scope reader, including after correct private verification.

**TEST-168D30E553B0A74F9AA8-R165-01 (NotRun; verifies REQ-168D30E553B0A74F9AA8-R165-01).** Verify an archive under tenant A and attempt to present the result via same-named tenant B. B receives no rows, counts, member identifiers or later-scoped evidence.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Record authorized tenant scope and nondisclosure policy separately from data fixture; compare forbidden metadata as well as values. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F21.md](../../docs/implementation/features/F21.md) · [F23.md](../../docs/implementation/features/F23.md) · [F28.md](../../docs/implementation/features/F28.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [419-r088-complete-file-implementation-handoff.md](../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md).

**REQ-168D30E553B0A74F9AA8-R193-01.** Matching raw identifiers MUST NOT create shared cache/read/backup permission between tenants.

**TEST-168D30E553B0A74F9AA8-R193-01 (NotRun; verifies REQ-168D30E553B0A74F9AA8-R193-01).** A/B each have raw key 7 but values 12/99, A principal reads A only. Request B via cache/cursor/backup paths under A; compare denial and absence of B count, label, bytes, existence evidence across all paths. Check no B writer or retained handle. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified selected tenant isolation across owner-specific surfaces, no shared-scope fallback..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Only two independent synthetic local instance/principal scopes, not actual tenancy service or shared cache. Match live instance/incarnation and configured permissions. Positive qualified same-scope access and denied foreign read with same display/name/key; old raw handle must not alias new instance. New explicit verification target proposal in existing samueldb-example-embedded manifest: target tenant_isolation, exact relative path ../../tests/security/tenant_isolation.rs, existing selector g1-v defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md).

**REQ-168D30E553B0A74F9AA8-R195-01.** Same-shaped handle or display name MUST not convey another local instance scope or establish cross-scope data access.

**TEST-168D30E553B0A74F9AA8-R195-01 (NotRun; verifies REQ-168D30E553B0A74F9AA8-R195-01).** NotRun: A and B independently open displayed items with PK7 values12 and99. Read A with A grant =>12, read B normally under B=>99; present A original token to B and B read under A actor => no result or B metadata. Close A and reopen distinct incarnation; old token refused. Independent instance ID, exact values and observed open/dispatch/custody traces.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Production tenant service, cache/shared backup and remote scope equivalence.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/security/tenant_isolation.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-g1-v. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-168D30E553B0A74F9AA8-R196-01.** Preserve exact approved role tests/security/tenant_isolation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-168D30E553B0A74F9AA8-R196-01 (NotRun; verifies REQ-168D30E553B0A74F9AA8-R196-01).** RV196-APPROVAL: compare exact tests/security/tenant_isolation.contract.md membership and scope VERIFY-EMBEDDED-g1-v with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Selected local implementation

Two independent scoped real local owner instances with identical fixture labels hold distinct items/7 values 12 and 99. Foreign ledger grant and foreign typed request both refuse; old closed handle cannot read; each owner closes independently. No shared tenant service, portable token, runtime credentials or cross-instance grant minting.

**REQ-168D30E553B0A74F9AA8-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-168D30E553B0A74F9AA8-R236-01 (NotRun contractual register; verifies REQ-168D30E553B0A74F9AA8-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.
