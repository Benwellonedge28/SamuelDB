---
document_id: "SDB-DOC-90B1986025FB8AC4F03C"
title: "Rust contract: tests/integration/security_isolation.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 216
status: "draft"
implementation_status: "local-scoped-candidate"
component: "tests/integration/security_isolation.rs"
contract_level: 5
design_path: "tests/integration/security_isolation.contract.md"
implementation_path: "tests/integration/security_isolation.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-90B1986025FB8AC4F03C-813FFB0E44","REQ-90B1986025FB8AC4F03C-6D2BA34116","REQ-90B1986025FB8AC4F03C-R154-01","REQ-90B1986025FB8AC4F03C-R154-02","REQ-90B1986025FB8AC4F03C-R193-01","REQ-90B1986025FB8AC4F03C-R195-01","REQ-90B1986025FB8AC4F03C-R196-01","REQ-90B1986025FB8AC4F03C-R216-01"]
test_ids: ["TEST-90B1986025FB8AC4F03C-A2E94225D0","TEST-90B1986025FB8AC4F03C-275DA258E8","TEST-90B1986025FB8AC4F03C-5A1D7819C5","TEST-90B1986025FB8AC4F03C-R154-01","TEST-90B1986025FB8AC4F03C-R154-02","TEST-90B1986025FB8AC4F03C-R193-01","TEST-90B1986025FB8AC4F03C-R195-01","TEST-90B1986025FB8AC4F03C-R196-01","TEST-90B1986025FB8AC4F03C-R216-01"]
referenced_requirement_ids: ["F21","F23","F70","F82"]
prior_document_sha256: "18b54b3879f91acf244c176f695883a859bca31c0146992a4b0b387ee13dce78"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f145e106d3e426c36fc3a46184a4928be59650d3ecc7fc0715866ceb49900555"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-90B1986025FB8AC4F03C-813FFB0E44","REQ-90B1986025FB8AC4F03C-6D2BA34116"],"dependency":["TEST-90B1986025FB8AC4F03C-5A1D7819C5"],"verification":["TEST-90B1986025FB8AC4F03C-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-90B1986025FB8AC4F03C-R154-01","test":"TEST-90B1986025FB8AC4F03C-R154-01","status":"NotRun"},{"requirement":"REQ-90B1986025FB8AC4F03C-R154-02","test":"TEST-90B1986025FB8AC4F03C-R154-02","status":"NotRun"},{"requirement":"REQ-90B1986025FB8AC4F03C-R193-01","test":"TEST-90B1986025FB8AC4F03C-R193-01","status":"NotRun"},{"requirement":"REQ-90B1986025FB8AC4F03C-R195-01","test":"TEST-90B1986025FB8AC4F03C-R195-01","status":"NotRun"},{"requirement":"REQ-90B1986025FB8AC4F03C-R196-01","test":"TEST-90B1986025FB8AC4F03C-R196-01","status":"NotRun"},{"requirement":"REQ-90B1986025FB8AC4F03C-R216-01","test":"TEST-90B1986025FB8AC4F03C-R216-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"AUTH1 and selected plan/cursor/cache/restore scope gates each independently qualified."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Other profile permission gates, cache, restore, share and hosted tenant isolation"}
approved_design_scopes: ["VERIFY-EMBEDDED-q0-reference: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/security_isolation.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/security_isolation.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../docs/implementation/features/F21.md), [F23](../../docs/implementation/features/F23.md), [F70](../../docs/implementation/features/F70.md), [F82](../../docs/implementation/features/F82.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Cross-feature tenancy and high-scope denial verification: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Plan/cursor/restore and share routes cannot expose another tenant or stale authorized batches.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Redacted signed evidence without private linkage (R077)

For private singleton audit yes/no, outward projected field classes and allowed statuses match and no exposed field deterministically depends on secret bit; vary fresh opaque IDs. Another audience cannot resolve receipt. Tampering fails signature. Rotate projection signer and verify earlier permitted envelope without gaining private linkage.

## Derived export custody and destination proof (R078)

Allow destination disk yet prohibit remote unwrap, then change the target alias after placement evidence. Both must refuse before data movement. Permit transcript-only and verify no attached source ref/key/thumbnail. Revoke accepted review or rotate key before manifest seal; no public export and pending cleanup remains charged.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Stage paired ordinary authorized reads with identical logical identifiers in two synthetic per-tenant scopes, then swap a cached projection provenance. A rebind must refuse foreign provenance, not reconstruct an answer from hidden cache state. Independent positive authorized balanced control avoids always-deny success; emit scope and outcome classes, never foreign payload.

## Paired interface R092 · V12

[Integration rule V12](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v12) · [Counterpart](../../tests/security/malformed_inputs.contract.md).

V12 separation half paired with malformed_inputs: independently choose scopes A/B and qualified exact frame family. A complete frame permits operations only in admitted A envelope; synthetically incomplete same-family frame in B produces no dispatch and may not reuse prior A parse/session side facts. Positive B control authenticates B and runs only its allowed complete request. Emit scope binding and structural verdict separately.

## Implementation acceptance R097-TESTS-16

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D16 positive: A and B each hold private exact cursor; use same logical key K and distinct values. B's admitted result remains unchanged when A cursor is revoked during private next-page staging. Negative foreign replay of A token under B never rebinds to B records or reports A's hidden availability. Release stale staging/grants and record separate per-scope effect and disclosure counters.

## End-to-end schedule R101-V06-2

[Implementation schedule V06](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v06) · [Step 1](../../tests/integration/multimodal_qualification.contract.md#end-to-end-schedule-r101-v06-1) · [Step 3](../../tests/security/tenant_isolation.contract.md#end-to-end-schedule-r101-v06-3). Documentary acceptance only; not executed.

V06 controlled fault: pause A's governed derived representation after private staging, revoke A output before publication, and concurrently drive B's admitted independent original read. No A derived payload or cursor; B original read remains unchanged and creates no inference. Retain A pinned charge until children drain; never borrow B's current scope to complete A. NotRun.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-V06-2 retain exact synthetic media/security target, two scoped revision handles and independent processor/publication counters. Show A's revocation reached after staging but before release, with no A payload/cursor while B's original-read output remains unchanged and B invokes no processor. Missing authority ordering, receiver or child-drain charge witness is Incomplete; equal image bytes across scopes never supply shared authority.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Enable synthetic A/B test only after samueldb-security/src/authorization.rs and samueldb-security/src/policy_fence.rs provide independent scope admission and final release checks, plus exact in-scope evidence/processor fixtures. Stage A, revoke A, independently release B and compare receiver outputs. Privacy/security reviewer consumes per-scope dispatch and retention facts; absent scoped metering or release observation blocks measured isolation claim.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R101-V06-2: revoke A before approved publication while B's independent original read continues; A-stage egress, inferred processor call from B read or cross-scope borrow is reached Fail. Missing revoke/egress/drain observation is Incomplete, not proven noninterference. Keep per-scope fixture/counters bounded, drain A's children before charge release, rerun fresh authorized A/B under identical independent headroom.

## Master clause reconciliation R120 M50-009

[Pinned master clause M50-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2989-L2989) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m50-009). Reviewed-partial; design only, runtime NotRun.

Treat independent security review and concrete scope controls as separate release evidence. At the same target and provider tuple, compare authorized B observation under A allowed/revoked and refuse qualification if required current scope/egress review disposition is absent. Passing synthetic negative path does not approve threat-model or supply-chain review; capture actual effect evidence and reviewer ownership separately.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later governed AUTH1/multimodal or cross-scope safety proof, distinct from narrow synthetic G1-V handle denial. Security authority must prove current grant and publication fences along with actual scoped receiver and independent headroom. Missing overlap or drain observations mark Incomplete, never universal confidentiality. Requalify affected provider/current policy changes and preserve denial/no-dispatch semantics, not implicitly shared scope.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Drive admitted scoped checks only through samueldb-security/src/authorization.rs and samueldb-security/src/policy_fence.rs against synthetic distinct grants; test receiver may separately count unauthorized egress and work drain. Never directly read another scope's cache/backing storage to construct ordinary result. Missing current fence or scope/receiver evidence leaves Incomplete and no claimed isolation; blocked scope cannot borrow other's permission.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR23 fixture: synthetic A privately stages approved derived output, then loses current publish rights while separately entitled B reads original. Independent egress count zero for A and unchanged B result/zero processor creation; release A resource only after own child drain. Retain scoped policy epoch, receiver evidence and per-scope charges. No inference of general timing noninterference. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/security_isolation.rs | Review section |
| Concurrency | L1: Rust contract: tests/integration/security_isolation.rs | Review section |
| Scalability | L13: literal candidate | Review context |
| Determinism | L63: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: tests/integration/security_isolation.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L27: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L1: Rust contract: tests/integration/security_isolation.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-90B1986025FB8AC4F03C-813FFB0E44 | 12 | requirement_group |
| REQ-90B1986025FB8AC4F03C-6D2BA34116 | 17 | requirement_group |
| TEST-90B1986025FB8AC4F03C-A2E94225D0 | 22 | evidence_group |
| TEST-90B1986025FB8AC4F03C-275DA258E8 | 59 | evidence_group |
| TEST-90B1986025FB8AC4F03C-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: Stage paired ordinary authorized reads with identical logical identifiers in two synthetic per-tenant scopes, then swap a cached projection provenance. A rebind must refuse foreign provenance, not reconstruct an answer from hidden cache state. Independent positive authorized balanced control avoids always-deny success; emit scope and outcome classes, never foreign payload. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-90B1986025FB8AC4F03C-813FFB0E44, REQ-90B1986025FB8AC4F03C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Drive admitted scoped checks only through samueldb-security/src/authorization.rs and samueldb-security/src/policy_fence.rs against synthetic distinct grants; test receiver may separately count unauthorized egress and work drain. Never directly read another scope's cache/backing storage to construct ordinary result. Missing current fence or scope/receiver evidence leaves Incomplete and no claimed isolation; blocked scope cannot borrow other's permission.; existing IDs TEST-90B1986025FB8AC4F03C-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: R101-V06-2: revoke A before approved publication while B's independent original read continues; A-stage egress, inferred processor call from B read or cross-scope borrow is reached Fail. Missing revoke/egress/drain observation is Incomplete, not proven noninterference. Keep per-scope fixture/counters bounded, drain A's children before charge release, rerun fresh authorized A/B under identical independent headroom. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: WR23 fixture: synthetic A privately stages approved derived output, then loses current publish rights while separately entitled B reads original. Independent egress count zero for A and unchanged B result/zero processor creation; release A resource only after own child drain. Retain scoped policy epoch, receiver evidence and per-scope charges. No inference of general timing noninterference. NotRun.; existing IDs TEST-90B1986025FB8AC4F03C-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-90B1986025FB8AC4F03C-813FFB0E44, REQ-90B1986025FB8AC4F03C-6D2BA34116 and existing verification identifiers TEST-90B1986025FB8AC4F03C-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic tenant isolation harness observes cross-feature plan/cursor/restore/share channels under exact subject and live policy gates.

Controlling and related design paths: [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) · [share_grant.contract.md](../../crates/samueldb-security/src/share_grant.contract.md) · [policy_fence.contract.md](../../crates/samueldb-security/src/policy_fence.contract.md).

### Normative behaviour and paired acceptance

**REQ-90B1986025FB8AC4F03C-R154-01.** Opaque plan/cursor evidence MUST NOT allow cross-tenant reuse or existence disclosure.

**TEST-90B1986025FB8AC4F03C-R154-01 (NotRun; verifies REQ-90B1986025FB8AC4F03C-R154-01).** NotRun: Create cursor for tenant A and present same opaque value to tenant B; assert zero rows, no private metadata and no backing-resource lease.

**REQ-90B1986025FB8AC4F03C-R154-02.** Stale tenant share release MUST NOT pass after revocation or restore-derived authority.

**TEST-90B1986025FB8AC4F03C-R154-02 (NotRun; verifies REQ-90B1986025FB8AC4F03C-R154-02).** NotRun: Stage eligible batch for A then revoke release; attempt use of retained restore descriptor as grant; assert zero output, no new transfer and original authoritative records preserved.

### Applicability and remaining decisions

Harness exercises isolated identities, not production access.

**Open before D4:** Actual tenant control, cursor/restore/share policy fencing unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use distinct tenant and object identities even where display names match; compare released payload and metadata separately. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F21.md](../../docs/implementation/features/F21.md) · [F23.md](../../docs/implementation/features/F23.md) · [F70.md](../../docs/implementation/features/F70.md) · [F82.md](../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-90B1986025FB8AC4F03C-R193-01.** A stale scope MUST not expose row data or confidential existence metadata via cursor, cache or restore.

**TEST-90B1986025FB8AC4F03C-R193-01 (NotRun; verifies REQ-90B1986025FB8AC4F03C-R193-01).** Tenant A and B have displayed db same, key 7 with different values. Cache A result, then request B under A session and separately revoke A before continuation. Compare both denied observations to approved nondisclosure policy, zero unauthorized result rows and restore writer access. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** AUTH1 and selected plan/cursor/cache/restore scope gates each independently qualified..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Only Q0 local original Read and grant-field fencing. Same public host/owner adapter; request projection authorized on pinned source, distinct unrelated field excluded. No cross-tenant transport, cache hits, backup or restore in this profile. Compare exact projection and hidden metadata absence independently. New explicit verification target proposal in existing samueldb-example-embedded manifest: target security_isolation, exact relative path ../../tests/integration/security_isolation.rs, existing selector q0-reference defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) · [policy_barrier.contract.md](../../crates/samueldb-query/src/execution/policy_barrier.contract.md).

