---
document_id: "SDB-DOC-83B73FB2DDD42BEB200C"
title: "Rust contract: crates/samueldb-distributed/src/consensus.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/consensus.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/consensus.contract.md"
implementation_path: "crates/samueldb-distributed/src/consensus.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-83B73FB2DDD42BEB200C-813FFB0E44","REQ-83B73FB2DDD42BEB200C-6D2BA34116","REQ-83B73FB2DDD42BEB200C-R154-01","REQ-83B73FB2DDD42BEB200C-R154-02"]
test_ids: ["TEST-83B73FB2DDD42BEB200C-A2E94225D0","TEST-83B73FB2DDD42BEB200C-E3641F06A0","TEST-83B73FB2DDD42BEB200C-765BC025D7","TEST-83B73FB2DDD42BEB200C-R154-01","TEST-83B73FB2DDD42BEB200C-R154-02"]
referenced_requirement_ids: ["F31","F32","F33"]
prior_document_sha256: "a50f600564020302d8eeacea22f02440a981b433d22bc8d839662b54ff901b59"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ffa3fa1177a9e742bf2d448d753a49ae6924963561f23432616f07ca2914a317"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-83B73FB2DDD42BEB200C-813FFB0E44","REQ-83B73FB2DDD42BEB200C-6D2BA34116"],"dependency":["TEST-83B73FB2DDD42BEB200C-765BC025D7"],"verification":["TEST-83B73FB2DDD42BEB200C-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-83B73FB2DDD42BEB200C-R154-01","test":"TEST-83B73FB2DDD42BEB200C-R154-01","status":"NotRun"},{"requirement":"REQ-83B73FB2DDD42BEB200C-R154-02","test":"TEST-83B73FB2DDD42BEB200C-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-distributed/src/consensus.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/consensus.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Metadata proposal plus applicable configuration and committed group evidence → monotone published decision or explicit pending state.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use the owning consensus layer rather than counting arbitrary network responses, preserving scope, epoch and known durable prefix.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
NoQuorum or UnverifiedDecision withholds publication and does not downgrade consistency.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** One old-side majority alone cannot publish a joint-configuration routing change.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Distributed decision and application evidence (R078)

Accept terminal decision evidence only from owning group, exact committed entry and applicable configuration lineage. Health, leader contact and syntactic proof are not outcome. A prior-term uncommitted Abort cannot license participant rollback.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input authenticated committed-group evidence plus metadata proposal and expected scope/configuration; output scoped verification or pending/refusal. Check its group and configuration lineage before handing applicable verified evidence to the metadata owner. A raw higher-term message from a wrong-group peer is not eligible evidence and cannot alter coordination authority; the qualified single-group replication owner alone applies term/vote/log transitions.

## Paired interface R089 · T07

[Integration rule T07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t07) · [Counterpart](../../../crates/samueldb-replication/src/replica.contract.md).

T07 consumer of samueldb-replication/src/replica: accept metadata proposal and verified committed group evidence through qualified handoff. Validate exact group/configuration lineage, entry kind and scope, then only advance its coordinating metadata authority through declared verification. No election state, vote persistence, log-append or receiver role transition in this adapter. Fixture one old-side majority may not advance a joint-configuration metadata decision.

## Implementation acceptance R097-STORAGE-07

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate TERM-PROOF-ORDER: feed bounded authenticated same-group evidence at current qualified epoch alongside wrong-group higher term. Verify scope before term/state effects; only qualifying update can advance state under the named rule. Wrong-group message releases scratch and alters neither vote nor durable fence. Lose reply from a possibly durable accepted update; retain original exact evidence rather than reissuing under a new vote/scope.

## End-to-end schedule R101-T07-1

[Implementation schedule T07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t07) · [Step 2](../../../crates/samueldb-replication/src/replica.contract.md#end-to-end-schedule-r101-t07-2) · [Step 3](../../../crates/samueldb-cluster/src/health.contract.md#end-to-end-schedule-r101-t07-3). Documentary acceptance only; not executed.

T07 · Step 1 of 3. In separately qualified consensus, freeze current committed membership and term t; arrange a legitimate voter to persist a grant for candidate A. Interrupt before grant reply. Consensus may count authenticated persisted grants only for the current term/configuration and never count discovery or a duplicate transport packet as another vote.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Use R101-T07's fixed term and committed config, then drop the reply after an eligible node records one ballot for A. Independently compare persisted and observed grants by voter, membership and term. Duplicate transport replies or advertisements are not additional grants, and an unqualified peer cannot substitute for absent quorum or prove a leader.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require authenticated voter incarnation and committed membership from the group owner, then check term/config before persisting eligible ballot evidence. Deliver only distinct, qualified voter evidence for that exact term/config to leadership determination. Repeat replies, lost acknowledgements and discovered peers cannot fill a quorum or produce an authoritative leader.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Exact same-term durable authenticated ballots from eligible members may count once under committed configuration. Reply loss after persisted vote does not free the vote; repeated transport packet or same endpoint replacement cannot create a second ballot. If persistence or membership is not independently proved, exclude it from the claimed quorum and resolve original durable state before granting further authority.

## Master clause reconciliation R117 M19-008

[Pinned master clause M19-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L977-L977) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-008). Reviewed-partial; design only, runtime NotRun.

Separate disk-proved vote, current configuration and authenticated peer proof before counting one eligible ballot. A restarted voter with durable candidate A cannot grant a second same-term vote to B after a lost reply. No health/discovery or successful parsing substitutes for the reviewed protocol's owner state or quorum rule.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Qualified cluster deployment requires real committed membership and exactly persisted vote/term state, including interruption between persistence and reply. Without independent evidence of at-most-one legal vote, stop cluster launch and preserve uncertainty; management neither infers from health nor starts new writers, and local G1-V is not used as consensus evidence.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Consult current cluster membership, qualified replication facts and approved transaction/core boundaries without importing a concrete log or device provider into distributed. Accepted votes and decisions require exact durable evidence from lawful owners; this module cannot reconstruct the ballot by inspecting physical files. If proof is missing, withhold quorum/role claims rather than electing through discovery.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DT02: In the admitted consensus adapter retain membership, current term and election proof from the actual owner, then replay an older term’s otherwise-valid persistence receipt. Current majority eligibility excludes the old term receipt. Compare with a sufficient current-term trace and keep election, commit, and application observations distinct.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L27: Distributed decision and application evidence (R078) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-83B73FB2DDD42BEB200C-813FFB0E44 | 12 | requirement_group |
| REQ-83B73FB2DDD42BEB200C-6D2BA34116 | 17 | requirement_group |
| TEST-83B73FB2DDD42BEB200C-A2E94225D0 | 22 | evidence_group |
| TEST-83B73FB2DDD42BEB200C-E3641F06A0 | 55 | evidence_group |
| TEST-83B73FB2DDD42BEB200C-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input authenticated committed-group evidence plus metadata proposal and expected scope/configuration; output scoped verification or pending/refusal. Check its group and configuration lineage before handing applicable verified evidence to the metadata owner. A raw higher-term message from a wrong-group peer is not eligible evidence and cannot alter coordination authority; the qualified single-group replication owner alone applies term/vote/log transitions. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use the owning consensus layer rather than counting arbitrary network responses, preserving scope, epoch and known durable prefix.; existing IDs REQ-83B73FB2DDD42BEB200C-813FFB0E44, REQ-83B73FB2DDD42BEB200C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Consult current cluster membership, qualified replication facts and approved transaction/core boundaries without importing a concrete log or device provider into distributed. Accepted votes and decisions require exact durable evidence from lawful owners; this module cannot reconstruct the ballot by inspecting physical files. If proof is missing, withhold quorum/role claims rather than electing through discovery.; existing IDs TEST-83B73FB2DDD42BEB200C-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Exact same-term durable authenticated ballots from eligible members may count once under committed configuration. Reply loss after persisted vote does not free the vote; repeated transport packet or same endpoint replacement cannot create a second ballot. If persistence or membership is not independently proved, exclude it from the claimed quorum and resolve original durable state before granting further authority. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: R133-DT02: In the admitted consensus adapter retain membership, current term and election proof from the actual owner, then replay an older term’s otherwise-valid persistence receipt. Current majority eligibility excludes the old term receipt. Compare with a sufficient current-term trace and keep election, commit, and application observations distinct.; existing IDs TEST-83B73FB2DDD42BEB200C-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-83B73FB2DDD42BEB200C-813FFB0E44, REQ-83B73FB2DDD42BEB200C-6D2BA34116 and existing verification identifiers TEST-83B73FB2DDD42BEB200C-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified metadata proposal and group/configuration evidence to published decision or pending.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [routing.contract.md](routing.contract.md) · [coordinator.contract.md](coordinator.contract.md).

### Normative behaviour and paired acceptance

**REQ-83B73FB2DDD42BEB200C-R154-01.** Publication MUST require applicable certified majorities for exact proposal digest.

**TEST-83B73FB2DDD42BEB200C-R154-01 (NotRun; verifies REQ-83B73FB2DDD42BEB200C-R154-01).** NotRun — A receipt quorum covers digest X, but proposed routing update has digest Y; no publication.

**REQ-83B73FB2DDD42BEB200C-R154-02.** Pending proposal MUST NOT become committed from one prior-side majority in joint config.

**TEST-83B73FB2DDD42BEB200C-R154-02 (NotRun; verifies REQ-83B73FB2DDD42BEB200C-R154-02).** NotRun — Old majority votes and new quorum absent; stay pending with prior active map.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
