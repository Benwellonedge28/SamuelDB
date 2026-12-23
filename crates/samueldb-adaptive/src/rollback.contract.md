---
document_id: "SDB-DOC-E2F5BD88B66060F0C501"
title: "Rust contract: crates/samueldb-adaptive/src/rollback.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/rollback.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/rollback.contract.md"
implementation_path: "crates/samueldb-adaptive/src/rollback.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E2F5BD88B66060F0C501-9E73E878F3","REQ-E2F5BD88B66060F0C501-53D0C7ED15","REQ-E2F5BD88B66060F0C501-R152-01","REQ-E2F5BD88B66060F0C501-R152-02","REQ-E2F5BD88B66060F0C501-R165-01","REQ-E2F5BD88B66060F0C501-R193-01","REQ-E2F5BD88B66060F0C501-R195-01","REQ-E2F5BD88B66060F0C501-R196-01","REQ-E2F5BD88B66060F0C501-R233-01"]
test_ids: ["TEST-E2F5BD88B66060F0C501-2B1D6194EB","TEST-E2F5BD88B66060F0C501-34388968DE","TEST-E2F5BD88B66060F0C501-CC7556B990","TEST-E2F5BD88B66060F0C501-R152-01","TEST-E2F5BD88B66060F0C501-R152-02","TEST-E2F5BD88B66060F0C501-R165-01","TEST-E2F5BD88B66060F0C501-R193-01","TEST-E2F5BD88B66060F0C501-R195-01","TEST-E2F5BD88B66060F0C501-R196-01","TEST-E2F5BD88B66060F0C501-R233-01"]
referenced_requirement_ids: ["F52","F74","P099"]
prior_document_sha256: "db641eb1f9e8181dfa6653b52513f92966ff4652f79e120f28c0798519d756d7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "00e32fa7dd619013d9b150a717a85806273d0a0e8613681d53e593e0b149710a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E2F5BD88B66060F0C501-9E73E878F3","REQ-E2F5BD88B66060F0C501-53D0C7ED15"],"dependency":["TEST-E2F5BD88B66060F0C501-CC7556B990"],"verification":["TEST-E2F5BD88B66060F0C501-CC7556B990"]}}
paired_requirement_tests: [{"requirement":"REQ-E2F5BD88B66060F0C501-R152-01","test":"TEST-E2F5BD88B66060F0C501-R152-01","status":"NotRun"},{"requirement":"REQ-E2F5BD88B66060F0C501-R152-02","test":"TEST-E2F5BD88B66060F0C501-R152-02","status":"NotRun"},{"requirement":"REQ-E2F5BD88B66060F0C501-R165-01","test":"TEST-E2F5BD88B66060F0C501-R165-01","status":"NotRun"},{"requirement":"REQ-E2F5BD88B66060F0C501-R193-01","test":"TEST-E2F5BD88B66060F0C501-R193-01","status":"NotRun"},{"requirement":"REQ-E2F5BD88B66060F0C501-R195-01","test":"TEST-E2F5BD88B66060F0C501-R195-01","status":"NotRun"},{"requirement":"REQ-E2F5BD88B66060F0C501-R196-01","test":"TEST-E2F5BD88B66060F0C501-R196-01","status":"NotRun"},{"requirement":"REQ-E2F5BD88B66060F0C501-R233-01","test":"TEST-E2F5BD88B66060F0C501-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve owner-specific inverse/rebuild operation semantics and dependency/custody evidence."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/rollback.rs

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/199-adaptive-promotion-and-rollback.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/rollback.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized rollback request, original switch evidence and retained predecessor → owner-routed eligibility or refusal.

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Recheck current eligibility and exact predecessor without undoing subsequent committed data effects. Adaptive rollback does not own transaction/savepoint state.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject stale/closed/published child; never reverse durable root

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Child commits to parent staging and parent abort leaves no shared visible effect
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

An optional approved rollback records exact prior compatible artifact and effect scope. Reauthorize against current policy/dependencies and preserve data effects committed since trial. Revoked or no-longer-compatible prior state cannot become authority by pointer rollback; fail or replan rather than erasing legitimate later work.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M17-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-012), [M17-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-015), [M17-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-018).

For independently adopted advice, retain exact owner, prior qualified generation and switch evidence. Unexecuted advice produces no rollback effect, and a stale advice record cannot reconstruct old routing or index state after reclamation. Irreversible compaction cannot promise rollback from erased bytes.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedRollbackRequest, retained prior compatible artifact and current decision evidence; output owner-routed eligible rollback or refusal. Verify switch generation, current policy and preservation of later committed effects before any pointer operation; release prior pin only after authoritative handback/known decision. Fixture: prior compatible index can be reselected via owner without reverting data; removed stale artifact or revoked rollback right refuses.

## Paired interface R089 · Q12

[Integration rule Q12](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q12) · [Counterpart](../../../crates/samueldb-adaptive/src/policy.contract.md).

Q12 · Consumer of adaptive policy and owning actuation evidence. Require current rollback eligibility and retained compatible exact predecessor plus proof that later committed effects remain intact; ask owner for decision, never act as transaction savepoint rollback. Fixture: eligible old index may regain lookup role without data rollback; a reclaimed predecessor or stale grant refuses with no generation switch.

## Implementation acceptance R094-QUERY-26

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A26 predecessor lost. In separately authorized optional scenario retain compatible index generation g1 under scoped evidence and current data at g2; request owner-mediated reselect of g1 only if it still proves coverage without reverting later committed data. Control remove g1's eligible predecessor/coverage evidence and require refusal with unchanged active generation. Record owner switch outcome and preserve all post-trial writes; this is not transaction rollback.

## End-to-end schedule R100-Q08-3

[Implementation schedule Q08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q08) · [Step 1](../../../crates/samueldb-adaptive/src/compression_advisor.contract.md#end-to-end-schedule-r100-q08-1) · [Step 2](../../../crates/samueldb-adaptive/src/storage_advisor.contract.md#end-to-end-schedule-r100-q08-2). Documentary acceptance only; not executed.

Q08 role 3. Only if independent owner actually approved and adopted T, qualify exact compatible retained predecessor plus live rollback authority and no lost later effects. Positive owner-routed revert may retain logical committed data; control no switch ever happened or predecessor cover reclaimed => refuse/no action, no guessed reconstruction or transaction rollback semantics. Keep actual switch/rollback decision evidence separate from recommendation lifecycle.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Observe actual owner switch, retained prior compatible artifact, current policy and committed writes made after the original adoption. Independent before/after replay proves only admitted physical choice changed and later logical effects survived. Missing predecessor cover, expired grant or fabricated rollback when previous recommendation never activated must refuse; any data regression or erased later receipts blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Accept only independently authorized owner switch evidence, current governance approval and retained compatible predecessor from allowed interfaces. Prepare private eligibility and pass to existing actuation owner; adaptive does not own data replay, catalog switch or transaction rollback. Missing actual prior switch, stale authority or unprovable preservation of later effects refuses; a recommendation by itself cannot mint rollback rights or recover reclaimed bytes.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If existing actuation owner verifies actual prior switch, current approval and compatible retained predecessor with later data preserved, it may consider scoped reversion through existing fenced decision. If advice never ran, predecessor is absent or grant stale, refuse/no effect; drop provisional predecessor leases and retain current generation. Do not reconstruct old authority or replay transaction rollback to account for missing physical state.

## Master clause reconciliation R117 M17-030

[Pinned master clause M17-030](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L945-L945) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m17-030). Reviewed-partial; design only, runtime NotRun.

Treat reelection of a compatible retained prior physical generation as a new scoped decision against current state, not reversal of historical commit positions. Require that newer committed data effects are still durably reachable and any displaced active artifact remains pinned for its admitted readers. If an irreversible reclaim or lost predecessor breaks verified reversibility, refuse or use independently qualified safe alternative, never reconstruct authority by resetting metadata.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later independently governed adaptive physical rollback, not a G1-V abort/savepoint feature. Require original known owner switch, current scoped approval, compatible predecessor coverage and preservation of later committed data, with retained reader/resource proof. While gated refuse rollback/automatic compensation; local G1-V can still abort unpublished overlay but cannot restore pre-switch artifacts or revoke committed results.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Accept validated switch history and exact retained predecessor under permitted governance/storage-api and scoped resource contracts. A qualified owner performs known guarded switch, not adaptive code importing transaction rollback, catalog writer or recovery internals. If predecessor cover, current approval or preservation of later effects is unproved, refuse rather than reconstruct state or erase newer transactions under a rollback label.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Separately authorized synthetic physical switch B→T plus later commits x,y has qualified retained B compatible with current effects. Independent replay of owner-issued known reselect verifies x,y still reachable, with pins observed and no logical rollback. Controls remove retained B proof, revoke approval or omit original switch; no action. Retain actual owner decision, predecessor/current coverage and post-switch write parity rather than service-local restoration claim.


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
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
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
| Recovery | L1: Rust contract: crates/samueldb-adaptive/src/rollback.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R123 | Review section |
| Observability | L63: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E2F5BD88B66060F0C501-9E73E878F3 | 14 | requirement_group |
| REQ-E2F5BD88B66060F0C501-53D0C7ED15 | 19 | requirement_group |
| TEST-E2F5BD88B66060F0C501-2B1D6194EB | 24 | evidence_group |
| TEST-E2F5BD88B66060F0C501-34388968DE | 63 | evidence_group |
| TEST-E2F5BD88B66060F0C501-CC7556B990 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input AuthorizedRollbackRequest, retained prior compatible artifact and current decision evidence; output owner-routed eligible rollback or refusal. Verify switch generation, current policy and preservation of later committed effects before any pointer operation; release prior pin only after authoritative handback/known decision. Fixture: prior compatible index can be reselected via owner without reverting data; removed stale artifact or revoked rollback right refuses. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Recheck current eligibility and exact predecessor without undoing subsequent committed data effects. Adaptive rollback does not own transaction/savepoint state.; existing IDs REQ-E2F5BD88B66060F0C501-9E73E878F3, REQ-E2F5BD88B66060F0C501-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R126; L98: Accept validated switch history and exact retained predecessor under permitted governance/storage-api and scoped resource contracts. A qualified owner performs known guarded switch, not adaptive code importing transaction rollback, catalog writer or recovery internals. If predecessor cover, current approval or preservation of later effects is unproved, refuse rather than reconstruct state or erase newer transactions under a rollback label.; existing IDs TEST-E2F5BD88B66060F0C501-CC7556B990 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R112; L80: If existing actuation owner verifies actual prior switch, current approval and compatible retained predecessor with later data preserved, it may consider scoped reversion through existing fenced decision. If advice never ran, predecessor is absent or grant stale, refuse/no effect; drop provisional predecessor leases and retain current generation. Do not reconstruct old authority or replay transaction rollback to account for missing physical state. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R135; L104: Separately authorized synthetic physical switch B→T plus later commits x,y has qualified retained B compatible with current effects. Independent replay of owner-issued known reselect verifies x,y still reachable, with pins observed and no logical rollback. Controls remove retained B proof, revoke approval or omit original switch; no action. Retain actual owner decision, predecessor/current coverage and post-switch write parity rather than service-local restoration claim.; existing IDs TEST-E2F5BD88B66060F0C501-CC7556B990 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E2F5BD88B66060F0C501-9E73E878F3, REQ-E2F5BD88B66060F0C501-53D0C7ED15 and existing verification identifiers TEST-E2F5BD88B66060F0C501-CC7556B990 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Consumes approved rollback request, exact prior compatible artifact, original switch evidence and current dependency/policy state; returns owner-routed eligibility or refusal. It cannot rewind the data owner or transaction authority.

Related controlling paths: [199-adaptive-promotion-and-rollback.md](../../../docs/implementation/199-adaptive-promotion-and-rollback.md) · [policy.contract.md](policy.contract.md) · [recommendation.contract.md](recommendation.contract.md).


**REQ-E2F5BD88B66060F0C501-R152-01.** Adaptive rollback MUST preserve all subsequently committed authoritative data effects when reverting an eligible optimizer artifact.

**TEST-E2F5BD88B66060F0C501-R152-01 (NotRun; verifies REQ-E2F5BD88B66060F0C501-R152-01).** NotRun: Promote plan P2 over P1, commit a separate write W while P2 is active, then authorize rollback to P1. Assert the compatible optimizer selection changes only through the owner route, W remains committed and a fresh read returns W.

**REQ-E2F5BD88B66060F0C501-R152-02.** If the predecessor is no longer compatible or authorized under current evidence, the rollback MUST refuse or replan without using predecessor status as an override.

**TEST-E2F5BD88B66060F0C501-R152-02 (NotRun; verifies REQ-E2F5BD88B66060F0C501-R152-02).** NotRun: Promote P2, retire a dependency required by P1, then request rollback using original switch evidence. Assert no P1 activation, no transaction undo, and refusal/replan evidence references the retired dependency.

**Applicability:** Determinism compares pinned artifact and switch evidence, not wall time. Durable transaction history and actual plan installation stay with the designated data/plan authorities. Existing source contract's generic child-abort acceptance is not sufficient to establish adaptive rollback behavior.

**Open before D4:** Exact revalidation and rollback handoff protocol, concurrent switch arbitration and runtime evidence remain unverified; documentation does not activate automatic promotion or rollback.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [controllers.contract.md](controllers.contract.md) · [recommendation.contract.md](recommendation.contract.md).

**REQ-E2F5BD88B66060F0C501-R165-01.** MUST report rollback intent separately from owner-confirmed rollback. A lost reply or changed owner generation must not synthesize restored policy or start another mutation under a new key.

**TEST-E2F5BD88B66060F0C501-R165-01 (NotRun; verifies REQ-E2F5BD88B66060F0C501-R165-01).** NotRun: Simulate an owner rollback acknowledgment being lost, then a separate generation change. Retain unknown original intent; no duplicate rollback and no claim restored readiness.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

A retained predecessor is an eligibility input, not authority to rewind state. Check every dependent generation and pin since the original owner switch, current policy and independent rollback semantics. If original outcome remains unresolved, resolve it first; if later mutations make replacement unsafe, keep current published state and require owner/operator resolution.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [199-adaptive-promotion-and-rollback.md](../../../docs/implementation/199-adaptive-promotion-and-rollback.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-E2F5BD88B66060F0C501-R193-01.** Rollback eligibility MUST separate predecessor availability from safe restoration in the presence of intervening committed effects.

**TEST-E2F5BD88B66060F0C501-R193-01 (NotRun; verifies REQ-E2F5BD88B66060F0C501-R193-01).** Owner switched g1→g2 and wrote row R only in g2; g1 still retained. Proposal to reassign pointer to g1 would remove R: return ineligible or owner-safe migration proposal, no root switch. Lost rollback response remains unresolved by original identity.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve owner-specific inverse/rebuild operation semantics and dependency/custody evidence..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

EvaluateRollback(original owner outcome evidence,current generation,retained predecessor,dependency/write/pin evidence,requested inverse authorization,current policy,grant)→ResolveOriginal|NeedsOperator|EligibleIntent. This is private fixture evidence eligibility evaluation, no inverse execution or receipt claim. If original outcome unresolved, return ResolveOriginal tied to same operation identity, before interpreting rollback feasibility. Otherwise require exact owner-confirmed applied switch receipt, matching current generation, retained predecessor proof, no newer writes/consumers or unsafe pins, full dependent-owner/required capability coverage, separately granted inverse action exact tuple and current scope. If any required evidence missing or disproves safety, NeedsOperator; only complete eligible proof yields EligibleIntent, never auto-reassign. Do not alter previous owner outcome even after report failure.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [199-adaptive-promotion-and-rollback.md](../../../docs/implementation/199-adaptive-promotion-and-rollback.md) · [400-r059-adaptive-policy-contract.md](../../../docs/implementation/400-r059-adaptive-policy-contract.md).

**REQ-E2F5BD88B66060F0C501-R195-01.** Rollback advisory MUST distinguish original unresolved outcome, unsafe restoration and fully qualified intent, never mutate owner state.

**TEST-E2F5BD88B66060F0C501-R195-01 (NotRun; verifies REQ-E2F5BD88B66060F0C501-R195-01).** AL13 original unresolved => same-ID ResolveOriginal. Original applied g1→g2, intervening write R means NeedsOperator even with retained g1. Complete matching receipt/no intervening effects/approved inverse gives EligibleIntent only. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/rollback.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E2F5BD88B66060F0C501-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/rollback.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E2F5BD88B66060F0C501-R196-01 (NotRun; verifies REQ-E2F5BD88B66060F0C501-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/rollback.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-E2F5BD88B66060F0C501-R233-01.** Original unresolved operation returns same-ID resolution intent; applied synthetic exact receipt/current generation/matching retained predecessor, intervening effects, pins, dependent coverage and separate inverse tuple checked before intent only. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-E2F5BD88B66060F0C501-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL13 unresolved same ID; intervening write needs operator, exact approved inverse eligible intent only. Verify selected actual source and default-off graph separately, no production qualification.
