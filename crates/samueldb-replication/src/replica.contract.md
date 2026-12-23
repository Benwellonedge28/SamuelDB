---
document_id: "SDB-DOC-A020C0BCD9EEF11E4ED0"
title: "Rust contract: crates/samueldb-replication/src/replica.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/replica.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/replica.contract.md"
implementation_path: "crates/samueldb-replication/src/replica.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A020C0BCD9EEF11E4ED0-813FFB0E44","REQ-A020C0BCD9EEF11E4ED0-6D2BA34116","REQ-A020C0BCD9EEF11E4ED0-R154-01","REQ-A020C0BCD9EEF11E4ED0-R154-02","REQ-A020C0BCD9EEF11E4ED0-R193-01","REQ-A020C0BCD9EEF11E4ED0-R195-01","REQ-A020C0BCD9EEF11E4ED0-R196-01"]
test_ids: ["TEST-A020C0BCD9EEF11E4ED0-A2E94225D0","TEST-A020C0BCD9EEF11E4ED0-E56B962EE5","TEST-A020C0BCD9EEF11E4ED0-5A1D7819C5","TEST-A020C0BCD9EEF11E4ED0-R154-01","TEST-A020C0BCD9EEF11E4ED0-R154-02","TEST-A020C0BCD9EEF11E4ED0-R193-01","TEST-A020C0BCD9EEF11E4ED0-R195-01","TEST-A020C0BCD9EEF11E4ED0-R196-01"]
referenced_requirement_ids: ["F29","F30","F31"]
prior_document_sha256: "b1d4bb75db3a70ab8a5acd1cf3931fe86d889b41fbbcc2fcfe6e08cb5fe35eb3"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3be2c31fcfb038a310ead81134f96aafd041dcb9e296afc8210ccfe31f74aaf0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A020C0BCD9EEF11E4ED0-813FFB0E44","REQ-A020C0BCD9EEF11E4ED0-6D2BA34116"],"dependency":["TEST-A020C0BCD9EEF11E4ED0-5A1D7819C5"],"verification":["TEST-A020C0BCD9EEF11E4ED0-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-A020C0BCD9EEF11E4ED0-R154-01","test":"TEST-A020C0BCD9EEF11E4ED0-R154-01","status":"NotRun"},{"requirement":"REQ-A020C0BCD9EEF11E4ED0-R154-02","test":"TEST-A020C0BCD9EEF11E4ED0-R154-02","status":"NotRun"},{"requirement":"REQ-A020C0BCD9EEF11E4ED0-R193-01","test":"TEST-A020C0BCD9EEF11E4ED0-R193-01","status":"NotRun"},{"requirement":"REQ-A020C0BCD9EEF11E4ED0-R195-01","test":"TEST-A020C0BCD9EEF11E4ED0-R195-01","status":"NotRun"},{"requirement":"REQ-A020C0BCD9EEF11E4ED0-R196-01","test":"TEST-A020C0BCD9EEF11E4ED0-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact persisted replica metadata format and qualified vote-log barrier contract remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/replica.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/replica.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Durable term/vote/log state and authenticated peer message → persisted election or append transition.

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Persist newer term and vote before response, compare candidate log freshness, and admit only current-group/configuration roles.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleTerm or InvalidPeer makes no vote and no change to committed prefix.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash immediately after persisting a vote and verify restart cannot grant another candidate a vote in the same term.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact stale reads across topology changes (R071)

Expose a verified historical candidate only with exact requested source lineage and complete range coverage; distinguish local retention from external permission to serve. Log receipt/durable watermarks and lag counters are not applied data or live router grants.

## Reconfiguration identity and vote qualification (R078)

Recover durable term/vote and the configuration governing this profile before granting votes. If required configuration history is ambiguous, remain fenced rather than selecting last stable observed set. Restart and an uncommitted joint record alone cannot prove the eligibility of an old-only election.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

HandleReplicaMessage accepts exact verified group sender and term/configuration witness, current receiver incarnation and parsed bounded intent. Compare scope and role before term, then authorize any durable vote/term or log transition through the qualified owner and wait for required barrier before reply. Otherwise return typed stale/denied/unknown. Fixture higher term from another group leaves local term unchanged; legitimate persisted vote whose reply is lost is not reissued as a conflicting vote.

## Paired interface R089 · T07

[Integration rule T07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t07) · [Counterpart](../../../crates/samueldb-distributed/src/consensus.contract.md).

