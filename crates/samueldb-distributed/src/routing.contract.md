---
document_id: "SDB-DOC-ABD35F4588104844B567"
title: "Rust contract: crates/samueldb-distributed/src/routing.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/routing.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/routing.contract.md"
implementation_path: "crates/samueldb-distributed/src/routing.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-ABD35F4588104844B567-813FFB0E44","REQ-ABD35F4588104844B567-6D2BA34116","REQ-ABD35F4588104844B567-R154-01","REQ-ABD35F4588104844B567-R154-02","REQ-ABD35F4588104844B567-R165-01","REQ-ABD35F4588104844B567-R193-01","REQ-ABD35F4588104844B567-R195-01","REQ-ABD35F4588104844B567-R196-01"]
test_ids: ["TEST-ABD35F4588104844B567-A2E94225D0","TEST-ABD35F4588104844B567-E3C1872F0A","TEST-ABD35F4588104844B567-D7459C4D65","TEST-ABD35F4588104844B567-R154-01","TEST-ABD35F4588104844B567-R154-02","TEST-ABD35F4588104844B567-R165-01","TEST-ABD35F4588104844B567-R193-01","TEST-ABD35F4588104844B567-R195-01","TEST-ABD35F4588104844B567-R196-01"]
referenced_requirement_ids: ["F31","F32","F33"]
prior_document_sha256: "53c5f1678d882e811d6cc1f258c78261a45c56d9b516eebab9f2a0442f9504e9"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f39ebb03bf8867831cb293135586d092c40e703d032ff213e1690200166b1433"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-ABD35F4588104844B567-813FFB0E44","REQ-ABD35F4588104844B567-6D2BA34116"],"dependency":["TEST-ABD35F4588104844B567-D7459C4D65"],"verification":["TEST-ABD35F4588104844B567-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-ABD35F4588104844B567-R154-01","test":"TEST-ABD35F4588104844B567-R154-01","status":"NotRun"},{"requirement":"REQ-ABD35F4588104844B567-R154-02","test":"TEST-ABD35F4588104844B567-R154-02","status":"NotRun"},{"requirement":"REQ-ABD35F4588104844B567-R165-01","test":"TEST-ABD35F4588104844B567-R165-01","status":"NotRun"},{"requirement":"REQ-ABD35F4588104844B567-R193-01","test":"TEST-ABD35F4588104844B567-R193-01","status":"NotRun"},{"requirement":"REQ-ABD35F4588104844B567-R195-01","test":"TEST-ABD35F4588104844B567-R195-01","status":"NotRun"},{"requirement":"REQ-ABD35F4588104844B567-R196-01","test":"TEST-ABD35F4588104844B567-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact map publication and authenticated redirect/successor evidence schema remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["DT1-LEDGER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/routing.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/routing.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed operand/range, requested map epoch and authoritative shard map → scoped owner plan or versioned redirect.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate comparator and consistent half-open range coverage, and require current owner check at execution, not merely at route selection.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleEpoch or UnknownRange makes no local owner fallback or inferred write.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cache epoch 7, publish move to epoch 8, and assert old owner's epoch-7 request cannot commit or be silently redirected for execution.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact stale reads across topology changes (R071)

ReplicaSnapshot admits live serving permission separately from historical data coordinates. Pin current map epoch, group/store incarnation, exact range coverage and endpoint generation. Map change invalidates the old route cursor without translation. A fresh same-cut request only uses a separately authorized history source under current topology and policy.

## Exact ownership through movement and replication (R081)

Compare authorization, domain and comparator before dividing a half-open request into ordered exact nonoverlapping subranges under one committed map. At split p, p belongs only to the right when both ranges are admitted; an empty range owns no point. Redirect is evidence for re-resolution, not a write acknowledgment or permission to reuse a stale write token.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input authorized operation, canonical scope and pinned route epoch; output dispatch token binding exact owner and incarnation, or stale refusal. Revalidate the token against the applicable authority boundary immediately before effectful handoff. Release not-dispatched grants on mismatch; after a possible handoff resolve the original operation before re-routing. Fixture a delayed old route after split cannot mutate the successor even when the destination node ID is unchanged.

## Paired interface R089 · T08

[Integration rule T08](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t08) · [Counterpart](../../../crates/samueldb-distributed/src/coordinator.contract.md).

T08 producer for samueldb-distributed/src/coordinator: communicate exact range owner generation and scoped route hint; pin original coordinator identity on authorized Begin. Hints for redirect preserve the original home and cannot propose a second durable operation after possible dispatch. Fixture network with stale route to another authoritative-looking group must return lack of current evidence, not retrofit enrollment.

## Paired interface R093 · P03

[Integration rule P03](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p03) · [Counterpart](../../../crates/samueldb-distributed/src/lib.contract.md).

P03 provider counterpart to distributed/src/lib: map authorized canonical key scope under the pinned qualified routing map, validate exact owner and incarnation, then provide the dispatch context to the façade. Recheck fence at effectful handoff; revoke undelivered grants after route change and preserve original identities for possibly delivered work. Fixture route created before split cannot dispatch to old owner after cutover even when the new route has the same node address.

## Implementation acceptance R095-ROOT-17

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-17. Bind Begin(Q) to scope and committed coordinator lineage C with exact participant-set digest. After possible dispatch provide stale nearest-group hint to D, despite its responsive leader. No Begin at D and retain C-resolution identity; an independently established successor of C can answer original receipt. Distinguish local receiver pre-effect refusal from any claimed global outcome.

## End-to-end schedule R098-T04-1

[Implementation schedule T04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t04) · [Step 2](../../../crates/samueldb-distributed/src/coordinator.contract.md#end-to-end-schedule-r098-t04-2) · [Step 3](../../../crates/samueldb-distributed/src/recovery.contract.md#end-to-end-schedule-r098-t04-3). Documentary acceptance only; not executed.

T04 · Step 1 of 3, freeze ranges and home. Fixture groups own [0,5) and [5,10), exact typed key 5 maps to second only. Bind original operation K to logical coordinator C with exact roster before possible dispatch. Pause before second participant prepare and present a route hint naming a different home D; routing may record hint but may not submit new Begin or substitute a later placement cut.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T04 independently calculate half-open range membership at key 5 and preserve originally enrolled coordinator home. Offer a responsive redirect after enrollment; inspect real participant commands, not just the routing selection message. Key 5 belongs only to [5,10), and a redirect cannot replace coordinator authority or create a new participant set for the admitted transaction.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume the exact committed range map and enrolled-home witness supplied by the authoritative topology and transaction owners. Validate half-open coverage and target scope before returning a route candidate. A proposed map, transport redirect or discovery result is not an authority transfer; after enrollment, missing home proof preserves original coordination instead of electing a responsive substitute.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A qualified committed range map with exact enrolled home may route within the declared scope; an uncovered range or stale scope refuses rather than using a nearby target. A responsive redirect can't replace an already enrolled transaction's authoritative coordinator. Release the attempt's discovery/route work and retry only against refreshed applicable mapping or the same enrolled verified home.

## Master clause reconciliation R118 M19-018

[Pinned master clause M19-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L992-L992) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-018). Reviewed-partial; design only, runtime NotRun.

Represent range ownership as exact nonoverlapping half-open spans over the same qualified comparator. At boundary 5, key 5 in [0,5) and [5,10) must select only the second owner. Coverage gap, stale successor or transport redirect is not matching routing proof; reconcile topology before any new admission and never change an already enrolled transaction's home.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Qualified later sharding requires exact half-open range authority and original enrolled home retained despite redirect. Check boundary-key assignment and no wrong-owner dispatch from a stale candidate independently. Until route/comparable topology evidence passes, keep affected distributed requests refused rather than silently routing to a reachable substitute.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use committed topology from cluster and the precise scoped enrollment evidence of the transaction authority; protocol redirects are received as bounded inputs, not a new direct dependency or a new scope decision. A route candidate cannot replace original coordinator home or bypass valid placement. Wrong or incomparable topology blocks dispatch until the actual owning map resolves.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DF06: Freeze a routing generation covering two adjacent half-open intervals [0,5), [5,9). Route 4 to A, 5 to B; rerun after generation replacement with no transfer proof for an existing continuation. Preserve the independent interval oracle and route admissions: no mixed generation, silent redispatch of the continuation or duplicate boundary key.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L99: literal candidate | Review context |
| Determinism | L39: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-ABD35F4588104844B567-813FFB0E44 | 12 | requirement_group |
| REQ-ABD35F4588104844B567-6D2BA34116 | 17 | requirement_group |
| TEST-ABD35F4588104844B567-A2E94225D0 | 22 | evidence_group |
| TEST-ABD35F4588104844B567-E3C1872F0A | 65 | evidence_group |
| TEST-ABD35F4588104844B567-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: Input authorized operation, canonical scope and pinned route epoch; output dispatch token binding exact owner and incarnation, or stale refusal. Revalidate the token against the applicable authority boundary immediately before effectful handoff. Release not-dispatched grants on mismatch; after a possible handoff resolve the original operation before re-routing. Fixture a delayed old route after split cannot mutate the successor even when the destination node ID is unchanged. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate comparator and consistent half-open range coverage, and require current owner check at execution, not merely at route selection.; existing IDs REQ-ABD35F4588104844B567-813FFB0E44, REQ-ABD35F4588104844B567-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Use committed topology from cluster and the precise scoped enrollment evidence of the transaction authority; protocol redirects are received as bounded inputs, not a new direct dependency or a new scope decision. A route candidate cannot replace original coordinator home or bypass valid placement. Wrong or incomparable topology blocks dispatch until the actual owning map resolves.; existing IDs TEST-ABD35F4588104844B567-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R113; L82: A qualified committed range map with exact enrolled home may route within the declared scope; an uncovered range or stale scope refuses rather than using a nearby target. A responsive redirect can't replace an already enrolled transaction's authoritative coordinator. Release the attempt's discovery/route work and retry only against refreshed applicable mapping or the same enrolled verified home. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: R133-DF06: Freeze a routing generation covering two adjacent half-open intervals [0,5), [5,9). Route 4 to A, 5 to B; rerun after generation replacement with no transfer proof for an existing continuation. Preserve the independent interval oracle and route admissions: no mixed generation, silent redispatch of the continuation or duplicate boundary key.; existing IDs TEST-ABD35F4588104844B567-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-ABD35F4588104844B567-813FFB0E44, REQ-ABD35F4588104844B567-6D2BA34116 and existing verification identifiers TEST-ABD35F4588104844B567-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed range and requested epoch to authoritative scoped owner plan or versioned redirect.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [shard.contract.md](shard.contract.md) · [partition.contract.md](partition.contract.md).

### Normative behaviour and paired acceptance

**REQ-ABD35F4588104844B567-R154-01.** Routing MUST reject stale epoch for mutation admission, rather than silent write redirect.

**TEST-ABD35F4588104844B567-R154-01 (NotRun; verifies REQ-ABD35F4588104844B567-R154-01).** NotRun — Client uses epoch 22 after move to 23; old group cannot execute the write.

**REQ-ABD35F4588104844B567-R154-02.** Routing MUST keep returned ownership scoped to typed range and tenant.

**TEST-ABD35F4588104844B567-R154-02 (NotRun; verifies REQ-ABD35F4588104844B567-R154-02).** NotRun — Request tenant A key 5 against tenant B cached map at same epoch; deny, no owner leakage.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [partition.contract.md](partition.contract.md) · [membership.contract.md](../../samueldb-cluster/src/membership.contract.md) · [transaction.contract.md](transaction.contract.md).

**REQ-ABD35F4588104844B567-R165-01.** MUST bind each request to the original scoped route generation with the appropriate membership/topology basis. A stale route cannot silently reissue a mutation to a different owner or choose a new operation key; preserve unknown state for owner resolution.

**TEST-ABD35F4588104844B567-R165-01 (NotRun; verifies REQ-ABD35F4588104844B567-R165-01).** NotRun: Move a synthetic range from owner A to B after a possible A admission and lose the reply. A retry reaching B must not apply a new request; resolve original scoped identity or report unknown without exposing other ranges.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Route cache is advisory and keyed by map generation and exact range descriptor. New operation requires current authorized routing epoch; existing submitted operation follows its bound logical decision home through authenticated successors. Stale redirect can't mutate the operation home.

Readiness: targeted design refinement only. Exact map publication and authenticated redirect/successor evidence schema remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md).