**REQ-90B1986025FB8AC4F03C-R195-01.** Q0 request MUST authorize exact relation/action, predicate and projected fields before opening scan; complete private source proves no release authority without current guard.

**TEST-90B1986025FB8AC4F03C-R195-01 (NotRun; verifies REQ-90B1986025FB8AC4F03C-R195-01).** NotRun: immutable relation row key7, visible field12, hidden field99. A authorized visible field projects exact [12] from original read. Request hidden field as predicate even with visible projection and only visible grant => denied, no ordinary empty/complete result and no scan opening. Change current scope after staging visible result and before transfer => no publication. Independent field-ID list and owner counter/terminal evidence.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Other profile permission gates, cache, restore, share and hosted tenant isolation.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/integration/security_isolation.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-q0-reference. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-90B1986025FB8AC4F03C-R196-01.** Preserve exact approved role tests/integration/security_isolation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-90B1986025FB8AC4F03C-R196-01 (NotRun; verifies REQ-90B1986025FB8AC4F03C-R196-01).** RV196-APPROVAL: compare exact tests/integration/security_isolation.contract.md membership and scope VERIFY-EMBEDDED-q0-reference with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 216 — approved static local Q0 owner integration candidate

This verification target exercises an actual statically reviewed Q0 host with independent Registry, native Memory, exact owner-approved Query executor and genuine typed Relation rows. It owns independent assertions, not authority or an implementation substitute. Ordered primary key, explicit projection and predicate/implicit primary-order permissions are distinct. No ordinary Scan/AllMain default may confer field roles. Exact current, historical, and independently repeated attempts retain independent charges; foreign ledger refuses before result; each rejected or disposed result restores prior held capacity. No role leakage is accepted from false branches. Fixed fixture bounds are not semantic limits. No serialized protocol, protected mode or external credential claim.

