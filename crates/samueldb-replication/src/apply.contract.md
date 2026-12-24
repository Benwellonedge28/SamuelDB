---
document_id: "SDB-DOC-8626A4AD51BB70B9D71B"
title: "Rust contract: crates/samueldb-replication/src/apply.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/apply.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/apply.contract.md"
implementation_path: "crates/samueldb-replication/src/apply.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8626A4AD51BB70B9D71B-813FFB0E44","REQ-8626A4AD51BB70B9D71B-6D2BA34116","REQ-8626A4AD51BB70B9D71B-R154-01","REQ-8626A4AD51BB70B9D71B-R154-02","REQ-8626A4AD51BB70B9D71B-R165-01","REQ-8626A4AD51BB70B9D71B-R193-01","REQ-8626A4AD51BB70B9D71B-R195-01","REQ-8626A4AD51BB70B9D71B-R196-01"]
test_ids: ["TEST-8626A4AD51BB70B9D71B-A2E94225D0","TEST-8626A4AD51BB70B9D71B-9F652EF53E","TEST-8626A4AD51BB70B9D71B-C62C5C0C20","TEST-8626A4AD51BB70B9D71B-R154-01","TEST-8626A4AD51BB70B9D71B-R154-02","TEST-8626A4AD51BB70B9D71B-R165-01","TEST-8626A4AD51BB70B9D71B-R193-01","TEST-8626A4AD51BB70B9D71B-R195-01","TEST-8626A4AD51BB70B9D71B-R196-01"]
referenced_requirement_ids: ["F29","F30","F31","P099"]
prior_document_sha256: "7b82112eaf2273503cb0afd944a4df48b7b432a558927762a3acb312d61d91b1"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "632e8453a3cdf6ae12655ea8eae07563ebdd6be5c4b0e17164f00b42de6a2659"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8626A4AD51BB70B9D71B-813FFB0E44","REQ-8626A4AD51BB70B9D71B-6D2BA34116"],"dependency":["TEST-8626A4AD51BB70B9D71B-C62C5C0C20"],"verification":["TEST-8626A4AD51BB70B9D71B-C62C5C0C20"]}}
paired_requirement_tests: [{"requirement":"REQ-8626A4AD51BB70B9D71B-R154-01","test":"TEST-8626A4AD51BB70B9D71B-R154-01","status":"NotRun"},{"requirement":"REQ-8626A4AD51BB70B9D71B-R154-02","test":"TEST-8626A4AD51BB70B9D71B-R154-02","status":"NotRun"},{"requirement":"REQ-8626A4AD51BB70B9D71B-R165-01","test":"TEST-8626A4AD51BB70B9D71B-R165-01","status":"NotRun"},{"requirement":"REQ-8626A4AD51BB70B9D71B-R193-01","test":"TEST-8626A4AD51BB70B9D71B-R193-01","status":"NotRun"},{"requirement":"REQ-8626A4AD51BB70B9D71B-R195-01","test":"TEST-8626A4AD51BB70B9D71B-R195-01","status":"NotRun"},{"requirement":"REQ-8626A4AD51BB70B9D71B-R196-01","test":"TEST-8626A4AD51BB70B9D71B-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact atomic enrolled-store transaction interface and committed-stamp representation remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/apply.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/apply.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Committed ordered log entries and last applied index → deterministic applied state plus verifiable progress.

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply eligible entries contiguously using captured inputs rather than wall time, and persist an applied frontier only when its state is durable.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CommittedGap or ApplyMismatch stops progress without reporting success for a later index.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay duplicate delivery at index 10 and then deliver index 12 missing index 11; assert no duplicate mutation and no advance beyond the verified contiguous position.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact stale reads across topology changes (R071)

Read-pin evidence binds a verified applied prefix to the immutable exact snapshot root and matching root/storage generation at one observation. Before snapshot replacement retire old read admission; retained same-incarnation roots may remain physically pinned but still need current route authority. Equal numeric index in a different incarnation is never equivalence.

## Per-source shard copy convergence (R077)

Apply each ordered source decision to isolated stage with exact dedupe digest and contiguous progress in one transaction. Exact replay applies once; conflicting same-coordinate digest fails. Do not expose effects as live reads or skip a missing step.

## Exact ownership through movement and replication (R081)

Advance applied position only with corresponding eligible contiguous state and the profile's required persistence evidence. A duplicate entry must match original term, identity and canonical input; different content at the same position is not valid redelivery. Entry n+1 cannot fill a hole at n and local clocks cannot re-evaluate committed expressions.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M19-026](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m19-026), [M07-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-003).

Carry qualified source lineage, ordered log identity and matching destination applied proof separately. A delivered fragment may be transport-complete and still fail authority validation. Verify retry of identical applied evidence advances no extra effects and a fragment from a retired term cannot activate a replacement writers' cohort.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input verified ordered decision and current local apply fence; output eligible application checkpoint and receipt proof through local owner. Charge private work before applying; compare digest/coordinate for duplicate offers and advance only on verified installed effects. On failed install retire only private state; retain replay evidence. Applying entry n+1 cannot bridge unapplied required n even if effects target distinct keys.

## Paired interface R091 · M08

[Integration rule M08](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m08) · [Counterpart](../../../crates/samueldb-replication/src/acknowledgement.contract.md).

M08 producer for replication/src/acknowledgement: emit applied-state proof only after the owning qualified state transition for exact committed term/configuration/position, retaining original terminal receipt independently from transport ACK. Durable log n but applied n−1 provides separate observations. A repeated entry under same identity applies once, while contradictory bytes refuse without advancing the proven prefix.

## Implementation acceptance R096-ROOT-20

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C20. Stable applied index 12; receive 14 before 13, retain bounded waiting state without advertising 14 as applied. Deliver 13, and 14 exactly, then verify monotone state application and persist only qualified progress. Replay equal term/index 14 with divergent body; refuse integrity conflict without overwriting installed rows or rewriting applied disposition.

## End-to-end schedule R099-T06-2

[Implementation schedule T06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t06) · [Step 1](../../../crates/samueldb-replication/src/stream.contract.md#end-to-end-schedule-r099-t06-1) · [Step 3](../../../crates/samueldb-replication/src/acknowledgement.contract.md#end-to-end-schedule-r099-t06-3). Documentary acceptance only; not executed.

T06 · Step 2 of 3. At verified predecessor 12, retain no Ready proof for missing 13. Once exact 13 and 14 qualify, apply consecutively and persist only owner-approved frontier/receipt under named barrier; exact duplicate is idempotent and false duplicate digest refuses. Pause after verified durable append before required local apply; catch-up transport count is not completed state.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-T06 compare independently recorded verified log prefix and logical effect at the receiver. Inject the missing required predecessor and require the applied frontier and changed-row count to remain unchanged; duplicate delivery of an already applied authorized decision must not repeat effects. Transport order or byte receipt alone cannot pass.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take the verified committed contiguous predecessor and current receiver term/configuration from their owners. Stage exact decided effects once, then publish atomically through the qualified apply owner and return distinct durable/applied facts to acknowledgement logic. Reject gaps or conflicting history before applying; a packet being queued or received is not application proof.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A matching current group and contiguous verified predecessor can apply only the declared decided effects once. Duplicate verified records don't multiply effects; missing predecessor, wrong scope or contradictory version refuses without advancing the applied frontier. Dispose only rejected staging and fetch the exact authorized remainder; transport receipt cannot move verified applied position.

## Master clause reconciliation R118 M19-007

[Pinned master clause M19-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L976-L976) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-007). Reviewed-partial; design only, runtime NotRun.

Compare independently verified committed history and exact receiver predecessor before applying a replicated effect. Duplicate delivery of the same eligible source decision advances no second material effect; a gap or mismatched configuration refuses before mutation. Report applied evidence separately from received bytes, and never vote or alter membership as a consequence of apply success.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified replica apply must demonstrate contiguous authorized committed history and idempotent application under exact term and group. A gap or mismatched receiver must leave published progress unchanged. Block profile if effect count and applied evidence are not independently observed after a repeated frame; no transport or queue success grants application readiness.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Consume existing WAL and transaction evidence plus qualified storage API, not a concrete provider or the distributed orchestrator as an alternate decision source. Apply only the exact verified committed prefix under current committed configuration. Structural arrival, foreign scope or a gap keeps current authoritative applied evidence unchanged and cannot give a transport-supplied commit.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-REPF15: Present authenticated committed inputs at positions n and n+2 without n+1, then restore the independently captured n+1. Verify the first trace never advances over the gap. Compare the recovered contiguous result and frontier to a batch-by-batch expected ledger with fixed logical inputs; vary host clocks to test that they cannot affect deterministic replay.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L61: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L81: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L93: Release qualification relevance R124 | Review section |
| Observability | L69: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8626A4AD51BB70B9D71B-813FFB0E44 | 12 | requirement_group |
| REQ-8626A4AD51BB70B9D71B-6D2BA34116 | 17 | requirement_group |
| TEST-8626A4AD51BB70B9D71B-A2E94225D0 | 22 | evidence_group |
| TEST-8626A4AD51BB70B9D71B-9F652EF53E | 69 | evidence_group |
| TEST-8626A4AD51BB70B9D71B-C62C5C0C20 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L46–51, Implementation handoff R086; L50: Input verified ordered decision and current local apply fence; output eligible application checkpoint and receipt proof through local owner. Charge private work before applying; compare digest/coordinate for duplicate offers and advance only on verified installed effects. On failed install retire only private state; retain replay evidence. Applying entry n+1 cannot bridge unapplied required n even if effects target distinct keys. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Apply eligible entries contiguously using captured inputs rather than wall time, and persist an applied frontier only when its state is durable.; existing IDs REQ-8626A4AD51BB70B9D71B-813FFB0E44, REQ-8626A4AD51BB70B9D71B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R126; L104: Consume existing WAL and transaction evidence plus qualified storage API, not a concrete provider or the distributed orchestrator as an alternate decision source. Apply only the exact verified committed prefix under current committed configuration. Structural arrival, foreign scope or a gap keeps current authoritative applied evidence unchanged and cannot give a transport-supplied commit.; existing IDs TEST-8626A4AD51BB70B9D71B-C62C5C0C20 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R114; L86: A matching current group and contiguous verified predecessor can apply only the declared decided effects once. Duplicate verified records don't multiply effects; missing predecessor, wrong scope or contradictory version refuses without advancing the applied frontier. Dispose only rejected staging and fetch the exact authorized remainder; transport receipt cannot move verified applied position. | Review applicability and completeness |
| Acceptance evidence | L106–112, Implementation evidence packet R132; L110: R132-REPF15: Present authenticated committed inputs at positions n and n+2 without n+1, then restore the independently captured n+1. Verify the first trace never advances over the gap. Compare the recovered contiguous result and frontier to a batch-by-batch expected ledger with fixed logical inputs; vary host clocks to test that they cannot affect deterministic replay.; existing IDs TEST-8626A4AD51BB70B9D71B-C62C5C0C20 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8626A4AD51BB70B9D71B-813FFB0E44, REQ-8626A4AD51BB70B9D71B-6D2BA34116 and existing verification identifiers TEST-8626A4AD51BB70B9D71B-C62C5C0C20 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Committed ordered log entries plus last applied coordinate to deterministic progress.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../../docs/implementation/crates/replication.md) · [replica.contract.md](replica.contract.md) · [verification.contract.md](verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-8626A4AD51BB70B9D71B-R154-01.** Apply MUST reject gaps instead of advancing progress.

**TEST-8626A4AD51BB70B9D71B-R154-01 (NotRun; verifies REQ-8626A4AD51BB70B9D71B-R154-01).** NotRun — Last applied 6, receive committed 8 without 7; progress remains 6.

**REQ-8626A4AD51BB70B9D71B-R154-02.** Matching repeated entry MUST not duplicate effect, but conflicting bytes for same identity MUST be rejected.

**TEST-8626A4AD51BB70B9D71B-R154-02 (NotRun; verifies REQ-8626A4AD51BB70B9D71B-R154-02).** NotRun — Reapply 7 identical then 7 with changed payload; one effect and second conflicting delivery refused.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [stream.contract.md](stream.contract.md) · [acknowledgement.contract.md](acknowledgement.contract.md) · [verification.contract.md](verification.contract.md).

**REQ-8626A4AD51BB70B9D71B-R165-01.** MUST separate copied verified bytes, owner-confirmed ordered durable application and role readiness. Matching source/destination sequence numbers do not advance visible cut when prior identity, scope, epoch or owner proof mismatches.

**TEST-8626A4AD51BB70B9D71B-R165-01 (NotRun; verifies REQ-8626A4AD51BB70B9D71B-R165-01).** NotRun: Receive record 12 and duplicate 12 before 11; no visible application through 12 until the original record 11 and complete scoped proofs are available. Reusing position 12 with different identity does not replace the first.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Consume only replication-issued committed stamp exact group/incarnation/term,index,digest. Atomic transaction apply writes effects, outcome and applied cursor together; cursor advance cannot precede owner decision. Duplicates require identity evidence; gaps cannot be skipped for availability.

Readiness: targeted design refinement only. Exact atomic enrolled-store transaction interface and committed-stamp representation remain open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md).

**REQ-8626A4AD51BB70B9D71B-R193-01.** Replica application MUST preserve one logical effect after crash after owner apply but before response.

**TEST-8626A4AD51BB70B9D71B-R193-01 (NotRun; verifies REQ-8626A4AD51BB70B9D71B-R193-01).** At applied N−1 receive committed N; commit local effect/outcome/cursor then crash before ACK. Replay same stamp returns original disposition, one effect; changed digest at N quarantines.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact atomic enrolled-store transaction interface and committed-stamp representation remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Classify exact next committed scalar stamp and only advance simulated cursor after separately provided matching completed atomic apply event. Exact current duplicate identity yields Existing, changed digest IntegrityFault.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-8626A4AD51BB70B9D71B-R195-01.** Apply model MUST not advance when next commit-barrier event is missing or unrelated.

**TEST-8626A4AD51BB70B9D71B-R195-01 (NotRun; verifies REQ-8626A4AD51BB70B9D71B-R195-01).** RM-02 cursor 8→9 once, same stamp existing, gap 11 refused.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/apply.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8626A4AD51BB70B9D71B-R196-01.** Preserve exact approved role crates/samueldb-replication/src/apply.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8626A4AD51BB70B9D71B-R196-01 (NotRun; verifies REQ-8626A4AD51BB70B9D71B-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/apply.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-8626A4AD51BB70B9D71B-R235-01.** Exact next committed scalar stamp, completed matching atomic fixture event required to advance once, exact duplicate Existing, changed digest fault, gap refuses. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-8626A4AD51BB70B9D71B-R235-01 (NotRun in design; verifies REQ-8626A4AD51BB70B9D71B-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
