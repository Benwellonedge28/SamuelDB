---
document_id: "SDB-DOC-5E904045869AC7CD6053"
title: "Rust contract: crates/samueldb-replication/src/verification.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/verification.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/verification.contract.md"
implementation_path: "crates/samueldb-replication/src/verification.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5E904045869AC7CD6053-813FFB0E44","REQ-5E904045869AC7CD6053-6D2BA34116","REQ-5E904045869AC7CD6053-R154-01","REQ-5E904045869AC7CD6053-R154-02","REQ-5E904045869AC7CD6053-R193-01","REQ-5E904045869AC7CD6053-R195-01","REQ-5E904045869AC7CD6053-R196-01"]
test_ids: ["TEST-5E904045869AC7CD6053-A2E94225D0","TEST-5E904045869AC7CD6053-A430D5F66D","TEST-5E904045869AC7CD6053-AB7845C4C1","TEST-5E904045869AC7CD6053-R154-01","TEST-5E904045869AC7CD6053-R154-02","TEST-5E904045869AC7CD6053-R193-01","TEST-5E904045869AC7CD6053-R195-01","TEST-5E904045869AC7CD6053-R196-01"]
referenced_requirement_ids: ["F29","F30","F31"]
prior_document_sha256: "205067809e258cf98d6d2a524e045c6bfce7b36d27c852add14fbd42b01e18bf"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2bce369214317421413ffcd9a7c61a7b22cb0b98f206635442963205a7cbc763"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5E904045869AC7CD6053-813FFB0E44","REQ-5E904045869AC7CD6053-6D2BA34116"],"dependency":["TEST-5E904045869AC7CD6053-AB7845C4C1"],"verification":["TEST-5E904045869AC7CD6053-AB7845C4C1"]}}
paired_requirement_tests: [{"requirement":"REQ-5E904045869AC7CD6053-R154-01","test":"TEST-5E904045869AC7CD6053-R154-01","status":"NotRun"},{"requirement":"REQ-5E904045869AC7CD6053-R154-02","test":"TEST-5E904045869AC7CD6053-R154-02","status":"NotRun"},{"requirement":"REQ-5E904045869AC7CD6053-R193-01","test":"TEST-5E904045869AC7CD6053-R193-01","status":"NotRun"},{"requirement":"REQ-5E904045869AC7CD6053-R195-01","test":"TEST-5E904045869AC7CD6053-R195-01","status":"NotRun"},{"requirement":"REQ-5E904045869AC7CD6053-R196-01","test":"TEST-5E904045869AC7CD6053-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact challenge, logical coverage and authenticated comparison representation remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/verification.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/verification.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated same-frontier replica proof and qualified source reference → ComparableMatch, Divergence or repair refusal.

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check scope, config epoch and typed logical frontier before comparing roots, and quarantine incomparable or damaged evidence without adopting it as authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
IncomparableProof or IntegrityFailure prevents evidence promotion and blocks unqualified repair.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two physically different encrypted copies with same verified logical root agree; an equal supplied hash at a different frontier is not proof.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Per-source shard copy convergence (R077)

Compare canonical scoped logical roots and range coverage at each source terminal fence, independently of raw payload equality or row counts. Verify split children are disjoint and their union proves parent coverage, including tombstones and qualified no-effect evidence.

## Repair against the authoritative root (R077)

Qualify a repair donor only for the exact anchored lineage/cut and complete affected/unaffected closure including terminal evidence. For exact physical mode authenticate byte length/digest and protected object identity; logical equality alone does not satisfy the physical descriptor.

## Reconfiguration identity and vote qualification (R078)

Bind learner qualification to exact frontier, group/store incarnation, candidate process generation and profile. Numeric applied index equality after restart cannot reuse old promotion evidence; requalify current read/role witness.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CompareReplicaEvidence accepts independently authorized source and replica observations for one exact frontier, membership epoch and logical coverage role. Qualify comparability before comparing digest or canonical values; mismatched cut yields incomparable, not benign match or repair eligibility. Matching row digest with missing terminal receipt cover is insufficient for qualified full replica verification. Keep repair planning and authority-changing adoption separately authorized.

## Paired interface R091 · M09

[Integration rule M09](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m09) · [Counterpart](../../../crates/samueldb-replication/src/repair.contract.md).

M09 producer for replication/src/repair: report exact comparable source scope, frontier, expected artifact and trust identity plus divergence or unverified evidence. Equal content under distinct incarnation is not repair eligibility. A digest matching an untrusted sibling can be structurally observed but must not authorize selecting that sibling as source.

## Implementation acceptance R094-ROOT-18

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-18. Compare verified immutable peer observations at same group lineage, epoch, frontier and role inventory. Matching logical row digest with omitted terminal abort proof must be incomplete for a required full replica witness. Equal role/bytes from foreign incarnation is incomparable, not simply corrupt. Record comparability verdict before comparing canonical payloads; no repair/adoption invoked by this fixture.

## End-to-end schedule R100-T06-1

[Implementation schedule T06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t06) · [Step 2](../../../crates/samueldb-replication/src/repair.contract.md#end-to-end-schedule-r100-t06-2) · [Step 3](../../../crates/samueldb-replication/src/lag.contract.md#end-to-end-schedule-r100-t06-3). Documentary acceptance only; not executed.

T06 · Step 1 of 3. Compare scope T, epoch E, logical frontier c42 using authoritative expected root R, verified healthy candidate H and damaged receiver D. Record divergence only for comparable evidence. Same claimed root at c41 must be incomparable, not a repair source.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-T06 capture predicate evidence for comparable store/group/epoch/frontier before root comparison. Independent root input A at c42 and equal claimed digest at c41 cannot yield ComparableMatch or a repair source. The verdict and lack of downstream repair authority both need observation; an equal digest string is not an oracle.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Gather authenticated target and reference root evidence with exact group, incarnation, topology/term and comparable frontier from their owners. Compare logical root only after applicability, then hand mismatch/comparability to repair without conferring adoption authority. An identical supplied digest at another cut must not validate copy, readiness or repair scope.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An authenticated scope/group, config epoch and comparable frontier let verification distinguish matched logical root from divergence. If an equal supplied hash refers to another frontier, the proof is incomparable rather than repair authority. Missing or damaged evidence stays quarantined or preserved as required; rerun only with same-scope independent proof, not a different receiver's accepted result.

## Master clause reconciliation R117 M19-032

[Pinned master clause M19-032](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1011-L1011) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-032). Reviewed-partial; design only, runtime NotRun.

Compare canonical logical roots only after proving common scoped identity, applicable configuration and exact comparable frontier. A supplied equal hash at another cut is not verification and cannot qualify repair. Keep proven match, comparable divergence and missing proof distinct in the handoff to qualified repair.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later replica verification proves common scope, epoch and comparable logical frontier before comparing roots. Equal hash at another cut counts as incomparable, not verified. Keep affected repair/promotion disabled until both match and divergence/incomparable branches produce independently reviewed evidence; read-only verification still confers no authority.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use committed cluster identity, comparison evidence from approved storage interfaces/log/transaction and bounded role proof. A concrete provider import or reverse dependency on distributed cannot confer equal-frontier authority. With identical bytes at another cut, report incomparable rather than granting repair eligibility or extending the scope.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-REPF16: Compare equal digest bytes at different typed frontiers, then unequal independently computed roots at the same authenticated frontier. The first is incomparable, not a match; the second is scoped divergence, not repair authorization. Retain exact coordinate and root tuples and prove the verifier did not submit any replacement command.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L97: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L63: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Rust contract: crates/samueldb-replication/src/verification.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5E904045869AC7CD6053-813FFB0E44 | 12 | requirement_group |
| REQ-5E904045869AC7CD6053-6D2BA34116 | 17 | requirement_group |
| TEST-5E904045869AC7CD6053-A2E94225D0 | 22 | evidence_group |
| TEST-5E904045869AC7CD6053-A430D5F66D | 63 | evidence_group |
| TEST-5E904045869AC7CD6053-AB7845C4C1 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R088; L44: CompareReplicaEvidence accepts independently authorized source and replica observations for one exact frontier, membership epoch and logical coverage role. Qualify comparability before comparing digest or canonical values; mismatched cut yields incomparable, not benign match or repair eligibility. Matching row digest with missing terminal receipt cover is insufficient for qualified full replica verification. Keep repair planning and authority-changing adoption separately authorized. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check scope, config epoch and typed logical frontier before comparing roots, and quarantine incomparable or damaged evidence without adopting it as authority.; existing IDs REQ-5E904045869AC7CD6053-813FFB0E44, REQ-5E904045869AC7CD6053-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R127; L98: Use committed cluster identity, comparison evidence from approved storage interfaces/log/transaction and bounded role proof. A concrete provider import or reverse dependency on distributed cannot confer equal-frontier authority. With identical bytes at another cut, report incomparable rather than granting repair eligibility or extending the scope.; existing IDs TEST-5E904045869AC7CD6053-AB7845C4C1 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R116; L80: An authenticated scope/group, config epoch and comparable frontier let verification distinguish matched logical root from divergence. If an equal supplied hash refers to another frontier, the proof is incomparable rather than repair authority. Missing or damaged evidence stays quarantined or preserved as required; rerun only with same-scope independent proof, not a different receiver's accepted result. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R132; L104: R132-REPF16: Compare equal digest bytes at different typed frontiers, then unequal independently computed roots at the same authenticated frontier. The first is incomparable, not a match; the second is scoped divergence, not repair authorization. Retain exact coordinate and root tuples and prove the verifier did not submit any replacement command.; existing IDs TEST-5E904045869AC7CD6053-AB7845C4C1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5E904045869AC7CD6053-813FFB0E44, REQ-5E904045869AC7CD6053-6D2BA34116 and existing verification identifiers TEST-5E904045869AC7CD6053-AB7845C4C1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authenticated comparable replica frontier plus qualified source to match/divergence/refusal.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../../docs/implementation/crates/replication.md) · [repair.contract.md](repair.contract.md) · [replica.contract.md](replica.contract.md).

### Normative behaviour and paired acceptance

**REQ-5E904045869AC7CD6053-R154-01.** Verification MUST compare identical logical frontier scope, not hash alone.

**TEST-5E904045869AC7CD6053-R154-01 (NotRun; verifies REQ-5E904045869AC7CD6053-R154-01).** NotRun — Same digest at indexes 40 and 41 from different configurations; not comparable match.

**REQ-5E904045869AC7CD6053-R154-02.** Verification MUST distinguish different physical encodings from logical divergence.

**TEST-5E904045869AC7CD6053-R154-02 (NotRun; verifies REQ-5E904045869AC7CD6053-R154-02).** NotRun — Two independently verified encrypted representations of same logical root at same frontier qualify match; malformed proof refuses.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Compare logical evidence only with same scope, group/incarnation/config, exact committed cut and authenticated challenge; physical checks distinct. Incomparable coordinates do not establish corruption; same-cut comparable complete mismatch requires quarantine rather than majority voting bytes.

Readiness: targeted design refinement only. Exact challenge, logical coverage and authenticated comparison representation remain open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md).

**REQ-5E904045869AC7CD6053-R193-01.** Verification MUST report noncomparison rather than integrity divergence for changed committed cut or scope.

**TEST-5E904045869AC7CD6053-R193-01 (NotRun; verifies REQ-5E904045869AC7CD6053-R193-01).** Verify two valid roots at cuts 60 and 61, then complete roots at same cut 60 but different values. First noncomparable; second mismatch/quarantine under policy, no winner inferred.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact challenge, logical coverage and authenticated comparison representation remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compare logical roots solely against complete same-bound fixture challenge/cut/profile/scope, not physical envelope equality. Missing evidence marker is noncomparison.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-5E904045869AC7CD6053-R195-01.** Verification model MUST separate comparable logical mismatch from different-cut observations.

**TEST-5E904045869AC7CD6053-R195-01 (NotRun; verifies REQ-5E904045869AC7CD6053-R195-01).** RM-03 same-cut unequal logical roots mismatch; cut41 NotComparable; same logical root/different physical envelope LogicalMatch.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/verification.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-5E904045869AC7CD6053-R196-01.** Preserve exact approved role crates/samueldb-replication/src/verification.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-5E904045869AC7CD6053-R196-01 (NotRun; verifies REQ-5E904045869AC7CD6053-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/verification.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-5E904045869AC7CD6053-R235-01.** Complete same challenge/cut/profile/coverage/scope and synthetic authentication markers; compare logical root only, not physical bytes. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-5E904045869AC7CD6053-R235-01 (NotRun in design; verifies REQ-5E904045869AC7CD6053-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
