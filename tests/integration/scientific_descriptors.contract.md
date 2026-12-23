---
document_id: "SDB-DOC-DB446CBC160EB97B7C24"
title: "Contract: tests/integration/scientific_descriptors.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/scientific_descriptors.rs"
contract_level: 5
design_path: "tests/integration/scientific_descriptors.contract.md"
implementation_path: "tests/integration/scientific_descriptors.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DB446CBC160EB97B7C24-R154-01","REQ-DB446CBC160EB97B7C24-R154-02","REQ-DB446CBC160EB97B7C24-R193-01","REQ-DB446CBC160EB97B7C24-R196-01","REQ-DB446CBC160EB97B7C24-R197-01"]
test_ids: ["TEST-DB446CBC160EB97B7C24-440AC05233","TEST-DB446CBC160EB97B7C24-88F5CC3D8B","TEST-DB446CBC160EB97B7C24-9F9797D6C9","TEST-DB446CBC160EB97B7C24-R154-01","TEST-DB446CBC160EB97B7C24-R154-02","TEST-DB446CBC160EB97B7C24-R193-01","TEST-DB446CBC160EB97B7C24-R196-01","TEST-DB446CBC160EB97B7C24-R197-01"]
referenced_requirement_ids: ["P095","P096","P097","P098","P099"]
prior_document_sha256: "224555e0b5fcd50b183e621106df13bd2f448b6e4b1e790b3a30294803cd477b"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6daf84ed7e2fdfdbef7ba1c23a7a5ac2de11b1c2cf7817cbde1cad165b330102"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-DB446CBC160EB97B7C24-9F9797D6C9"],"verification":["TEST-DB446CBC160EB97B7C24-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-DB446CBC160EB97B7C24-R154-01","test":"TEST-DB446CBC160EB97B7C24-R154-01","status":"NotRun"},{"requirement":"REQ-DB446CBC160EB97B7C24-R154-02","test":"TEST-DB446CBC160EB97B7C24-R154-02","status":"NotRun"},{"requirement":"REQ-DB446CBC160EB97B7C24-R193-01","test":"TEST-DB446CBC160EB97B7C24-R193-01","status":"NotRun"},{"requirement":"REQ-DB446CBC160EB97B7C24-R196-01","test":"TEST-DB446CBC160EB97B7C24-R196-01","status":"NotRun"},{"requirement":"REQ-DB446CBC160EB97B7C24-R197-01","test":"TEST-DB446CBC160EB97B7C24-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P095–P098 scientific, quantum descriptors, waveform and twin checkpoint profiles."}
r196_review: {"disposition":"Positive joint narrow verification candidate; owner scope and private attachment approval pending; NotRun","remaining_gate":"Scientific interchange, quantum/HDL/twin execution, actual source measurement or provenance authentication remain held."}
approved_design_scopes: ["VERIFY-SCIENTIFIC_DESCRIPTORS: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/scientific_descriptors.rs

**Proposed test source, design only.** Owner: testkit. [P095](../../docs/implementation/302-p095-scientific-observations.md) · [P096](../../docs/implementation/303-p096-quantum-data-descriptors.md) · [P097](../../docs/implementation/304-p097-hdl-immutable-waveform-index.md) · [P098](../../docs/implementation/305-p098-digital-twin-checkpoints.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

For wires [a,b] bins 01:2 and 10:1, verify observed shot count 3; reject claim 4. For one HDL trace signal, successive XZ and 10 at tick 5 mean tick 4 UNSET and tick 5 10; a stale index returns only verified scan parity or refusal.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M31-003](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-003), [M31-007](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-007), [M31-009](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-009), [M31-010](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-010), [M40-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m40-001).

Exercise inert carrier rules on owner surfaces: for wires [a,b], QDATA1 bins 01:2 and 10:1 total 3 with first bit interpreted as a; WAVE1 updates XZ then 10 at tick 5 select 10 at that tick and UNSET at tick 4. Reject wrong histogram total, changed chunk witness or bit/word width; assert an execution/provider counter remains zero throughout import, read and authorized export.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use one authorized known HDL trace with signal width two and replay changes (4,0)=XZ,(4,1)=10,(6,0)=01. Read-at-4=10 and read-at-5=10, tick 3 UNSET. Swap a chunk digest with comparable contents and require index witness validation before release; verified same-cut scan or refusal only. Emit declared width, exact tick cut and scoped evidence category.

## Paired interface R089 · V08

[Integration rule V08](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v08) · [Counterpart](../../tests/integration/portability.contract.md).

V08 semantics half paired with tests/integration/portability: register HDL signal S width 2, tick resolution 1/10 and changes XZ then 10 at tick 4. Independent chronological oracle returns UNSET at 3 and 10 at 4, preserving same-tick sequence. Refuse descriptor/tick mismatch despite equal apparent timestamp after conversion. Emit both descriptor witness and ordered result; no waveform simulator assumption.

## Implementation acceptance R096-TESTS-20

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C20 fixture: authorized quantum descriptor orders wires [a,b] with bins 01:1 and 10:2, declared three shots. Independently derive a=1 in two samples and b=1 in one; negative declared four rejects before typed science publication, not an opaque export mutation. Emit wire order, checked count and payload proof, never simulation evidence from descriptor acceptance.

## End-to-end schedule R098-V08-1

[Implementation schedule V08](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v08) · [Step 2](../../tests/integration/archive_format_parity.contract.md#end-to-end-schedule-r098-v08-2) · [Step 3](../../tests/integration/portability.contract.md#end-to-end-schedule-r098-v08-3). Documentary acceptance only; not executed.

V08 fixture/setup: authorized HDL descriptor signal S width two, tick period 1/10, ordered changes at (4,0)=XZ and (4,1)=10. Independent exact oracle yields UNSET at 3 and 10 at 4. Preserve immutable source/traces and approved unit/axis identities in portable bundle fixture. This is typed data verification, not simulator claims.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V08-1 verify exact HDL descriptor version/target and independent width-two, 1/10 tick-period witness plus ordered changes (4,0)=XZ then (4,1)=10. Prior time 3 remains UNSET; matching rendered waveform without actual descriptor/order observation is Incomplete, and this proof cannot qualify an external simulator or approximate timebase.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-model/src/scientific/dataset.rs and samueldb-model/src/scientific/provenance.rs declare typed scientific carrier and custody references for the chosen synthetic profile. Freeze independently enumerated measurement/HDL/quantum descriptor evidence before exact decode/read and separately qualified archive checks. Science/portability signoff needs actual descriptor and observation proof; absent role-specific profile or exact clock/axis handling blocks semantic claim, not opaque byte transport.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R098-V08-1: HDL signal width two and tick period 1/10 with ordered same-tick XZ then 10 demands UNSET at 3 and 10 at 4. Reached misordered result or unsupported timebase coerced to admitted result is Fail. Missing descriptor/order reference makes Incomplete, not general science verification. Preserve immutable synthetic trace and exact encoded descriptors; discard incomplete private interpretation and rerun pinned qualified profile against same signal sequence.

## Master clause reconciliation R121 M10-062

[Pinned master clause M10-062](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L555-L555) · [Reconciliation register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m10-062). Reviewed-partial; design only, runtime NotRun.

Scientific numerical metadata must carry descriptor-revision basis and exact scale/tick/uncertainty role alongside value; independently compare stored typed observation (e.g., width-two waveform at tick period 1/10) before and after qualified interchange. Same displayed time derived from different tick descriptor does not certify semantic equality or compatible typed reimport. Missing role/descriptor permits no scientific verdict from raw byte integrity.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later P095–P098 individually named data-descriptor profiles; typed transport does not qualify scientific reasoning, simulation or HDL execution. Scientific model owner must prove exact role, axes/ticks, index coverage and provenance under named profile. Missing semantic witness may allow authorized opaque transport only as distinct admitted mode. Requalify altered descriptors/registry/source proof, not by equal visualization or payload counts.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume registered scientific descriptor/provenance via samueldb-model/src/scientific/dataset.rs and samueldb-model/src/scientific/provenance.rs before typed read and independent fixture oracle. Do not build hidden simulator, reinterpret unknown axis or mutate sample metadata to match expected labels. Missing exact timebase, role or descriptor proof leaves typed result unsupported or incomplete; opaque bytes only where separately admitted.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ19 HDL worksheet: independently specify signal width two, tick period 1/10, changes XZ then 10 at (4,0),(4,1) respectively. Typed read-at-3 UNSET, read-at-4 10, even after successful exact transport. Missing replaced chunk proof triggers verified scan or refusal, not reuse of stale index. Reviewer retains descriptor, ordered references and representation type; no simulator inference from acceptance. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R129 | Review section |
| Does not own | L72: Dependency and authority boundary R129 | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L34: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L28: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/scientific_descriptors.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R116 | Review section |
| Recovery | L54: Failure decisions R116 | Review section |
| Serialization | L34: literal candidate | Review context |
| Compatibility | L66: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/scientific_descriptors.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DB446CBC160EB97B7C24-440AC05233 | 5 | evidence_group |
| TEST-DB446CBC160EB97B7C24-88F5CC3D8B | 42 | evidence_group |
| TEST-DB446CBC160EB97B7C24-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Use one authorized known HDL trace with signal width two and replay changes (4,0)=XZ,(4,1)=10,(6,0)=01. Read-at-4=10 and read-at-5=10, tick 3 UNSET. Swap a chunk digest with comparable contents and require index witness validation before release; verified same-cut scan or refusal only. Emit declared width, exact tick cut and scoped evidence category. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R129; L77: Consume registered scientific descriptor/provenance via samueldb-model/src/scientific/dataset.rs and samueldb-model/src/scientific/provenance.rs before typed read and independent fixture oracle. Do not build hidden simulator, reinterpret unknown axis or mutate sample metadata to match expected labels. Missing exact timebase, role or descriptor proof leaves typed result unsupported or incomplete; opaque bytes only where separately admitted.; existing IDs TEST-DB446CBC160EB97B7C24-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R116; L59: R098-V08-1: HDL signal width two and tick period 1/10 with ordered same-tick XZ then 10 demands UNSET at 3 and 10 at 4. Reached misordered result or unsupported timebase coerced to admitted result is Fail. Missing descriptor/order reference makes Incomplete, not general science verification. Preserve immutable synthetic trace and exact encoded descriptors; discard incomplete private interpretation and rerun pinned qualified profile against same signal sequence. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: VQ19 HDL worksheet: independently specify signal width two, tick period 1/10, changes XZ then 10 at (4,0),(4,1) respectively. Typed read-at-3 UNSET, read-at-4 10, even after successful exact transport. Missing replaced chunk proof triggers verified scan or refusal, not reuse of stale index. Reviewer retains descriptor, ordered references and representation type; no simulator inference from acceptance. NotRun.; existing IDs TEST-DB446CBC160EB97B7C24-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scientific descriptor harness observes exact synthetic scientific/quantum/HDL/twin descriptor semantics without external hardware or provider qualification.

Controlling and related design paths: [302-p095-scientific-observations.md](../../docs/implementation/302-p095-scientific-observations.md) · [303-p096-quantum-data-descriptors.md](../../docs/implementation/303-p096-quantum-data-descriptors.md) · [304-p097-hdl-immutable-waveform-index.md](../../docs/implementation/304-p097-hdl-immutable-waveform-index.md) · [305-p098-digital-twin-checkpoints.md](../../docs/implementation/305-p098-digital-twin-checkpoints.md).

### Normative behaviour and paired acceptance

**REQ-DB446CBC160EB97B7C24-R154-01.** Scientific/quantum descriptor evidence MUST compare actual aggregate observations to declared shot count.

**TEST-DB446CBC160EB97B7C24-R154-01 (NotRun; verifies REQ-DB446CBC160EB97B7C24-R154-01).** NotRun: Supply bins 01:2,10:1 and shot count 3; confirm count, then change declared count to 4 and assert refusal.

**REQ-DB446CBC160EB97B7C24-R154-02.** HDL waveform lookup MUST preserve exact ordering at same tick and explicit UNSET before first sample.

**TEST-DB446CBC160EB97B7C24-R154-02 (NotRun; verifies REQ-DB446CBC160EB97B7C24-R154-02).** NotRun: Declare XZ followed by 10 at tick 5; assert tick 4 UNSET, tick 5 10. Stale index may return only verified scan parity or refusal.

### Applicability and remaining decisions

P095–P098 are descriptor/profile fixtures; no hardware execution qualification.

**Open before D4:** Scientific data models and independent actual descriptor runtime evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use frozen scientific observation descriptor and independently sealed waveform/checkpoint histories; no live measurement authority. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [302-p095-scientific-observations.md](../../docs/implementation/302-p095-scientific-observations.md) · [303-p096-quantum-data-descriptors.md](../../docs/implementation/303-p096-quantum-data-descriptors.md) · [304-p097-hdl-immutable-waveform-index.md](../../docs/implementation/304-p097-hdl-immutable-waveform-index.md) · [305-p098-digital-twin-checkpoints.md](../../docs/implementation/305-p098-digital-twin-checkpoints.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-DB446CBC160EB97B7C24-R193-01.** Data import MUST preserve semantic model and units and never turn a descriptor into an executable experiment or simulation command.

**TEST-DB446CBC160EB97B7C24-R193-01 (NotRun; verifies REQ-DB446CBC160EB97B7C24-R193-01).** Observation 2 m at scoped timestamp; preserve exact unit/identity in admitted typed interchange. Waveform sample t=1 value 0, t=2 value 1; reject index omitting t=2. Checkpoint with different simulator digest cannot claim same continuation state. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P095–P098 scientific, quantum descriptors, waveform and twin checkpoint profiles..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Exact supplied complete synthetic rational observation dataset under matching unit/descriptor/version and explicitly distinct measured/simulated provenance roles; no actual measurement or external interchange. Joint proposal with underlying Rev196 candidate MODEL-SCI1-observation-pure: one private cfg(test)-only child tests/integration/scientific_descriptors.rs (relative ../../../../tests/integration/scientific_descriptors.rs) from crates/samueldb-model/src/scientific/dataset.rs only in exact isolated model-sci1-observation-pure native unit selector. Preserve earlier inline tests and ordinary graph; exact underlying owner source and normal dependency role set jointly approved first. No additional package, dev/build edge, separate Cargo integration target or public export; verify actual source resolution independently, no duplicated path inclusion.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [dataset.contract.md](../../crates/samueldb-model/src/scientific/dataset.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DB446CBC160EB97B7C24-R196-01.** Every supplied observation MUST retain exact quantity, unit, role and unique source identity; invalid interval or missing required calibration cannot yield a complete dataset candidate.

**TEST-DB446CBC160EB97B7C24-R196-01 (NotRun; verifies REQ-DB446CBC160EB97B7C24-R196-01).** NotRun: 3/2 m inside [7/5,8/5] m valid; 2 m outside or interval seconds refuses; two distinct ordered source keys with equal measured and simulated value retain both distinct provenance roles, duplicate source key/missing required calibration/declared count mismatch rejects whole. Independently calculate endpoint comparisons, key ordering and exact count; digest cannot authenticate either role.

**Design handoff disposition:** Positive joint narrow verification candidate; owner scope and private attachment approval pending; NotRun.

**Remaining gate:** Scientific interchange, quantum/HDL/twin execution, actual source measurement or provenance authentication remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/scientific_descriptors.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-SCIENTIFIC_DESCRIPTORS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DB446CBC160EB97B7C24-R197-01.** Preserve exact approved role tests/integration/scientific_descriptors.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-DB446CBC160EB97B7C24-R197-01 (NotRun; verifies REQ-DB446CBC160EB97B7C24-R197-01).** RV197-APPROVAL: compare exact tests/integration/scientific_descriptors.contract.md membership and scope VERIFY-SCIENTIFIC_DESCRIPTORS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — approved fixture-only graph correction

Exercise actual selected Model owner fixture in model-sci1-observation-pure + model-fixture-verification, through original Resource-funded host and Core/Registry reviewed context. Previous independent host vectors are retained as literal expectations; no new independent runtime qualification or duplicate evidence count.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
