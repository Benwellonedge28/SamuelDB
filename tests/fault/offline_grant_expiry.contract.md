---
document_id: "SDB-DOC-8058D530C67C3F2A99E5"
title: "Contract: tests/fault/offline_grant_expiry.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "tests/fault/offline_grant_expiry.rs"
contract_level: 5
design_path: "tests/fault/offline_grant_expiry.contract.md"
implementation_path: "tests/fault/offline_grant_expiry.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8058D530C67C3F2A99E5-R154-01","REQ-8058D530C67C3F2A99E5-R154-02","REQ-8058D530C67C3F2A99E5-R193-01","REQ-8058D530C67C3F2A99E5-R197-01","REQ-8058D530C67C3F2A99E5-R198-01"]
test_ids: ["TEST-8058D530C67C3F2A99E5-17CB705FB6","TEST-8058D530C67C3F2A99E5-9A4EC0A2BE","TEST-8058D530C67C3F2A99E5-88B49A6CAB","TEST-8058D530C67C3F2A99E5-R154-01","TEST-8058D530C67C3F2A99E5-R154-02","TEST-8058D530C67C3F2A99E5-R193-01","TEST-8058D530C67C3F2A99E5-R197-01","TEST-8058D530C67C3F2A99E5-R198-01"]
referenced_requirement_ids: []
prior_document_sha256: "785371ca645fc0cc276d10f75d65ba2f2e267093b50a3ef1c16d56220a2dcb7b"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a6b6e5812e36048b0f0f4146a3538b4322b895703743f072fd69c8d474d089ac"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-8058D530C67C3F2A99E5-88B49A6CAB"],"verification":["TEST-8058D530C67C3F2A99E5-88B49A6CAB"]}}
paired_requirement_tests: [{"requirement":"REQ-8058D530C67C3F2A99E5-R154-01","test":"TEST-8058D530C67C3F2A99E5-R154-01","status":"NotRun"},{"requirement":"REQ-8058D530C67C3F2A99E5-R154-02","test":"TEST-8058D530C67C3F2A99E5-R154-02","status":"NotRun"},{"requirement":"REQ-8058D530C67C3F2A99E5-R193-01","test":"TEST-8058D530C67C3F2A99E5-R193-01","status":"NotRun"},{"requirement":"REQ-8058D530C67C3F2A99E5-R197-01","test":"TEST-8058D530C67C3F2A99E5-R197-01","status":"NotRun"},{"requirement":"REQ-8058D530C67C3F2A99E5-R198-01","test":"TEST-8058D530C67C3F2A99E5-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified signed OFF1 grant, anti-rollback durable spend and reconnection authority."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission."}
approved_design_scopes: ["OFF1-EXPIRY0-VERIFY: D4 scoped; runtime NotRun"]
---

# Contract: tests/fault/offline_grant_expiry.rs

**Proposed Safe Rust test source, not implemented.** Owner: testkit. [Controlling acceptance](../../docs/implementation/209-p081-offline-expiry-and-admission.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Independent fixtures
Exercise signed incarnation, strict expiry, uncertain continuity, atomic spend and downstream authorization. Include negative, interruption and recovery cases in the controlling design; assert no unauthorized output, duplicate effect or unaccounted resource where relevant.

## Scoped compatibility and fault schedules (R082)

For validity [100,120) and trusted anchor [104,105], elapsed bounds [8,14] admit at [112,119], but [8,15] refuse at [112,120]. Lose admitted receipt and replay same scoped identity to prove one charge. Lose continuity on reboot: no new spend, no deletion of pending operation.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Grant budget two units and time bounds fully within expiry. Stage op A costing one, stop before provisional+charge authority and then after atomic authority before response in independent runs. First run shows neither charge nor effect; second resolves A and charge one once. Reuse A ID with changed typed content or attempt exceeding remaining budget; no new provisional effects. Capture separate local spend, staged record and remote effect count.

## Paired interface R090 · E06

[Integration rule E06](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e06) · [Counterpart](../../tests/integration/offline_scope_and_merge.contract.md).

E06 local half paired with tests/integration/offline_scope_and_merge: trusted anchor [30,31], elapsed bound [5,8] gives [35,39] inside validity [30,40), while [5,9] reaches expiry and refuses before new spend. First case queues one exact typed AddElement b in separately enabled nonfinancial tag-set profile and records provisional state only. Emit signed grant identity, conservative interval, one spend and zero destination effects.

## Implementation acceptance R094-TESTS-15

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A15 condition: trusted time interval bound approaches expiry [100,120), with upper estimate 120. Interrupt before local provisional spend, and only then compare independent control upper=119. Boundary refuses no spend, in-window atomic queue/spend only provisional; release rejected staging and retain earlier pending state without erase. Emit exact closed time estimate, grant interval, charge and typed admission separate from remote effect count.

## End-to-end schedule R098-V06-1

[Implementation schedule V06](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v06) · [Step 2](../../tests/fault/offline_reconnect_disposition.contract.md#end-to-end-schedule-r098-v06-2) · [Step 3](../../tests/integration/offline_scope_and_merge.contract.md#end-to-end-schedule-r098-v06-3). Documentary acceptance only; not executed.

V06 fixture/setup: synthetic OFF1 window [10,20), anchor [13,14], elapsed [3,5] gives admitted [16,19], control [3,6] gives [16,20] and refuses. Qualified enrolled device may queue exact authorized operation O after one counted local provisional spend; neither branch has remote effect yet. Record exact continuity evidence and signed-scope fixture IDs, no real grants.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V06-1 retain exact enrolled OFF1 profile, continuity anchor [13,14], virtual elapsed bounds and signed-window fixture [10,20), plus independently observed provisional queue/charge. [16,19] admits one spend; [16,20] does not spend or remotely apply. Missing actual time-bound or local admission hook is Incomplete rather than a vacuous zero-effect verdict.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build only after samueldb-sync/src/offline.rs can verify enrolled grant and atomic local staging, with independent synthetic continuity/interval fixture before operation admission. Position provisional spend observation after checked expiry but before any destination adapter logic. Reconnect evidence consumes pending/charge facts independently of remote authority; missing elapsed-interval source or local commit observer blocks OFF1 gate rather than introducing ambient clock bypass.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R098-V06-1: accumulated upper bound exactly 20 against [10,20) refuses and charges zero; local admit after reached strict boundary is Fail. Unseen monotonic continuity or virtual elapsed bound is Incomplete even when no queue row exists. Preserve synthetic grant, anchor interval evidence and charge ledger under same incarnation, rerun approved fixture with exact clock schedule rather than wall-time advance.

## Master clause reconciliation R120 M50-011

[Pinned master clause M50-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2991-L2991) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m50-011). Reviewed-partial; design only, runtime NotRun.

Resource accounting evidence separates local provisional spend/reservation from authoritative destination effects and later receipt projection. At exact trusted expiry refusal, one-under eligible bound and lost local reply controls, compare independent old/new charge, queue admission and replay identity. Repeat exact replay must not charge again and failed destination authorization must not refund or settle by inference; preserve current governed local proof before cleanup.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later OFF1 provisional local admission proof, with independently trusted signed interval, conservative elapsed continuity and exact atomic charge/outcome. Missing or uncertain continuity, strict upper bound at expiry or unverified grant refuses new spend; don't delete pending state or fabricate remote effect. Requalify newly enrolled device incarnation under current owner evidence; expired or replaced authority cannot reuse an old anchor.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Only samueldb-sync/src/offline.rs owns local provisional grant check and spend under approved durable synthetic origin profile. Independent monotonic fixture supplies evidence, cannot force device-wall clock or edit spent counters to produce a pass. Missing current incarnation or conservative upper time bound refuses new provisional admission and preserves existing pending entries; observation-only absence yields Incomplete.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP11 expiry worksheet: signed interval [100,120), trusted anchor [104,105]. Conservative elapsed [8,14] gives [112,119] admits one provisional spend; [8,15] gives [112,120] refuses. Reboot losing continuity refuses new spend independently of earlier pending evidence. Keep separate synthetic grant, original queue/charge ledger and zero destination effects; no fixture wall-clock override. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: Scoped compatibility and fault schedules (R082) | Review section |
| Ownership | L66: Dependency and authority boundary R128 | Review section |
| Does not own | L66: Dependency and authority boundary R128 | Review section |
| Requirements | L58: literal candidate | Review context |
| Invariants | L58: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R109 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R086 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L12: Implementation handoff R086 | Review section |
| Concurrency | L6: literal candidate | Review context |
| Scalability | L16: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R113 | Review section |
| Recovery | L48: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L8: Scoped compatibility and fault schedules (R082) | Review section |
| Observability | L36: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Contract: tests/fault/offline_grant_expiry.rs | Review section |
| Acceptance criteria | L24: Implementation acceptance R094-TESTS-15 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8058D530C67C3F2A99E5-17CB705FB6 | 5 | evidence_group |
| TEST-8058D530C67C3F2A99E5-9A4EC0A2BE | 36 | evidence_group |
| TEST-8058D530C67C3F2A99E5-88B49A6CAB | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R086; L17: Grant budget two units and time bounds fully within expiry. Stage op A costing one, stop before provisional+charge authority and then after atomic authority before response in independent runs. First run shows neither charge nor effect; second resolves A and charge one once. Reuse A ID with changed typed content or attempt exceeding remaining budget; no new provisional effects. Capture separate local spend, staged record and remote effect count. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R128; L71: Only samueldb-sync/src/offline.rs owns local provisional grant check and spend under approved durable synthetic origin profile. Independent monotonic fixture supplies evidence, cannot force device-wall clock or edit spent counters to produce a pass. Missing current incarnation or conservative upper time bound refuses new provisional admission and preserves existing pending entries; observation-only absence yields Incomplete.; existing IDs TEST-8058D530C67C3F2A99E5-88B49A6CAB | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R113; L53: R098-V06-1: accumulated upper bound exactly 20 against [10,20) refuses and charges zero; local admit after reached strict boundary is Fail. Unseen monotonic continuity or virtual elapsed bound is Incomplete even when no queue row exists. Preserve synthetic grant, anchor interval evidence and charge ledger under same incarnation, rerun approved fixture with exact clock schedule rather than wall-time advance. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R133; L77: VP11 expiry worksheet: signed interval [100,120), trusted anchor [104,105]. Conservative elapsed [8,14] gives [112,119] admits one provisional spend; [8,15] gives [112,120] refuses. Reboot losing continuity refuses new spend independently of earlier pending evidence. Keep separate synthetic grant, original queue/charge ledger and zero destination effects; no fixture wall-clock override. NotRun.; existing IDs TEST-8058D530C67C3F2A99E5-88B49A6CAB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic trusted-clock interval, grant incarnation and atomic local budget admission fixtures.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [209-p081-offline-expiry-and-admission.md](../../docs/implementation/209-p081-offline-expiry-and-admission.md) · [offline.contract.md](../../crates/samueldb-sync/src/offline.contract.md).

### Normative behaviour and paired acceptance

**REQ-8058D530C67C3F2A99E5-R154-01.** Harness MUST test half-open trusted expiry with upper uncertainty including boundary.

**TEST-8058D530C67C3F2A99E5-R154-01 (NotRun; verifies REQ-8058D530C67C3F2A99E5-R154-01).** NotRun — Grant [200,240), anchor [210,211], elapsed [20,29] reaches 240; reject new spend.

**REQ-8058D530C67C3F2A99E5-R154-02.** Harness MUST compare atomic charge effect before versus after interruption and original-key resolution.

**TEST-8058D530C67C3F2A99E5-R154-02 (NotRun; verifies REQ-8058D530C67C3F2A99E5-R154-02).** NotRun — Budget 4, operation Q costs 2; crash before atomic publication yields zero charge, after durable publication before reply resolves exactly charge 2.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use injected nonregressing qualified time/continuity oracle and an explicit admitted cumulative spend record. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [209-p081-offline-expiry-and-admission.md](../../docs/implementation/209-p081-offline-expiry-and-admission.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [offline_scope_and_merge.contract.md](../integration/offline_scope_and_merge.contract.md) · [425-r094-implementation-acceptance-cards.md](../../docs/implementation/425-r094-implementation-acceptance-cards.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [offline_reconnect_disposition.contract.md](offline_reconnect_disposition.contract.md).

**REQ-8058D530C67C3F2A99E5-R193-01.** At the signed exclusive expiry boundary, grant MUST be rejected without recreating spend or dispatching authoritative effects.

**TEST-8058D530C67C3F2A99E5-R193-01 (NotRun; verifies REQ-8058D530C67C3F2A99E5-R193-01).** Synthetic grant valid [10,20), limit two operations; first at 19 consumes one; second at 20 refuses. Roll back continuity to 18, refuse despite displayed clock; reenroll as new device incarnation and confirm no old grant spend transfer. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified signed OFF1 grant, anti-rollback durable spend and reconnection authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

Explicit selected fault test calls actual off1-expiry0-reference owner evaluator in samueldb-sync, not local test reimplementation or false durable system. Construct scalar fixture inputs independently, assert exact interval bounds, complete usage vector, unchanged fail state and candidate positive. OE0-01–05 acceptance includes original known duplicate after expiry under current disclosure (no spend), digest mismatch, unknown old operation, rollover/reset, expired upper edge, all-or-none byte/work cap, strict checked u64 overflow. Separate synthetic completion marker from actual grant, assert no remote transition. No signature, provider or crash injection/compliance claim. Separate off1-expiry0-reference default-off selector on existing samueldb-sync library; selects only lib.rs and offline.rs, zero direct normal/dev/build/external/proc-macro dependencies. Fixed-size scalar fixture model, no host provider, crypto, durable store or unbounded list. Exact integration test target offline_grant_expiry at ../../tests/fault/offline_grant_expiry.rs relative to crates/samueldb-sync, required off1-expiry0-reference; no other test targets or auto-discovery, actual selected role count three. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [209-p081-offline-expiry-and-admission.md](../../docs/implementation/209-p081-offline-expiry-and-admission.md) · [Cargo.toml.contract.md](../../crates/samueldb-sync/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-sync/src/lib.contract.md) · [offline.contract.md](../../crates/samueldb-sync/src/offline.contract.md).

**REQ-8058D530C67C3F2A99E5-R197-01.** Fault reference test MUST positively exercise actual expiry owner arithmetic and preserve separate declared durable/provider gates.

**TEST-8058D530C67C3F2A99E5-R197-01 (NotRun; verifies REQ-8058D530C67C3F2A99E5-R197-01).** OE0-01–05 actual selected reference results compared to independent expected intervals/usage/transition table. All actual execution NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/fault/offline_grant_expiry.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): OFF1-EXPIRY0-VERIFY. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8058D530C67C3F2A99E5-R198-01.** Preserve exact approved role tests/fault/offline_grant_expiry.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8058D530C67C3F2A99E5-R198-01 (NotRun; verifies REQ-8058D530C67C3F2A99E5-R198-01).** RV198-APPROVAL: compare exact tests/fault/offline_grant_expiry.contract.md membership and scope OFF1-EXPIRY0-VERIFY with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected local implementation evidence

Three actual selected verification tests strict_interval_all_or_none_and_existing_after_expiry, unknown_and_limits_never_create_second_spend, continuity_and_scope_precede_new_candidate pass. Tested original matching fixture resolution, exact [112,119], upper expiry refusal [112,120], preserved state on cap/overflow/continuity/incarnation failures, replay and divergent digest, precise completion marker. No real durable or signed grant.
