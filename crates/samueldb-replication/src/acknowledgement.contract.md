---
document_id: "SDB-DOC-73F5F3654A06139CA31E"
title: "Rust contract: crates/samueldb-replication/src/acknowledgement.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/acknowledgement.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/acknowledgement.contract.md"
implementation_path: "crates/samueldb-replication/src/acknowledgement.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-73F5F3654A06139CA31E-813FFB0E44","REQ-73F5F3654A06139CA31E-6D2BA34116","REQ-73F5F3654A06139CA31E-R152-01","REQ-73F5F3654A06139CA31E-R152-02","REQ-73F5F3654A06139CA31E-R193-01","REQ-73F5F3654A06139CA31E-R195-01","REQ-73F5F3654A06139CA31E-R196-01"]
test_ids: ["TEST-73F5F3654A06139CA31E-A2E94225D0","TEST-73F5F3654A06139CA31E-FAA3E4B4D5","TEST-73F5F3654A06139CA31E-26A923AB66","TEST-73F5F3654A06139CA31E-R152-01","TEST-73F5F3654A06139CA31E-R152-02","TEST-73F5F3654A06139CA31E-R193-01","TEST-73F5F3654A06139CA31E-R195-01","TEST-73F5F3654A06139CA31E-R196-01"]
referenced_requirement_ids: ["F29","F30","F31"]
prior_document_sha256: "50381c0b26f9ddd18425b3ec100694892f4fb7fb8957b5d44109869bd27a547b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4243892b411fe00f055f68eeb978e6558190075423ef738aa505bd6fca490b83"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-73F5F3654A06139CA31E-813FFB0E44","REQ-73F5F3654A06139CA31E-6D2BA34116"],"dependency":["TEST-73F5F3654A06139CA31E-26A923AB66"],"verification":["TEST-73F5F3654A06139CA31E-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-73F5F3654A06139CA31E-R152-01","test":"TEST-73F5F3654A06139CA31E-R152-01","status":"NotRun"},{"requirement":"REQ-73F5F3654A06139CA31E-R152-02","test":"TEST-73F5F3654A06139CA31E-R152-02","status":"NotRun"},{"requirement":"REQ-73F5F3654A06139CA31E-R193-01","test":"TEST-73F5F3654A06139CA31E-R193-01","status":"NotRun"},{"requirement":"REQ-73F5F3654A06139CA31E-R195-01","test":"TEST-73F5F3654A06139CA31E-R195-01","status":"NotRun"},{"requirement":"REQ-73F5F3654A06139CA31E-R196-01","test":"TEST-73F5F3654A06139CA31E-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact authenticated append acknowledgement/barrier evidence carrier remains open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/acknowledgement.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/acknowledgement.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Peer persistence evidence and active term/configuration → qualified quorum or client acknowledgement eligibility.

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Count durable peer barriers under applicable majorities, advance commit under current-term rules and require ordered local apply and durable receipt before client success.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientDurableAcks or StaleTerm does not treat caches or stale responders as quorum.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Majority receives bytes but a required sync crashes; verify no commit success based on buffered receipts, then recover one result after the durable quorum.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Per-source shard copy convergence (R077)

CopyAppliedAck attests exact plan/source/target generations, durable contiguous apply cursor and coverage digest. Transport receive, log durable receipt and ordinary quorum ACK do not attest copied logical application.

## Reconfiguration identity and vote qualification (R078)

Count distinct eligible voters within each required set using configuration, group incarnation, sender generation and exact request context. An overlapping eligible voter may count once per set, never twice within one set. Duplicate B evidence cannot replace C.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input distinct scoped member responses, exact proposed command/extent and applicable committed membership; output durable quorum witness or pending status separate from applied completion. Validate incarnation, proof kind and matched prefix, deduplicate by eligible member and apply only the governing quorum rules. Release collection buffers while preserving unresolved decision identity. Replayed durable follower ACK counted twice cannot form quorum, and quorum alone is not an applied receipt.

## Paired interface R091 · M08

[Integration rule M08](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m08) · [Counterpart](../../../crates/samueldb-replication/src/apply.contract.md).

M08 consumer of replication/src/apply: acknowledge ordinary committed state only when the exact advertised profile's authorized quorum, durable and required local apply/receipt evidence each hold. Simple log receipt or committed vote cannot substitute for missing application; absence keeps status pending/unknown as applicable. Test durable n and applied n−1 followed by correct apply n, distinguishing earlier agreed decision from later applied success.

## Paired interface R093 · P04

[Integration rule P04](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p04) · [Counterpart](../../../crates/samueldb-replication/src/lib.contract.md).

