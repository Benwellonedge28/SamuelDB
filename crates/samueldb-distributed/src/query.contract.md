---
document_id: "SDB-DOC-1F2B23C0EB2A8C2142E5"
title: "Rust contract: crates/samueldb-distributed/src/query.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/query.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/query.contract.md"
implementation_path: "crates/samueldb-distributed/src/query.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1F2B23C0EB2A8C2142E5-C6867AC191","REQ-1F2B23C0EB2A8C2142E5-7DB322AFFE","REQ-1F2B23C0EB2A8C2142E5-R154-01","REQ-1F2B23C0EB2A8C2142E5-R154-02","REQ-1F2B23C0EB2A8C2142E5-R193-01","REQ-1F2B23C0EB2A8C2142E5-R195-01","REQ-1F2B23C0EB2A8C2142E5-R196-01"]
test_ids: ["TEST-1F2B23C0EB2A8C2142E5-1190F25CA0","TEST-1F2B23C0EB2A8C2142E5-C5E10E3BB0","TEST-1F2B23C0EB2A8C2142E5-73CFC5ACB1","TEST-1F2B23C0EB2A8C2142E5-R154-01","TEST-1F2B23C0EB2A8C2142E5-R154-02","TEST-1F2B23C0EB2A8C2142E5-R193-01","TEST-1F2B23C0EB2A8C2142E5-R195-01","TEST-1F2B23C0EB2A8C2142E5-R196-01"]
referenced_requirement_ids: ["F31","F32","F33","P022","P026"]
prior_document_sha256: "245e862a488cfdef0484eba71d35c7e5a931236b5a34a1d28bd37b71c830b902"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "45fb25a1a68fa6b5e4c41df1f213b7f409d69e0d6d336982917ca27ef4e86792"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1F2B23C0EB2A8C2142E5-C6867AC191","REQ-1F2B23C0EB2A8C2142E5-7DB322AFFE"],"dependency":["TEST-1F2B23C0EB2A8C2142E5-73CFC5ACB1"],"verification":["TEST-1F2B23C0EB2A8C2142E5-73CFC5ACB1"]}}
paired_requirement_tests: [{"requirement":"REQ-1F2B23C0EB2A8C2142E5-R154-01","test":"TEST-1F2B23C0EB2A8C2142E5-R154-01","status":"NotRun"},{"requirement":"REQ-1F2B23C0EB2A8C2142E5-R154-02","test":"TEST-1F2B23C0EB2A8C2142E5-R154-02","status":"NotRun"},{"requirement":"REQ-1F2B23C0EB2A8C2142E5-R193-01","test":"TEST-1F2B23C0EB2A8C2142E5-R193-01","status":"NotRun"},{"requirement":"REQ-1F2B23C0EB2A8C2142E5-R195-01","test":"TEST-1F2B23C0EB2A8C2142E5-R195-01","status":"NotRun"},{"requirement":"REQ-1F2B23C0EB2A8C2142E5-R196-01","test":"TEST-1F2B23C0EB2A8C2142E5-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact global coherent-cut protocol and result merge/accounting semantics remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["DIST-CUT0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/query.rs

**Revision 045 P026:** [Candidate refinement](../../../docs/implementation/273-p026-distributed-read-only.md). Existing authority remains controlling.

**Revision 042 P022:** [Candidate refinement](../../../docs/implementation/215-p022-distributed-snapshot-frontier.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/query.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed query fragments, scoped snapshot requirement and routing map → exact qualified merged result with terminal completeness.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind source frontier and fragment attempt, reject incompatible distributed cuts, and deduplicate transport retries without losing identical legitimate rows.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Incomplete or UnsupportedFrontier cannot be returned as complete strong result.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Return two equal rows from different committed inputs and replay one fragment attempt; preserve two rows, then show explicit incomplete terminal on shard loss.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact stale reads across topology changes (R071)

Guard every unpublished page, retry/replay response and success terminal at release with exact stale-read cut/schema, current route identity, scope and applied-view pin. A stale topology check discards unpublished buffers and terminates incomplete after any earlier page; do not replan or splice behind that cursor. Cache hits carry the same scope and route proof.

## Per-source shard copy convergence (R077)

CopyAppliedAck and verified private candidate state do not satisfy normal read wait, including exact historical lookup. Resolve only authorized published lineage and current route proof; no pre-map reads from target stages.

## Exact ownership through movement and replication (R081)

Bind each admitted fragment to exact snapshot witness, authorized projection and assigned coverage. Accept retransmission only when fragment identity, ordinal and canonical content match; equal projected rows from disjoint occurrences remain distinct. A stale route before any fragment publication may be resolved at the same cut, but partial or pending coverage cannot become complete via LIMIT or comparison of row counts.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input one coherent authorized certified cut and bounded fragment specifications; output complete typed fragments bound to that cut or operation failure. Freeze route, source cut, output contract and scope before starting workers; validate each completed fragment and aggregate only proven complete coverage. Cancel and drain unfinished workers before returning owned credits and pins. A healthy shard cannot substitute a more recent head for a timed-out shard in a certified read.

## Paired interface R092 · R10

[Integration rule R10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r10) · [Counterpart](../../../crates/samueldb-cluster/src/rebalancing.contract.md).

R10 consumer of cluster/src/rebalancing: verify every fragment's immutable cut, source and coverage under its admitted route; a new map may require qualified resume/rebind before output, though allowed prior pins retain their exact cut. A required missing fragment cannot be substituted from the newer side based on matching range name. Compare independent complete/failed run evidence.

## Implementation acceptance R094-ROOT-17

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-17. Two certified fragment sources supply [0,10) and [10,20), with pivot key 10 only in second. Positive exact matching proof yields one visible occurrence for the pivot. Negative gives two valid-looking fragments both covering [0,10) and same rows; refuse incomplete required cover, not success by row counts. A newer source supplying missing pivot cannot replace original cut; record the exact requested coordinate, not latency.

## End-to-end schedule R101-T08-2

[Implementation schedule T08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t08) · [Step 1](../../../crates/samueldb-resource/src/estimate.contract.md#end-to-end-schedule-r101-t08-1) · [Step 3](../../../crates/samueldb-resource/src/usage.contract.md#end-to-end-schedule-r101-t08-3). Documentary acceptance only; not executed.

T08 · Step 2 of 3. Bind both fragments to the exact cut and attempt identities. Deliver first-fragment rows with legitimate duplicate value 7, then replay that fragment's packet once. Retain both logical rows but not the transport duplicate. Negative supplies a differently pinned second fragment; complete-result mode publishes no combined batch.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Use R101-T08's fixture with two deliberately equal values under different logical ordinals, replay one packet and later supply a mismatched cut. Inspect complete-result publication separately from staging buffers. Positive returns four logical rows; mismatched-cut negative produces no successful complete output even if all expected bytes arrived.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

After route and policy owners produce a verified comparable scoped cut, bind fragment ownership, attempt identities and operator budget before dispatch. Merge only fragments from that cut, deduplicate transport retries without losing equal-value distinct rows, and transfer an exact complete result to its consumer only at the completeness gate. Missing or incompatible evidence is not a weaker successful result.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Comparable exact fragment attempts may proceed to scoped complete merge; exclude transmission duplicates without eliminating distinct equal rows. An incompatible cut or missing fragment cannot publish complete results, even if row counts agree. Release the losing attempt's buffers only; re-execute under a newly pinned coherent cut or resume only an explicitly permitted verified attempt.

## Master clause reconciliation R118 M19-011

[Pinned master clause M19-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L980-L980) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-011). Reviewed-partial; design only, runtime NotRun.

Require a comparable authorized cut and exact per-fragment scope before returning complete results. Transport replay may be deduplicated by source/attempt identity only; distinct logically equal rows remain. An incomparable fragment or missing owner proof blocks complete success and cannot force partial output under the same strong result contract.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

A later qualified distributed complete-result query needs common cut, exact semantics and termination evidence from every admitted fragment. Test duplicate delivery alongside legitimate equal rows and withhold complete success on incomparable history. Optional profile stays disabled if the result-completeness or scoped cleanup witness is missing; no inferred local or stale fallback.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Send admissible typed fragment requests through qualified coordination and injected executor-facing boundaries, not a new direct query/parser/storage import in distributed. Query semantics and physical operator results stay with their owners; coordinator compares exact cuts and terminal coverage independently. Incomparable or incomplete result stays incomplete instead of becoming a partial strong claim.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DF05: Request coherent read of A and B around a committed cross-group change that A has applied but B has not. The result is a certified pre-change cut, a qualified wait, or typed refusal; it never includes just A's new value. Store each pin and cut-closure witness and compare accepted rows against independently enumerated complete cuts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1F2B23C0EB2A8C2142E5-C6867AC191 | 16 | requirement_group |
| REQ-1F2B23C0EB2A8C2142E5-7DB322AFFE | 21 | requirement_group |
| TEST-1F2B23C0EB2A8C2142E5-1190F25CA0 | 26 | evidence_group |
| TEST-1F2B23C0EB2A8C2142E5-C5E10E3BB0 | 67 | evidence_group |
| TEST-1F2B23C0EB2A8C2142E5-73CFC5ACB1 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: Input one coherent authorized certified cut and bounded fragment specifications; output complete typed fragments bound to that cut or operation failure. Freeze route, source cut, output contract and scope before starting workers; validate each completed fragment and aggregate only proven complete coverage. Cancel and drain unfinished workers before returning owned credits and pins. A healthy shard cannot substitute a more recent head for a timed-out shard in a certified read. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Bind source frontier and fragment attempt, reject incompatible distributed cuts, and deduplicate transport retries without losing identical legitimate rows.; existing IDs REQ-1F2B23C0EB2A8C2142E5-C6867AC191, REQ-1F2B23C0EB2A8C2142E5-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R128; L102: Send admissible typed fragment requests through qualified coordination and injected executor-facing boundaries, not a new direct query/parser/storage import in distributed. Query semantics and physical operator results stay with their owners; coordinator compares exact cuts and terminal coverage independently. Incomparable or incomplete result stays incomplete instead of becoming a partial strong claim.; existing IDs TEST-1F2B23C0EB2A8C2142E5-73CFC5ACB1 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: Comparable exact fragment attempts may proceed to scoped complete merge; exclude transmission duplicates without eliminating distinct equal rows. An incompatible cut or missing fragment cannot publish complete results, even if row counts agree. Release the losing attempt's buffers only; re-execute under a newly pinned coherent cut or resume only an explicitly permitted verified attempt. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R133; L108: R133-DF05: Request coherent read of A and B around a committed cross-group change that A has applied but B has not. The result is a certified pre-change cut, a qualified wait, or typed refusal; it never includes just A's new value. Store each pin and cut-closure witness and compare accepted rows against independently enumerated complete cuts.; existing IDs TEST-1F2B23C0EB2A8C2142E5-73CFC5ACB1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1F2B23C0EB2A8C2142E5-C6867AC191, REQ-1F2B23C0EB2A8C2142E5-7DB322AFFE and existing verification identifiers TEST-1F2B23C0EB2A8C2142E5-73CFC5ACB1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped query fragments and named coherent cut to exact merged result or terminal incomplete.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [routing.contract.md](routing.contract.md) · [shard.contract.md](shard.contract.md).

### Normative behaviour and paired acceptance

**REQ-1F2B23C0EB2A8C2142E5-R154-01.** Merge MUST retain equal values from distinct committed row identities while deduplicating exact fragment replay.

**TEST-1F2B23C0EB2A8C2142E5-R154-01 (NotRun; verifies REQ-1F2B23C0EB2A8C2142E5-R154-01).** NotRun — A returns R1=7, B R2=7, A retry replays R1; two occurrences, not one or three.

**REQ-1F2B23C0EB2A8C2142E5-R154-02.** Strong result MUST require all shard cut evidence; partial prefix cannot represent complete result.

**TEST-1F2B23C0EB2A8C2142E5-R154-02 (NotRun; verifies REQ-1F2B23C0EB2A8C2142E5-R154-02).** NotRun — A emits rows at cut 10 and B fails before witness; explicit incomplete, not EOF.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Freeze requested strong query coverage, per-group expected cut evidence, policy epoch and admitted merge semantics before dispatch. Stage each authorized partial result privately; absent shard, mixed cut or grant revocation leaves complete result unavailable, not zero rows from missing shard. If named partial profile exists expose only its explicit incomplete result.

Readiness: targeted design refinement only. Exact global coherent-cut protocol and result merge/accounting semantics remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [42-elastic-sharding-and-distributed-query.md](../../../docs/implementation/42-elastic-sharding-and-distributed-query.md).

**REQ-1F2B23C0EB2A8C2142E5-R193-01.** Strong distributed query MUST not release a result until every declared participant has matching coherent-cut completion and current publication grant.

**TEST-1F2B23C0EB2A8C2142E5-R193-01 (NotRun; verifies REQ-1F2B23C0EB2A8C2142E5-R193-01).** Three planned shards return two complete batches and one timeout. No strong result even when merged rows satisfy limit; release staged results according to their custody.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact global coherent-cut protocol and result merge/accounting semantics remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate complete expected and observed participant coverage under exact frozen coherent cut and scoped completion evidence, no partial result synthesis.

Scoped only to DIST-CUT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [42-elastic-sharding-and-distributed-query.md](../../../docs/implementation/42-elastic-sharding-and-distributed-query.md).

**REQ-1F2B23C0EB2A8C2142E5-R195-01.** Query-coverage fixture MUST not interpret missing shard as empty or prove strong visibility through local complete results.

**TEST-1F2B23C0EB2A8C2142E5-R195-01 (NotRun; verifies REQ-1F2B23C0EB2A8C2142E5-R195-01).** DC0-03 A,B complete but missing/changed C no coverage; all exact candidate only.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/query.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DIST-CUT0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1F2B23C0EB2A8C2142E5-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/query.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1F2B23C0EB2A8C2142E5-R196-01 (NotRun; verifies REQ-1F2B23C0EB2A8C2142E5-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/query.contract.md membership and scope DIST-CUT0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-1F2B23C0EB2A8C2142E5-R235-01.** Exact complete sorted unique coherent cut expected and observed tuples, ordered merge, missing incomplete or changed cut gap; no user results. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-1F2B23C0EB2A8C2142E5-R235-01 (NotRun in design; verifies REQ-1F2B23C0EB2A8C2142E5-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