T07 producer for samueldb-distributed/src/consensus: own qualified single-group term/vote/log transition and persist required evidence before response. Expose immutable committed group proof with group/term/configuration and commit identity, not raw peer messages or leased voting handles. An uncommitted higher-term response has no committed proof even when authenticated.

## Implementation acceptance R096-ROOT-21

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C21. Persist one valid vote for peer B at term 3, crash before response, and recover required record using named positive durability qualification. A later candidate C with valid-looking same-term role cannot obtain another vote. A cloned wrong-group term 4 dispatch also leaves original group unchanged: test authority identity independently from numeric term order and count barrier markers.

## End-to-end schedule R101-T07-2

[Implementation schedule T07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t07) · [Step 1](../../../crates/samueldb-distributed/src/consensus.contract.md#end-to-end-schedule-r101-t07-1) · [Step 3](../../../crates/samueldb-cluster/src/health.contract.md#end-to-end-schedule-r101-t07-3). Documentary acceptance only; not executed.

T07 · Step 2 of 3. Restart from durable ballot before presenting same-term candidate B. Refuse the second vote without replacing the recorded owner or changing the committed prefix. Without verified ballot persistence, keep this peer out of the positive proof; do not restore eligibility from a request trace or previous health report.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T07 force restart only after the independent persistent vote witness for A is available. Present B in the same term and inspect durable ballot identity, prefix and actual response. Reject B without changing the original ballot; missing verified persistence leaves the peer out of qualification, not free to vote from a cache or on the strength of healthy restart.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Take persisted exact term, ballot and eligible committed/log state from the scoped owner before processing authenticated candidate or append evidence. Compare current group and exact generation, persist authorized transition before responding, and return only the durable role-specific observation. Absence of verified vote persistence cannot be filled from last known process health or a duplicate transport message.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A legitimate newer term and eligible ballot may transition only after its required durable evidence; a different candidate in the same term cannot replace a persisted grant after restart. If the original ballot is unresolved due to missing persistence proof, keep the replica out of positive voting evidence. Repair or read-only observation does not license resetting its vote.

## Master clause reconciliation R118 M19-034

[Pinned master clause M19-034](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1013-L1013) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-034). Reviewed-partial; design only, runtime NotRun.

On rejoin, verify authenticated incarnation, committed configuration and durable preceding vote/log evidence before admitting influence. A peer with stale identity, missing persistent ballot proof or unverified suffix stays outside positive quorum and apply evidence. Mere recovered process health cannot allow a second vote in the same term.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release later voting participation only with independently verified durable term/ballot after an interruption between persistence and reply. Rejoining without that evidence cannot legitimately emit a second vote or be counted in quorum. Keep authority disabled until original ballot and prefix proof recover under exact committed configuration and incarnation.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Dependency boundary: use cluster-owned committed membership and qualified peer identity plus protocol/platform transport; WAL and StoragePort provide scoped durable term/vote/log facts under the named single-group profile. No dependency on distributed routing/coordinators or native storage internals, and no replication-created second local transaction authority. Missing current member incarnation, applicable committed config or durable term proof refuses before vote or append success, retaining original uncertain operation for owner resolution.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