P04 provider counterpart to replication/src/lib: validate admitted membership, member incarnation, command/extent and required barrier proof before issuing the named durable quorum evidence; apply evidence comes from its own owner, never from counting replies. Retain possible decision for original resolution when responses are insufficient. Fixture distinct currently eligible durable responses count exactly once, a duplicate from same follower cannot supply missing peer, and quorum outcome cannot masquerade as local apply receipt.

## Implementation acceptance R095-ROOT-19

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-19. Record qualified applicable quorum durable through index 8 while local apply proof missing at 8. An admitted interface may disclose a recorded decision under its contract but cannot report fully applied ordinary completion. Follow with exact matching apply receipt and only then publish its allowed result. Pending apply cannot be substituted by peer transport ACK or old row equality.

## End-to-end schedule R099-T06-3

[Implementation schedule T06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t06) · [Step 1](../../../crates/samueldb-replication/src/stream.contract.md#end-to-end-schedule-r099-t06-1) · [Step 2](../../../crates/samueldb-replication/src/apply.contract.md#end-to-end-schedule-r099-t06-2). Documentary acceptance only; not executed.

T06 · Step 3 of 3. Separate quorum/committed evidence from local applied completion. Missing ordered application at 13 prevents advertising applied 14; once exact proof advances, publish applicable owner ACK without new effects from matching replay. If response lost, separately approved status resolves evidence; do not return gap as previous application success or prune needed support.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-T06 record separate transport, durable and applied observations at the receiving owner. Assert the typed ACK reports only the proven dimension for the exact group/term/frontier; lost or delayed transport cannot advance the sender's eligibility or substitute for application. Check owner-visible progress independently of wire payload decoding.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require scoped observations from receiver/log and apply owners before building an ACK. Preserve distinct receipt, verified durability and application facts, and hand a bounded qualified result to the origin's progress tracker only for the exact group and configuration. Network confirmation cannot be promoted to durable application or a new committed decision.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A matching observed durable or applied fact may be reported only with its original scope, term and exact proved frontier. Transport receipt without such proof can never stand in for an application ACK; remote interruption leaves the missing status unknown or unchanged. Drop attempt-local transmission buffers, preserve proved earlier positions and resolve through current replica-owner evidence.

## Master clause reconciliation R119 M36-022

[Pinned master clause M36-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2374-L2374) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m36-022). Reviewed-partial; design only, runtime NotRun.

A receiver acknowledgement renders only exact scoped transport, durable or applied evidence supplied by the corresponding owners. It does not create another transaction decision and may not commit local participant work. Missing predecessor, differing term/config or ambiguous apply status prevents upgrading the ACK dimension; use the original owner for resolution.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Only the named qualified replica profile may expose received, durable and applied facts, each independently sourced. A transport callback counted as an applied ACK blocks readiness or synchronous guarantee claims; keep prior proved positions and do not advertise unqualified service. Synthetic local D1C and G1-V don't qualify remote progress.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Within approved replication edges, accept committed/durable/applied observations only from actual current scoped owners; a protocol response describes transport and cannot grant another evidence kind. Don't import distributed coordination or concrete store to certify application on receipt. Incomparable proof keeps the advertised applied state unchanged.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-REPF14: In a qualified three-voter single-group fixture provide active-term persistence from two voters, then rerun with one of those reports only receiving bytes. An independent quorum sheet counts two versus one and never includes the volatile report. Withhold local ordered apply/receipt in the first run as an additional control: durable quorum alone cannot produce client success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L75: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | L69: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L65: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-73F5F3654A06139CA31E-813FFB0E44 | 12 | requirement_group |
| REQ-73F5F3654A06139CA31E-6D2BA34116 | 17 | requirement_group |
| TEST-73F5F3654A06139CA31E-A2E94225D0 | 22 | evidence_group |
| TEST-73F5F3654A06139CA31E-FAA3E4B4D5 | 65 | evidence_group |
| TEST-73F5F3654A06139CA31E-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: Input distinct scoped member responses, exact proposed command/extent and applicable committed membership; output durable quorum witness or pending status separate from applied completion. Validate incarnation, proof kind and matched prefix, deduplicate by eligible member and apply only the governing quorum rules. Release collection buffers while preserving unresolved decision identity. Replayed durable follower ACK counted twice cannot form quorum, and quorum alone is not an applied receipt. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Count durable peer barriers under applicable majorities, advance commit under current-term rules and require ordered local apply and durable receipt before client success.; existing IDs REQ-73F5F3654A06139CA31E-813FFB0E44, REQ-73F5F3654A06139CA31E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R128; L100: Within approved replication edges, accept committed/durable/applied observations only from actual current scoped owners; a protocol response describes transport and cannot grant another evidence kind. Don't import distributed coordination or concrete store to certify application on receipt. Incomparable proof keeps the advertised applied state unchanged.; existing IDs TEST-73F5F3654A06139CA31E-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: A matching observed durable or applied fact may be reported only with its original scope, term and exact proved frontier. Transport receipt without such proof can never stand in for an application ACK; remote interruption leaves the missing status unknown or unchanged. Drop attempt-local transmission buffers, preserve proved earlier positions and resolve through current replica-owner evidence. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R132; L106: R132-REPF14: In a qualified three-voter single-group fixture provide active-term persistence from two voters, then rerun with one of those reports only receiving bytes. An independent quorum sheet counts two versus one and never includes the volatile report. Withhold local ordered apply/receipt in the first run as an additional control: durable quorum alone cannot produce client success.; existing IDs TEST-73F5F3654A06139CA31E-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-73F5F3654A06139CA31E-813FFB0E44, REQ-73F5F3654A06139CA31E-6D2BA34116 and existing verification identifiers TEST-73F5F3654A06139CA31E-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Accept peer persistence-barrier evidence bound to active group/configuration, term and ordered log coordinate; return qualification for quorum/commit advancement, or typed rejection. Client success is separately conditioned on ordered local apply and durable receipt.