**REQ-ABD35F4588104844B567-R193-01.** Routing MUST use same logical coordinator for resolution and never turn stale endpoint failure into new Begin elsewhere.

**TEST-ABD35F4588104844B567-R193-01 (NotRun; verifies REQ-ABD35F4588104844B567-R193-01).** Begin under C/E then receive redirect to different coordinator D while transport lost; resolve at authenticated successor of C only, or hold Unknown.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact map publication and authenticated redirect/successor evidence schema remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Separate current route validation for new admission from original logical home for submitted K; a hint never changes immutable identity, foreign/stale successor evidence unresolved.

Scoped only to DT1-LEDGER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [192-distributed-durable-decision-fencing.md](../../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-ABD35F4588104844B567-R195-01.** Router model MUST not replace original decision home on stale/foreign redirect.

**TEST-ABD35F4588104844B567-R195-01 (NotRun; verifies REQ-ABD35F4588104844B567-R195-01).** DTM-02/06 stale redirect to D for original C cannot authorize new Begin.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/routing.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DT1-LEDGER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-ABD35F4588104844B567-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/routing.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-ABD35F4588104844B567-R196-01 (NotRun; verifies REQ-ABD35F4588104844B567-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/routing.contract.md membership and scope DT1-LEDGER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-ABD35F4588104844B567-R235-01.** Exact original logical-home, scope/incarnation/epoch hint comparison, no rerouting original operation. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-ABD35F4588104844B567-R235-01 (NotRun in design; verifies REQ-ABD35F4588104844B567-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
