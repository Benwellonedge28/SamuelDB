---
document_id: "SDB-DOC-0F6157AEBBF510B3CFDF"
title: "Rust contract: crates/samueldb-distributed/src/coordinator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/coordinator.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/coordinator.contract.md"
implementation_path: "crates/samueldb-distributed/src/coordinator.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0F6157AEBBF510B3CFDF-9E73E878F3","REQ-0F6157AEBBF510B3CFDF-53D0C7ED15","REQ-0F6157AEBBF510B3CFDF-R154-01","REQ-0F6157AEBBF510B3CFDF-R154-02","REQ-0F6157AEBBF510B3CFDF-R193-01","REQ-0F6157AEBBF510B3CFDF-R195-01","REQ-0F6157AEBBF510B3CFDF-R196-01"]
test_ids: ["TEST-0F6157AEBBF510B3CFDF-2B1D6194EB","TEST-0F6157AEBBF510B3CFDF-82B97136A0","TEST-0F6157AEBBF510B3CFDF-D4C24235AF","TEST-0F6157AEBBF510B3CFDF-R154-01","TEST-0F6157AEBBF510B3CFDF-R154-02","TEST-0F6157AEBBF510B3CFDF-R193-01","TEST-0F6157AEBBF510B3CFDF-R195-01","TEST-0F6157AEBBF510B3CFDF-R196-01"]
referenced_requirement_ids: ["F31","F32","F33","P099"]
prior_document_sha256: "101d9d759fd0e6db72f3a596e03ba4803ca3c414cbcf72c343873cb37a6c5c74"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c263d81dc2e39abd3a703de738fc3e80ba6832ea8403988b5f00381432287167"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0F6157AEBBF510B3CFDF-9E73E878F3","REQ-0F6157AEBBF510B3CFDF-53D0C7ED15"],"dependency":["TEST-0F6157AEBBF510B3CFDF-D4C24235AF"],"verification":["TEST-0F6157AEBBF510B3CFDF-D4C24235AF"]}}
paired_requirement_tests: [{"requirement":"REQ-0F6157AEBBF510B3CFDF-R154-01","test":"TEST-0F6157AEBBF510B3CFDF-R154-01","status":"NotRun"},{"requirement":"REQ-0F6157AEBBF510B3CFDF-R154-02","test":"TEST-0F6157AEBBF510B3CFDF-R154-02","status":"NotRun"},{"requirement":"REQ-0F6157AEBBF510B3CFDF-R193-01","test":"TEST-0F6157AEBBF510B3CFDF-R193-01","status":"NotRun"},{"requirement":"REQ-0F6157AEBBF510B3CFDF-R195-01","test":"TEST-0F6157AEBBF510B3CFDF-R195-01","status":"NotRun"},{"requirement":"REQ-0F6157AEBBF510B3CFDF-R196-01","test":"TEST-0F6157AEBBF510B3CFDF-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact coordinator persistence/decision codec and checked transition protocol remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["DT1-LEDGER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/coordinator.rs

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/192-distributed-durable-decision-fencing.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/coordinator.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Replicated participant register, sorted spans and authenticated prepare receipts → durable transaction decision or resolution handle.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind all votes to scoped transaction and coordinator epoch, persist one consensus-backed decision, and return previous decision for matching replay.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OutcomeUnknown or DecisionMismatch never synthesizes abort or another decision on timeout.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Kill the coordinator after durable commit but before response and assert new leader resolves the same decision and no participant is aborted.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Distributed decision and application evidence (R078)

Distinguish KnownPreparing, KnownTerminal and AuthorityUnavailable. KnownPreparing requires a fresh fenced read of the enrolled home ledger; stale cache cannot show a current state. Immutable terminal still reauthorizes current disclosure. A failover can decide Abort after a cached Preparing.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-011), [M06-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-012), [M07-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-002), [M07-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-003), [M19-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m19-001), [M19-035](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m19-035), [M56-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-018).

Propagate scoped operation identity and membership fence from admitted coordinator to ordered participants; require durable evidence before controlled cross-participant publication. If a prepared participant temporarily cannot contact decision authority, preserve in-doubt. An optional distributed coordinator does not get created by an embedded or offline profile and cannot treat local read success as global completion.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input exact admitted route and participant roster, original scoped operation identity, effect digest and qualified prepare attestations; output one immutable decision proposal plus unresolved state when evidence is incomplete. Match every attestation to the pinned roster before requesting its existing decision authority: duplicate evidence for A cannot fill B's slot. Release transient fanout resources on timeout, retaining prepared proof and resolver identity. No synthesized abort when decision outcome cannot be proved.

## Paired interface R089 · T08

[Integration rule T08](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t08) · [Counterpart](../../../crates/samueldb-distributed/src/routing.contract.md).

T08 consumer of samueldb-distributed/src/routing: compare redirect hint to exact original coordinator group and admit only verified succession. If possibly accepted Begin has no reachable authorized coordinator, keep original resolution identity and unresolved disposition. Resolving through next eligible replica of the same home is allowed when independently verified; a new group or altered participant roster is not a fallback.

## Implementation acceptance R094-ROOT-16

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-16. Model one operation ID at logical home C with participants A and B. After A prepares, relay one valid-looking redirect to alternate group D; coordinator preserves original home, returns unresolved if unreachable and admits no new Begin at D. Then independently prove eligible successor of C and recover original decision once. Measure exact enrolled operation count and separately authorized receipt resolution, not transport messages.

## End-to-end schedule R098-T04-2

[Implementation schedule T04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t04) · [Step 1](../../../crates/samueldb-distributed/src/routing.contract.md#end-to-end-schedule-r098-t04-1) · [Step 3](../../../crates/samueldb-distributed/src/recovery.contract.md#end-to-end-schedule-r098-t04-3). Documentary acceptance only; not executed.

T04 · Step 2 of 3, hold enrolled authority. After A prepares, current C unreachable and D responsive. Keep original C and participant bindings, mark in-doubt absent verified decision, retain required enrolled/prepared proof; do not manufacture abort or count A twice. Positive independently verified successor of C can resolve exact K and authorize original result, not enlarge roster.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T04 bind the original C enrollment, exact prepared participant A and responsive alternative D. Block decision reads at C while preserving prepared evidence. Use a separate observer to prove D did not decide or write the transaction and A's protection stayed. A timeout must not generate a known abort or let D infer authority from availability.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Only wire the optional distributed path after exact scoped routing, membership and authenticated participant contracts are separately qualified. Enroll the exact spans and persist only the original common decision under the named authority. Hand application teams that proof, never an election inferred from discovery; missing coordinator evidence leaves prepared state in doubt, not a local abort.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Where authoritative current enrollment and common terminal decision are verified, return that decision to the original participant apply owners. If the authoritative home is unreachable after preparation, retain participant protections and keep outcome unresolved, even if another coordinator can be contacted. A duplicate validated receipt authorizes no new decision or operation; resume original lookup only under applicable current authority.

## Master clause reconciliation R117 M19-012

[Pinned master clause M19-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L981-L981) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-012). Reviewed-partial; design only, runtime NotRun.

After authoritative enrollment, keep the original coordinator for all prepared work until qualified decision resolution. A reachable redirect cannot assume authority just because the old coordinator times out; preserve exact participants and original intent. Verified common decision and its participant apply statuses are separate records.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later independently qualified distributed work only, not positive proof in G1-V/D1C. Gate on exact enrolled spans, justified authoritative outcome, and tested independently scoped Prepare/application visibility before shipping coordination. Preserve unresolved participants/holds when master proof is unavailable rather than masking distributed behavior as local success.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Coordinate by the allowed cluster, replication, transaction, security and foundational seams. Do not add direct WAL/storage-native or query ownership to reconstruct a local decision. If exact admitted enrollment and verified shared decision proof are unavailable, keep the original scoped work unresolved instead of interpreting one participant's log or confirmation as global success.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DT01: Enroll A and B in one DT1 identity. Collect valid A prepare, then deliver a B receipt bound to a different request digest, before replacing it with the correct one. Independent admission sheet permits no commit before both verified receipts and the qualified isolation/authorization fence. Retain coordinator log references and separately record each effect application.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R112 | Review section |
| Serialization | L73: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R122 | Review section |
| Observability | L29: Distributed decision and application evidence (R078) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0F6157AEBBF510B3CFDF-9E73E878F3 | 14 | requirement_group |
| REQ-0F6157AEBBF510B3CFDF-53D0C7ED15 | 19 | requirement_group |
| TEST-0F6157AEBBF510B3CFDF-2B1D6194EB | 24 | evidence_group |
| TEST-0F6157AEBBF510B3CFDF-82B97136A0 | 63 | evidence_group |
| TEST-0F6157AEBBF510B3CFDF-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input exact admitted route and participant roster, original scoped operation identity, effect digest and qualified prepare attestations; output one immutable decision proposal plus unresolved state when evidence is incomplete. Match every attestation to the pinned roster before requesting its existing decision authority: duplicate evidence for A cannot fill B's slot. Release transient fanout resources on timeout, retaining prepared proof and resolver identity. No synthesized abort when decision  […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Bind all votes to scoped transaction and coordinator epoch, persist one consensus-backed decision, and return previous decision for matching replay.; existing IDs REQ-0F6157AEBBF510B3CFDF-9E73E878F3, REQ-0F6157AEBBF510B3CFDF-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R126; L98: Coordinate by the allowed cluster, replication, transaction, security and foundational seams. Do not add direct WAL/storage-native or query ownership to reconstruct a local decision. If exact admitted enrollment and verified shared decision proof are unavailable, keep the original scoped work unresolved instead of interpreting one participant's log or confirmation as global success.; existing IDs TEST-0F6157AEBBF510B3CFDF-D4C24235AF | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R112; L80: Where authoritative current enrollment and common terminal decision are verified, return that decision to the original participant apply owners. If the authoritative home is unreachable after preparation, retain participant protections and keep outcome unresolved, even if another coordinator can be contacted. A duplicate validated receipt authorizes no new decision or operation; resume original lookup only under applicable current authority. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R133; L104: R133-DT01: Enroll A and B in one DT1 identity. Collect valid A prepare, then deliver a B receipt bound to a different request digest, before replacing it with the correct one. Independent admission sheet permits no commit before both verified receipts and the qualified isolation/authorization fence. Retain coordinator log references and separately record each effect application.; existing IDs TEST-0F6157AEBBF510B3CFDF-D4C24235AF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0F6157AEBBF510B3CFDF-9E73E878F3, REQ-0F6157AEBBF510B3CFDF-53D0C7ED15 and existing verification identifiers TEST-0F6157AEBBF510B3CFDF-D4C24235AF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Participant register and verified prepare receipts to durable decision or original resolution handle.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [transaction.contract.md](transaction.contract.md) · [recovery.contract.md](recovery.contract.md).

### Normative behaviour and paired acceptance

**REQ-0F6157AEBBF510B3CFDF-R154-01.** Coordinator MUST validate every enrolled prepare receipt against exact transaction and effects.

**TEST-0F6157AEBBF510B3CFDF-R154-01 (NotRun; verifies REQ-0F6157AEBBF510B3CFDF-R154-01).** NotRun — Participant B returns prepare for T2 instead of T1; T1 cannot commit.

**REQ-0F6157AEBBF510B3CFDF-R154-02.** Coordinator MUST resolve a lost durable decision response via original identity without rewriting decision.

**TEST-0F6157AEBBF510B3CFDF-R154-02 (NotRun; verifies REQ-0F6157AEBBF510B3CFDF-R154-02).** NotRun — Commit T at index 61, crash before reply, elect new leader; T resolves same decision.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind Begin to one logical coordinator incarnation, operation/digest, sorted exact participant-set and range generations. Once Begin is durable, its participant set is immutable; collect prepare evidence keyed by participant and known scope, choose decision only by registered rule; a missing participant cannot be counted using a duplicate response.

Readiness: targeted design refinement only. Exact coordinator persistence/decision codec and checked transition protocol remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md).