Related controlling paths: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [apply.contract.md](apply.contract.md) · [membership.contract.md](../../samueldb-cluster/src/membership.contract.md).


**REQ-73F5F3654A06139CA31E-R152-01.** Acknowledgement counting MUST deduplicate peer identities and reject persistence evidence from an obsolete term/configuration rather than pooling these votes into the current quorum.

**TEST-73F5F3654A06139CA31E-R152-01 (NotRun; verifies REQ-73F5F3654A06139CA31E-R152-01).** NotRun — in a three-voter configuration, A supplies a current-term durable acknowledgement twice and B supplies only old-term evidence; the duplicate and stale receipts must not qualify a current majority.

**REQ-73F5F3654A06139CA31E-R152-02.** Client acknowledgement MUST wait for the authoritative ordered local apply and durable receipt, even after the applicable quorum has qualified the commit coordinate.

**TEST-73F5F3654A06139CA31E-R152-02 (NotRun; verifies REQ-73F5F3654A06139CA31E-R152-02).** NotRun — two current voters durably persist coordinate 22 of a three-voter group but local apply remains at 21; interrupt before receipt durability and assert no successful client outcome is returned.

**Applicability:** Applies to the qualified replication candidate only; does not select consensus algorithms, modify membership semantics or activate strong replication.

**Open before D4:** Exact authenticated evidence representation, barrier implementation and runtime qualification remain unresolved at this documentary review.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Accept follower durable match only under current authenticated scope and one live append nonce, preceding index/term and actual sent upper bound; receipt after local persistent barrier is not application. Collect quorum evidence separately from ordered local apply, and distinguish duplicate current ACK from a newly counted member.

Readiness: targeted design refinement only. Exact authenticated append acknowledgement/barrier evidence carrier remains open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md).

**REQ-73F5F3654A06139CA31E-R193-01.** Acknowledgement MUST reject any claimed match beyond live sent bound, and must not count same identity twice in one quorum.

**TEST-73F5F3654A06139CA31E-R193-01 (NotRun; verifies REQ-73F5F3654A06139CA31E-R193-01).** Send B nonce N covering through 49, receive durable claim through 52 and later valid 49 twice. Invalid claim certifies nothing; valid repeats contribute at most one member and no client receipt before apply.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact authenticated append acknowledgement/barrier evidence carrier remains open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Match complete live probe tuple and sent interval; only qualified positive synthetic marker can raise match; nonmatching, out-of-bound, duplicate and negative evidence preserves eligibility.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-73F5F3654A06139CA31E-R195-01.** Probe reference MUST not certify match beyond actual sent upper bound.

**TEST-73F5F3654A06139CA31E-R195-01 (NotRun; verifies REQ-73F5F3654A06139CA31E-R195-01).** RM-01 old nonce and 52 invalid, 49 max once.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/acknowledgement.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-73F5F3654A06139CA31E-R196-01.** Preserve exact approved role crates/samueldb-replication/src/acknowledgement.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-73F5F3654A06139CA31E-R196-01 (NotRun; verifies REQ-73F5F3654A06139CA31E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/acknowledgement.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-73F5F3654A06139CA31E-R235-01.** Exact live probe tuple, sent interval and qualified synthetic positive ACK; verified match monotonically advances, NACK never regresses. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-73F5F3654A06139CA31E-R235-01 (NotRun in design; verifies REQ-73F5F3654A06139CA31E-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