In one qualified committed three-voter configuration, persist a vote from B incarnation 2 for A in term 7 and drop its response. Replay identical request, then offer a competing candidate or stale incarnation in the same term. Independently count one durable vote; retries cannot add a distinct grant or acknowledge invalid membership. Keep term/config, incarnation, WAL evidence and protocol responses separately.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A020C0BCD9EEF11E4ED0-813FFB0E44 | 12 | requirement_group |
| REQ-A020C0BCD9EEF11E4ED0-6D2BA34116 | 17 | requirement_group |
| TEST-A020C0BCD9EEF11E4ED0-A2E94225D0 | 22 | evidence_group |
| TEST-A020C0BCD9EEF11E4ED0-E56B962EE5 | 59 | evidence_group |
| TEST-A020C0BCD9EEF11E4ED0-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: HandleReplicaMessage accepts exact verified group sender and term/configuration witness, current receiver incarnation and parsed bounded intent. Compare scope and role before term, then authorize any durable vote/term or log transition through the qualified owner and wait for required barrier before reply. Otherwise return typed stale/denied/unknown. Fixture higher term from another group leaves local term unchanged; legitimate persisted vote whose reply is lost is not reissued as a conflicting  […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Persist newer term and vote before response, compare candidate log freshness, and admit only current-group/configuration roles.; existing IDs REQ-A020C0BCD9EEF11E4ED0-813FFB0E44, REQ-A020C0BCD9EEF11E4ED0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Dependency boundary: use cluster-owned committed membership and qualified peer identity plus protocol/platform transport; WAL and StoragePort provide scoped durable term/vote/log facts under the named single-group profile. No dependency on distributed routing/coordinators or native storage internals, and no replication-created second local transaction authority. Missing current member incarnation, applicable committed config or durable term proof refuses before vote or append success, retaining  […]; existing IDs TEST-A020C0BCD9EEF11E4ED0-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: A legitimate newer term and eligible ballot may transition only after its required durable evidence; a different candidate in the same term cannot replace a persisted grant after restart. If the original ballot is unresolved due to missing persistence proof, keep the replica out of positive voting evidence. Repair or read-only observation does not license resetting its vote. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: In one qualified committed three-voter configuration, persist a vote from B incarnation 2 for A in term 7 and drop its response. Replay identical request, then offer a competing candidate or stale incarnation in the same term. Independently count one durable vote; retries cannot add a distinct grant or acknowledge invalid membership. Keep term/config, incarnation, WAL evidence and protocol responses separately.; existing IDs TEST-A020C0BCD9EEF11E4ED0-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A020C0BCD9EEF11E4ED0-813FFB0E44, REQ-A020C0BCD9EEF11E4ED0-6D2BA34116 and existing verification identifiers TEST-A020C0BCD9EEF11E4ED0-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Durable term, vote and log plus authenticated message to persisted election/append transition.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../../docs/implementation/crates/replication.md) · [stream.contract.md](stream.contract.md) · [acknowledgement.contract.md](acknowledgement.contract.md).

### Normative behaviour and paired acceptance

**REQ-A020C0BCD9EEF11E4ED0-R154-01.** Replica MUST persist vote before acknowledgement and prevent double vote after restart.

**TEST-A020C0BCD9EEF11E4ED0-R154-01 (NotRun; verifies REQ-A020C0BCD9EEF11E4ED0-R154-01).** NotRun — Vote A at term 17, crash after barrier; B request same term rejected.

**REQ-A020C0BCD9EEF11E4ED0-R154-02.** Replica MUST refuse stale leader term and conflicting append identity.

**TEST-A020C0BCD9EEF11E4ED0-R154-02 (NotRun; verifies REQ-A020C0BCD9EEF11E4ED0-R154-02).** NotRun — Receive append from term 16 after persisted term 17; no log change or success ACK.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep persistent term,vote/log and snapshot evidence independent of volatile role and session. Recover and prove same group/incarnation before message admission; after term increase persist new term before responding, never vote another candidate in same proved term. Unsupported/torn persistent evidence fences peer.

Readiness: targeted design refinement only. Exact persisted replica metadata format and qualified vote-log barrier contract remain open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md).

**REQ-A020C0BCD9EEF11E4ED0-R193-01.** Replica MUST not publish vote/serving authority while durable term/vote recovery is uncertain.

**TEST-A020C0BCD9EEF11E4ED0-R193-01 (NotRun; verifies REQ-A020C0BCD9EEF11E4ED0-R193-01).** Crash after recording vote A in term 9, before response; restart receives request from B at term 9. If vote known, refuse B; if ambiguous, fence rather than vote.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact persisted replica metadata format and qualified vote-log barrier contract remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Pure vote eligibility under exact scoped term, candidate and persistent update/vote marker; old term or competing same-term candidate refuses, unknown term-vote barrier fences.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-A020C0BCD9EEF11E4ED0-R195-01.** Vote model MUST preserve single recorded vote per term and never record next-term vote until simulated barrier evidence.

**TEST-A020C0BCD9EEF11E4ED0-R195-01 (NotRun; verifies REQ-A020C0BCD9EEF11E4ED0-R195-01).** RM-06 term9 A cannot vote B; term10 B requires term-update then vote markers.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/replica.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A020C0BCD9EEF11E4ED0-R196-01.** Preserve exact approved role crates/samueldb-replication/src/replica.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A020C0BCD9EEF11E4ED0-R196-01 (NotRun; verifies REQ-A020C0BCD9EEF11E4ED0-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/replica.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-A020C0BCD9EEF11E4ED0-R235-01.** Exact scoped term and candidate fixture state; higher term requires confirmed update before vote consideration, exact barrier records vote, unknown fences. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-A020C0BCD9EEF11E4ED0-R235-01 (NotRun in design; verifies REQ-A020C0BCD9EEF11E4ED0-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
