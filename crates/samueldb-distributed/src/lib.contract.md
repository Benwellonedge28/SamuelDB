---
document_id: "SDB-DOC-6CE839B303160F2AE398"
title: "Rust contract: crates/samueldb-distributed/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/lib.contract.md"
implementation_path: "crates/samueldb-distributed/src/lib.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6CE839B303160F2AE398-813FFB0E44","REQ-6CE839B303160F2AE398-6D2BA34116","REQ-6CE839B303160F2AE398-R154-01","REQ-6CE839B303160F2AE398-R154-02","REQ-6CE839B303160F2AE398-R193-01","REQ-6CE839B303160F2AE398-R195-01","REQ-6CE839B303160F2AE398-R196-01","REQ-6CE839B303160F2AE398-R196-02"]
test_ids: ["TEST-6CE839B303160F2AE398-A2E94225D0","TEST-6CE839B303160F2AE398-55116AEEF9","TEST-6CE839B303160F2AE398-83E15902D6","TEST-6CE839B303160F2AE398-R154-01","TEST-6CE839B303160F2AE398-R154-02","TEST-6CE839B303160F2AE398-R193-01","TEST-6CE839B303160F2AE398-R195-01","TEST-6CE839B303160F2AE398-R196-01","TEST-6CE839B303160F2AE398-R196-02"]
referenced_requirement_ids: ["F31","F32","F33"]
prior_document_sha256: "e7e912b3d8952eb311261c9d055fb64675c08e3581607e2e8640659dee9d52ff"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ad8725d5759b42ee057546f472c99c504afb6fe04a79b56c98ab2be67270c3a2"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6CE839B303160F2AE398-813FFB0E44","REQ-6CE839B303160F2AE398-6D2BA34116"],"dependency":["TEST-6CE839B303160F2AE398-83E15902D6"],"verification":["TEST-6CE839B303160F2AE398-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-6CE839B303160F2AE398-R154-01","test":"TEST-6CE839B303160F2AE398-R154-01","status":"NotRun"},{"requirement":"REQ-6CE839B303160F2AE398-R154-02","test":"TEST-6CE839B303160F2AE398-R154-02","status":"NotRun"},{"requirement":"REQ-6CE839B303160F2AE398-R193-01","test":"TEST-6CE839B303160F2AE398-R193-01","status":"NotRun"},{"requirement":"REQ-6CE839B303160F2AE398-R195-01","test":"TEST-6CE839B303160F2AE398-R195-01","status":"NotRun"},{"requirement":"REQ-6CE839B303160F2AE398-R196-01","test":"TEST-6CE839B303160F2AE398-R196-01","status":"NotRun"},{"requirement":"REQ-6CE839B303160F2AE398-R196-02","test":"TEST-6CE839B303160F2AE398-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact enabled source graph and supported G4/G5 profile authority remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["DIST-CUT0: D4 scoped; runtime NotRun","DT1-LEDGER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/lib.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for distributed; bind declared sibling modules (consensus, coordinator, partition, query, rebalance, recovery, routing, shard, transaction), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Distributed decision and application evidence (R078)

Advertise decision resolution, local prepared-state recovery and coherently applied observation as separate qualified capabilities scoped to participant coverage. A ready coordinator does not grant applied-result readiness to a damaged participant.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenDistributedPort takes explicit requested distributed profile, valid group/range authority and coherent provider evidence. Expose scoped status/read/submit operations independently; no publicly forged local receipt can satisfy proven cross-participant authority, and opening an inspection-only port must not start elections or write workers. Fixture missing required durability eligibility refuses distributed writes without affecting authorized offline status inspection.

## Paired interface R093 · P03

[Integration rule P03](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p03) · [Counterpart](../../../crates/samueldb-distributed/src/routing.contract.md).

P03 consumer boundary for distributed/src/routing: expose ShardMap, RoutingEpoch, MovePlan and CoordinatorRecord as phase-appropriate representations, not proof sufficient for mutation. Consume qualified route only when bound to the named optional profile and current committed owner/epoch; keep private regions from being reinterpreted as completed cross-shard effects. Drop candidate routing leases on refusal. Fixture exact current route admits to its intended owner; missing cross-shard qualification refuses rather than downgrading consistency.

## Implementation acceptance R097-STORAGE-08

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ROUTE-NOT-DECISION: expose valid current ShardMap and MovePlan publicly without ability to construct CoordinatorRecord terminal evidence from them. Current authorized route may dispatch only through named profile and owner fence; unsupported request for global-order guarantees fails before effect. Release provisional route handles after refusal, preserving any admitted act that requires original resolution.

## End-to-end schedule R102-T03-3

[Implementation schedule T03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t03) · [Step 1](../../../crates/samueldb-cluster/src/lib.contract.md#end-to-end-schedule-r102-t03-1) · [Step 2](../../../crates/samueldb-replication/src/lib.contract.md#end-to-end-schedule-r102-t03-2). Documentary acceptance only; not executed.

T03 · Step 3 of 3. Before dispatch admit the requested consistency only with the exact typed current group proof. Negative worker routing with mixed G/H fails before any public result or side effect. Control routes with independently qualified authority and closes all short-lived request borrows on success/refusal; distribution remains disabled in G1-V/D1C.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

In R102-T03 capture the requested consistency, exact group authority and whether any owner actually dispatched a fragment. Compare matching G with a mixed G/H request. Zero authorized dispatch and no emitted results or effects must both be witnessed on refusal; falling back to weaker consistency or returning parts as a strong result blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require an exact requested consistency profile and authenticated current group authority before dispatching work. Check each proposed fragment and scope against the same admitted authority, then hand only qualified work to its owner and preserve the requested result contract. Mixed-group or insufficient proof stops dispatch; never downgrade consistency or claim a strong result from a partial response.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A qualified matching group/cut and named consistency can dispatch to the authoritative path. Mixed scopes or an unavailable required participant/decision proof must not return successful stronger results from a partial fan-in. Stop or retain exact unresolved work under its own contract, release request-local handles only, and use the same original scope to resolve uncertainty rather than silently choosing another consistency.

## Master clause reconciliation R119 M18-005

[Pinned master clause M18-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L960-L960) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m18-005). Reviewed-partial; design only, runtime NotRun.

Partitioned mode needs current committed exact routing, authenticated participants, declared scopes and its named consistency before dispatch. Keep partition activation distinct from the base database facade: mixed-scope proof or unqualified coordination refuses early, rather than presenting a local result as multi-shard success or substituting eventual consistency.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

DT1 and other later distributed routes require independently checked named mode, comparable scoped membership and real downstream authority. A mixed scope must not dispatch fragments or auto-degrade consistency. The distributed facade may remain unavailable while the independently qualified volatile API operates; requalify using actual dispatch and effect observations.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Expose only exact named coordination through allowed cluster, replication, transaction, security, core, resource and error seams. Do not add a direct query, server or storage implementation dependency to produce a stronger result or effect locally. Current admission and qualified comparable proof precede dispatch; unsupported scope refuses without alternate coordination.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Under the admitted named distributed query scope, join the request to exact group G authority, then inject one fragment scoped to H with the same consistency string. Qualified G may dispatch only its own checked fragments; mixed scope yields zero authorized starts, no result and no downgraded local retry. Retain fragment route counts and independent consistency/authority dispositions before output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L27: Distributed decision and application evidence (R078) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6CE839B303160F2AE398-813FFB0E44 | 12 | requirement_group |
| REQ-6CE839B303160F2AE398-6D2BA34116 | 17 | requirement_group |
| TEST-6CE839B303160F2AE398-A2E94225D0 | 22 | evidence_group |
| TEST-6CE839B303160F2AE398-55116AEEF9 | 55 | evidence_group |
| TEST-6CE839B303160F2AE398-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: OpenDistributedPort takes explicit requested distributed profile, valid group/range authority and coherent provider evidence. Expose scoped status/read/submit operations independently; no publicly forged local receipt can satisfy proven cross-participant authority, and opening an inspection-only port must not start elections or write workers. Fixture missing required durability eligibility refuses distributed writes without affecting authorized offline status inspection. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for distributed; bind declared sibling modules (consensus, coordinator, partition, query, rebalance, recovery, routing, shard, transaction), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-6CE839B303160F2AE398-813FFB0E44, REQ-6CE839B303160F2AE398-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Expose only exact named coordination through allowed cluster, replication, transaction, security, core, resource and error seams. Do not add a direct query, server or storage implementation dependency to produce a stronger result or effect locally. Current admission and qualified comparable proof precede dispatch; unsupported scope refuses without alternate coordination.; existing IDs TEST-6CE839B303160F2AE398-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: A qualified matching group/cut and named consistency can dispatch to the authoritative path. Mixed scopes or an unavailable required participant/decision proof must not return successful stronger results from a partial fan-in. Stop or retain exact unresolved work under its own contract, release request-local handles only, and use the same original scope to resolve uncertainty rather than silently choosing another consistency. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Under the admitted named distributed query scope, join the request to exact group G authority, then inject one fragment scoped to H with the same consistency string. Qualified G may dispatch only its own checked fragments; mixed scope yields zero authorized starts, no result and no downgraded local retry. Retain fragment route counts and independent consistency/authority dispositions before output.; existing IDs TEST-6CE839B303160F2AE398-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6CE839B303160F2AE398-813FFB0E44, REQ-6CE839B303160F2AE398-6D2BA34116 and existing verification identifiers TEST-6CE839B303160F2AE398-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Distributed façade exposing qualified routing, fencing and coordination contracts.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [query.contract.md](query.contract.md) · [transaction.contract.md](transaction.contract.md).

### Normative behaviour and paired acceptance

**REQ-6CE839B303160F2AE398-R154-01.** Import MUST NOT create an activated distributed decision provider.

**TEST-6CE839B303160F2AE398-R154-01 (NotRun; verifies REQ-6CE839B303160F2AE398-R154-01).** NotRun — Minimal feature import with no configured groups yields no active commit port.

**REQ-6CE839B303160F2AE398-R154-02.** Facade MUST refuse unsupported globally consistent mode rather than silently downgrade.

**TEST-6CE839B303160F2AE398-R154-02 (NotRun; verifies REQ-6CE839B303160F2AE398-R154-02).** NotRun — request cross-group strong read without qualified cut provider; unavailable, not local-read default.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate route hints, participant prepared evidence, durable decision and strong query result at façade. Do not expose constructors that turn local commit/term metadata into global terminal. Unsupported local profile refuses before coordinator, cluster or replication access.

Readiness: targeted design refinement only. Exact enabled source graph and supported G4/G5 profile authority remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md).

