---
document_id: "SDB-DOC-AE7B53BD8792FFFA7B5F"
title: "Rust contract: crates/samueldb-governance/src/quality.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/quality.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/quality.contract.md"
implementation_path: "crates/samueldb-governance/src/quality.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AE7B53BD8792FFFA7B5F-813FFB0E44","REQ-AE7B53BD8792FFFA7B5F-6D2BA34116","REQ-AE7B53BD8792FFFA7B5F-R153-01","REQ-AE7B53BD8792FFFA7B5F-R153-02","REQ-AE7B53BD8792FFFA7B5F-R193-01","REQ-AE7B53BD8792FFFA7B5F-R195-01","REQ-AE7B53BD8792FFFA7B5F-R196-01","REQ-AE7B53BD8792FFFA7B5F-R234-01"]
test_ids: ["TEST-AE7B53BD8792FFFA7B5F-A2E94225D0","TEST-AE7B53BD8792FFFA7B5F-E56B962EE5","TEST-AE7B53BD8792FFFA7B5F-5A1D7819C5","TEST-AE7B53BD8792FFFA7B5F-R153-01","TEST-AE7B53BD8792FFFA7B5F-R153-02","TEST-AE7B53BD8792FFFA7B5F-R193-01","TEST-AE7B53BD8792FFFA7B5F-R195-01","TEST-AE7B53BD8792FFFA7B5F-R196-01","TEST-AE7B53BD8792FFFA7B5F-R234-01"]
referenced_requirement_ids: ["F28","F51","F70","F71"]
prior_document_sha256: "bc55a4fbdac2eaa2a00da5d5487e7f3f59e3d1a41f224936a9f25e931b15806b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d3267fe9f5741fc983955fcb187ae4f2e7b35e6344fd649e67ca4363ab1a470c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AE7B53BD8792FFFA7B5F-813FFB0E44","REQ-AE7B53BD8792FFFA7B5F-6D2BA34116"],"dependency":["TEST-AE7B53BD8792FFFA7B5F-5A1D7819C5"],"verification":["TEST-AE7B53BD8792FFFA7B5F-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-AE7B53BD8792FFFA7B5F-R153-01","test":"TEST-AE7B53BD8792FFFA7B5F-R153-01","status":"NotRun"},{"requirement":"REQ-AE7B53BD8792FFFA7B5F-R153-02","test":"TEST-AE7B53BD8792FFFA7B5F-R153-02","status":"NotRun"},{"requirement":"REQ-AE7B53BD8792FFFA7B5F-R193-01","test":"TEST-AE7B53BD8792FFFA7B5F-R193-01","status":"NotRun"},{"requirement":"REQ-AE7B53BD8792FFFA7B5F-R195-01","test":"TEST-AE7B53BD8792FFFA7B5F-R195-01","status":"NotRun"},{"requirement":"REQ-AE7B53BD8792FFFA7B5F-R196-01","test":"TEST-AE7B53BD8792FFFA7B5F-R196-01","status":"NotRun"},{"requirement":"REQ-AE7B53BD8792FFFA7B5F-R234-01","test":"TEST-AE7B53BD8792FFFA7B5F-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact evidence ledger and independent fixture/oracle protocol; no tests executed."}
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["GOV0-EVIDENCE: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-governance/src/quality.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/quality.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F28](../../../docs/implementation/features/F28.md), [F51](../../../docs/implementation/features/F51.md), [F70](../../../docs/implementation/features/F70.md), [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Named fixture, oracle, simulated faults/seed and profile → scoped result evidence

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply bounded reproducible negative/positive case, preserve pass/fail/skip and cleanup

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidFixture or UnsupportedProfile, never turn skip into pass

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Re-running the same seed and injected cut yields identical authorized results
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Separate canonical bytes matching, exact typed round trip proven and scientific validity not assessed. Byte parity does not establish calibration, accuracy or physics correctness.

## Attribute provenance and reclassification (R079)

Observation/provenance from ingestion may attest parsing or exactness, not automatically the truth of identity attributes. Failed validation or unverified statement cannot mint an ABAC fact.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CompareQualificationEvidence(named fixture/profile, checked observed verdict, oracle revision) → bounded qualification finding.** Verify exact profile and fixture version before comparing; exercise terminal negative observations as well as data. Equal output from an unqualified callback cannot satisfy the target profile. On oracle interruption return incomplete, dispose fixture context and do not publish a pass.

## Paired interface R093 · U06

[Integration rule U06](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u06) · [Counterpart](../../../crates/samueldb-governance/src/provenance.contract.md).

**U06 consumer ← Governance Provenance (crates/samueldb-governance/src/provenance.rs).** Compare scoped evidence against exact fixture and oracle before deriving result. A plausible digest with no authorized source or mismatched fixture generation cannot mark the feature qualified. A failing fixture reports only allowed categories and closes fixture resources even when an oracle is interrupted.

## Implementation acceptance R096-OPS-14

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C14.** Match named fixture revision, target profile and independent oracle to observed result plus refusal witnesses. Exact match supports one scoped finding. A passing result on adjacent profile or same expected value with failed negative witness cannot satisfy target. Close fixture and oracle staging; report inconclusive when oracle interrupted rather than clean.

## End-to-end schedule R101-O03-3

[Implementation schedule O03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o03) · [Step 1](../../../apps/samueldb-archive-verify/src/reader.contract.md#end-to-end-schedule-r101-o03-1) · [Step 2](../../../apps/samueldb-archive-verify/src/main.contract.md#end-to-end-schedule-r101-o03-2). Documentary acceptance only; not executed.

**O03 · Attest only observed level.** Compare exact offline fixture, expected coverage and required trust dimension against recorded verdict, never elevate structural success to qualified restore. A missing member or unavailable trust fixture cannot mark complete even with correct top-level digest. Release oracle/fixture refs on interruption.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Offline qualification sign-off.** Capture exact AP1 archive fixture and independent offline reader result under approved trust and coverage policy. Remove one necessary member while keeping syntactically valid manifest/corpus pieces; strict logical coverage must fail and passing structural observations must not certify restore. Close oracle/workspace leases without import.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Bind exact fixture and oracle evidence to target profile before deriving any scoped qualification result. Compare actual versioned result and refusal semantics first, then hand bounded evidence to qualification reporting. Unknown source/oracle, missing run or incompatible profile remains incomplete, not inferred success from structure, a hash match or a passing adjacent test.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Missing oracle provenance, interrupted run or unmatched fixture/profile cannot be passed; keep observed partial results explicitly incomplete and release case leases. A negative control failing its required refusal blocks qualification even if nominal result matches. Retry complete qualified fixture against proper oracle, not selected successful outputs or synthetic readiness markers.

## Master clause reconciliation R117 M21-006

[Pinned master clause M21-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1085-L1085) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m21-006). Reviewed-partial; design only, runtime NotRun.

Key scoped quality findings by fixture/rule revision, input cut and exact oracle profile. A finding for old schema remains immutable evidence about its original cut, not automatic validation of rows after migration. Distinguish actual invalid input from unrun/unavailable verification; failure of a mandatory oracle prevents a positive qualification claim even if another oracle agrees.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Qualification reporting supports first G1-V evidence but cannot itself qualify runtime, optional providers or neighboring profiles. Require independent oracle, actual run identities and blocking negative schedule; synthetic/partial result remains unrun or incomplete. Requalify exact target on fixture, build or profile change; avoid carrying a prior pass to newly governed scope.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Governance may compare externally supplied versioned fixture/oracle results using scoped core/types evidence. Do not depend on testkit, protocol or storage implementations to assume qualified behavior from in-process helper output. Missing target-specific observed proof keeps finding incomplete; no automatic release qualification or engine mutation.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Oracle-version worksheet.** Run authorized test with exact fixture and oracle versions, and compare expected positive and required refusal results separately to actual owner-visible evidence. Change oracle version or withhold its required negative outcome; finding remains incomplete/failed. Preserve target profile and artifact IDs, case labels and real outcomes; artifact checks alone never mark runtime passed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | L29: literal candidate | Review context |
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
| REQ-AE7B53BD8792FFFA7B5F-813FFB0E44 | 12 | requirement_group |
| REQ-AE7B53BD8792FFFA7B5F-6D2BA34116 | 17 | requirement_group |
| TEST-AE7B53BD8792FFFA7B5F-A2E94225D0 | 22 | evidence_group |
| TEST-AE7B53BD8792FFFA7B5F-E56B962EE5 | 59 | evidence_group |
| TEST-AE7B53BD8792FFFA7B5F-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: **CompareQualificationEvidence(named fixture/profile, checked observed verdict, oracle revision) → bounded qualification finding.** Verify exact profile and fixture version before comparing; exercise terminal negative observations as well as data. Equal output from an unqualified callback cannot satisfy the target profile. On oracle interruption return incomplete, dispose fixture context and do not publish a pass. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Apply bounded reproducible negative/positive case, preserve pass/fail/skip and cleanup; existing IDs REQ-AE7B53BD8792FFFA7B5F-813FFB0E44, REQ-AE7B53BD8792FFFA7B5F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R129; L94: **Dependency/authority guard:** Governance may compare externally supplied versioned fixture/oracle results using scoped core/types evidence. Do not depend on testkit, protocol or storage implementations to assume qualified behavior from in-process helper output. Missing target-specific observed proof keeps finding incomplete; no automatic release qualification or engine mutation.; existing IDs TEST-AE7B53BD8792FFFA7B5F-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: **Failure decisions:** Missing oracle provenance, interrupted run or unmatched fixture/profile cannot be passed; keep observed partial results explicitly incomplete and release case leases. A negative control failing its required refusal blocks qualification even if nominal result matches. Retry complete qualified fixture against proper oracle, not selected successful outputs or synthetic readiness markers. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: **Oracle-version worksheet.** Run authorized test with exact fixture and oracle versions, and compare expected positive and required refusal results separately to actual owner-visible evidence. Change oracle version or withhold its required negative outcome; finding remains incomplete/failed. Preserve target profile and artifact IDs, case labels and real outcomes; artifact checks alone never mark runtime passed.; existing IDs TEST-AE7B53BD8792FFFA7B5F-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AE7B53BD8792FFFA7B5F-813FFB0E44, REQ-AE7B53BD8792FFFA7B5F-6D2BA34116 and existing verification identifiers TEST-AE7B53BD8792FFFA7B5F-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CompareQualificationEvidence consumes named fixture/profile, observed verdict and oracle revision; yields bounded qualification finding.

Controlling and related design paths: [provenance.contract.md](provenance.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md).

### Normative behaviour and paired acceptance

**REQ-AE7B53BD8792FFFA7B5F-R153-01.** Qualification MUST match actual fixture digest, profile and oracle revision; equal output alone is insufficient.

**TEST-AE7B53BD8792FFFA7B5F-R153-01 (NotRun; verifies REQ-AE7B53BD8792FFFA7B5F-R153-01).** NotRun: Observe expected output from same-named fixture with different bytes; assert incomplete or rejection rather than Pass.

**REQ-AE7B53BD8792FFFA7B5F-R153-02.** Oracle interruption MUST NOT produce a pass or suppress terminal negative case evidence.

**TEST-AE7B53BD8792FFFA7B5F-R153-02 (NotRun; verifies REQ-AE7B53BD8792FFFA7B5F-R153-02).** NotRun: Interrupt oracle after positive fixture before required rejection fixture; assert incomplete and no released qualification result.

### Applicability and remaining decisions

This module compares evidence rather than approving release or running implementation itself.

**Open before D4:** Exact oracle and representative fixture execution remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use an evidence tuple including exact fixture identity, admitted profile, independent oracle revision, recorded terminal disposition and observation completeness. An absent observer yields blocked evidence rather than a pass/fail guess; observed forbidden behavior remains failure even if collection later interrupts.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [provenance.contract.md](provenance.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md).

**REQ-AE7B53BD8792FFFA7B5F-R193-01.** Quality acceptance must preserve an observed negative control independently of observer completion.

**TEST-AE7B53BD8792FFFA7B5F-R193-01 (NotRun; verifies REQ-AE7B53BD8792FFFA7B5F-R193-01).** Oracle records prohibited output, then collector fails. Retain observed violation and mark remaining observations interrupted; no conformance pass. Separate run with no observer is blocked.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact evidence ledger and independent fixture/oracle protocol; no tests executed..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### GOV0-EVIDENCE selected local contract

Own evidence reducer for exact basis, fixture and oracle revisions and observed state. Input ObservedViolation bool, CollectorState Complete|Interrupted|Unavailable, ExactTupleMatch bool, AllRequiredPass bool. Mismatch⇒ BasisMismatch; observed violation ⇒ Fail even collector interrupted; unavailable ⇒ Blocked; interruption ⇒ Interrupted; complete and all required pass ⇒ Pass; otherwise Incomplete. Pass denotes only supplied synthetic evidence consistency, not actual runtime conformance.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](classification.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [lineage.contract.md](lineage.contract.md) · [provenance.contract.md](provenance.contract.md) · [residency.contract.md](residency.contract.md) · [retention.contract.md](retention.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-AE7B53BD8792FFFA7B5F-R195-01.** Interrupted collection MUST not erase observed failure or invent pass.

**TEST-AE7B53BD8792FFFA7B5F-R195-01 (NotRun; verifies REQ-AE7B53BD8792FFFA7B5F-R195-01).** Tuple matches, violation true and Interrupted ⇒ Fail; no observer ⇒ Blocked; complete all required true ⇒ Pass; complete lacking control ⇒ Incomplete.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-governance/src/quality.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): GOV0-EVIDENCE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AE7B53BD8792FFFA7B5F-R196-01.** Preserve exact approved role crates/samueldb-governance/src/quality.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AE7B53BD8792FFFA7B5F-R196-01 (NotRun; verifies REQ-AE7B53BD8792FFFA7B5F-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-governance/src/quality.contract.md membership and scope GOV0-EVIDENCE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exact fixture/oracle and collector evidence precedence

**REQ-AE7B53BD8792FFFA7B5F-R234-01.** Charge one observed input; reject mismatched basis/fixture/oracle revisions; observed violation dominates unavailable/interrupted, then complete all controls Pass else incomplete. No actual conformance inference.

**TEST-AE7B53BD8792FFFA7B5F-R234-01 (NotRun; verifies REQ-AE7B53BD8792FFFA7B5F-R234-01).** Interrupted observed violation Fail, exact matching revisions.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