**REQ-0F6157AEBBF510B3CFDF-R193-01.** Coordinator MUST refuse terminal commit while prepare evidence lacks one exact enrolled participant or belongs to a different enrollment generation.

**TEST-0F6157AEBBF510B3CFDF-R193-01 (NotRun; verifies REQ-0F6157AEBBF510B3CFDF-R193-01).** Begin P,Q,R; receive P twice and Q once; no Commit. Later R sends proof from stale range epoch, still no commit. Retain Begin for resolution.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact coordinator persistence/decision codec and checked transition protocol remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate sorted complete enrolment and matching prepares with immutable operation/full participant key, permit CommitCandidate only after full exact merge and independent markers. Record simulated terminal on matching event, never mutate enrolled set.

Scoped only to DT1-LEDGER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [192-distributed-durable-decision-fencing.md](../../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-0F6157AEBBF510B3CFDF-R195-01.** Coordinator model MUST require every distinct exact participant and preserve original decision.

**TEST-0F6157AEBBF510B3CFDF-R195-01 (NotRun; verifies REQ-0F6157AEBBF510B3CFDF-R195-01).** DTM-01–02 duplicate P or missing R cannot commit; repeated same terminal Existing.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/coordinator.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DT1-LEDGER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0F6157AEBBF510B3CFDF-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/coordinator.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0F6157AEBBF510B3CFDF-R196-01 (NotRun; verifies REQ-0F6157AEBBF510B3CFDF-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/coordinator.contract.md membership and scope DT1-LEDGER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-0F6157AEBBF510B3CFDF-R235-01.** Complete sorted unique enrolment and prepare evidence, ordered exact merge, missing/stale/foreign no commit candidate, participant set immutable. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-0F6157AEBBF510B3CFDF-R235-01 (NotRun in design; verifies REQ-0F6157AEBBF510B3CFDF-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