**REQ-6CE839B303160F2AE398-R193-01.** Distributed facade MUST make unsupported strong/global modes inert and require authority-owned decision evidence for exposed outcomes.

**TEST-6CE839B303160F2AE398-R193-01 (NotRun; verifies REQ-6CE839B303160F2AE398-R193-01).** Request global linearizable read under local G1-V with cached route and successful local result; no multi-group calls, no fabricated global consistency.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact enabled source graph and supported G4/G5 profile authority remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose inert exact participation merge, terminal evidence transition and range-route predicates only, no distributed operation or authenticated proof.

Scoped only to DT1-LEDGER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Expose inert range-shape, movement phase and exact complete query coverage fixtures only; no actual topology owner, migration or global query.

Scoped only to DIST-CUT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [192-distributed-durable-decision-fencing.md](../../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md) · [42-elastic-sharding-and-distributed-query.md](../../../docs/implementation/42-elastic-sharding-and-distributed-query.md).

**REQ-6CE839B303160F2AE398-R195-01.** DT1 fixture facade MUST not perform prepare, consensus, commit, topology update or strong read. Additionally: Cutover model facade MUST not return live writer route or query rows from coverage candidate.

**TEST-6CE839B303160F2AE398-R195-01 (NotRun; verifies REQ-6CE839B303160F2AE398-R195-01).** DTM-01 candidate complete prepare set creates no real Commit; scope mismatch held. Additionally: DC0-01–03 candidate only; no publication or result release.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DIST-CUT0; DT1-LEDGER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6CE839B303160F2AE398-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6CE839B303160F2AE398-R196-01 (NotRun; verifies REQ-6CE839B303160F2AE398-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/lib.contract.md membership and scope DIST-CUT0; DT1-LEDGER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. dt1-ledger0-reference -> tests/fault/distributed_prepared_recovery.rs (relative ../../../tests/fault/distributed_prepared_recovery.rs); dist-cut0-reference -> tests/integration/distributed_consistency.rs (relative ../../../tests/integration/distributed_consistency.rs).

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [distributed_prepared_recovery.contract.md](../../../tests/fault/distributed_prepared_recovery.contract.md) · [distributed_consistency.contract.md](../../../tests/integration/distributed_consistency.contract.md).

**REQ-6CE839B303160F2AE398-R196-02.** crates/samueldb-distributed/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-6CE839B303160F2AE398-R196-02 (NotRun; verifies REQ-6CE839B303160F2AE398-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/fault/distributed_prepared_recovery.contract.md, tests/integration/distributed_consistency.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-6CE839B303160F2AE398-R235-01.** Default-off disjoint DT1-LEDGER0 and DIST-CUT0 exact source selectors and private registered unit attachments; union refused. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-6CE839B303160F2AE398-R235-01 (NotRun in design; verifies REQ-6CE839B303160F2AE398-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