**REQ-90B1986025FB8AC4F03C-R216-01.** MUST Exercise explicit Q0 field/order/predicate grants using real one-owner assembly and exact charged result custody.

**TEST-90B1986025FB8AC4F03C-R216-01 (NotRun; verifies REQ-90B1986025FB8AC4F03C-R216-01).** Run five named local cases with exact independent oracles and source-bound prerequisites; no broader certification.

**Independent local execution evidence (Pass, scoped to actual named checks only):** Actual local named tests passed: q0_real_owner_exact_order_pinned_cut_and_independent_charged_attempts (out-of-order keys, old F3 result [10,20], current F4 result [10,20,30], second same-Read attempt, foreign ledger and denied primary projection, full cleanup); q0_scan_and_all_main_without_q0_policy_are_denied; q0_projection_does_not_imply_predicate_authority (including unreachable false right branch); q0_predicate_does_not_imply_primary_order_authority; q0_invalid_typed_predicate_precedes_member_resource_refusal (authorized Integer compared to Boolean with 20,000 bound against configured 100,000 member acquisition returns InvalidValue; identical funded metadata but valid expression returns ResourceExhausted; independent fully funded request succeeds [10,20,30], all exact held restored). Ordinary typed Get succeeds independently. Actual native denied results and exact held restoration evidenced; source ordering before physical member open reviewed, but no independent provider-member-call counter captured. Broader tenant isolation, policy mutation, protected systems and hosted security remain NotRun.
