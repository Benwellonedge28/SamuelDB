---
document_id: "SDB-DOC-54FAE70FB8425ADDC1A4"
title: "Contract: tests/integration/offline_scope_and_merge.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/offline_scope_and_merge.rs"
contract_level: 5
design_path: "tests/integration/offline_scope_and_merge.contract.md"
implementation_path: "tests/integration/offline_scope_and_merge.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-54FAE70FB8425ADDC1A4-R154-01","REQ-54FAE70FB8425ADDC1A4-R154-02","REQ-54FAE70FB8425ADDC1A4-R193-01","REQ-54FAE70FB8425ADDC1A4-R196-01","REQ-54FAE70FB8425ADDC1A4-R197-01"]
test_ids: ["TEST-54FAE70FB8425ADDC1A4-440AC05233","TEST-54FAE70FB8425ADDC1A4-57066B8AE1","TEST-54FAE70FB8425ADDC1A4-E92D4DB7BD","TEST-54FAE70FB8425ADDC1A4-R154-01","TEST-54FAE70FB8425ADDC1A4-R154-02","TEST-54FAE70FB8425ADDC1A4-R193-01","TEST-54FAE70FB8425ADDC1A4-R196-01","TEST-54FAE70FB8425ADDC1A4-R197-01"]
referenced_requirement_ids: ["P082","P083","P084"]
prior_document_sha256: "54df7706b56af820997b4795f55f269d0dcfff6a485059fb83b3fcce7bdcbc29"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88510fde892160f245462f10cc75510890718d69a4797b46d45521236f879cf4"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-54FAE70FB8425ADDC1A4-E92D4DB7BD"],"verification":["TEST-54FAE70FB8425ADDC1A4-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-54FAE70FB8425ADDC1A4-R154-01","test":"TEST-54FAE70FB8425ADDC1A4-R154-01","status":"NotRun"},{"requirement":"REQ-54FAE70FB8425ADDC1A4-R154-02","test":"TEST-54FAE70FB8425ADDC1A4-R154-02","status":"NotRun"},{"requirement":"REQ-54FAE70FB8425ADDC1A4-R193-01","test":"TEST-54FAE70FB8425ADDC1A4-R193-01","status":"NotRun"},{"requirement":"REQ-54FAE70FB8425ADDC1A4-R196-01","test":"TEST-54FAE70FB8425ADDC1A4-R196-01","status":"NotRun"},{"requirement":"REQ-54FAE70FB8425ADDC1A4-R197-01","test":"TEST-54FAE70FB8425ADDC1A4-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P082 conflict resolution, P083 grow-only merge and P084 device reenrollment."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual offline grants, revocation and authoritative merges held."}
approved_design_scopes: ["VERIFY-OFFLINE_SCOPE_AND_MERGE: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/offline_scope_and_merge.rs

**Proposed test source, design only.** Owner: testkit. [P082](../../docs/implementation/226-p082-offline-conflict-resolution.md) · [P083](../../docs/implementation/227-p083-qualified-grow-only-merge.md) · [P084](../../docs/implementation/228-p084-device-revocation-reenrollment.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Stage two different resolution keys against the same authoritative conflict generation. Exactly one terminal resolution may win; replay its original key after lost ack and require one effect. Change destination authorization between preview and decision; preview cannot grant write or reveal hidden counterpart.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use one separately qualified grow-only union policy. Starting base {a}, proposals {a,b} and {a,c} converge to {a,b,c} in either order and replay of b adds no occurrence. Submit replacement {c} removing a in matching scope; not admitted under that profile, never converted to a silent union. Prove namespace and authority throughout; record canonical final set, per-proposal disposition and duplicate settlement evidence.

## Paired interface R090 · E06

[Integration rule E06](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e06) · [Counterpart](../../tests/fault/offline_grant_expiry.contract.md).

E06 destination half paired with offline_grant_expiry: start authoritative {a} and import exact queued addition b with fresh destination authority to obtain {a,b} once. Revoke destination grant after local admit before destination decision; local pending/spend remains, authority stays {a}, no implied final merge. An operation never queued due expiry cannot become authoritative from matching payload alone. Emit distinct queue, authenticated destination effect and settlement counts.

## Implementation acceptance R096-TESTS-17

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C17 fixture: approved nonfinancial grow-only object starts {a}; staged admitted addition b followed by destination revocation before authoritative commit. At sink retain {a} and local pending/original proof, with no cancellation translating into reverse effect. Positive authorized import yields {a,b} once and replay resolves original. Record provisional, destination and settlement authority separately.

## End-to-end schedule R098-V06-3

[Implementation schedule V06](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v06) · [Step 1](../../tests/fault/offline_grant_expiry.contract.md#end-to-end-schedule-r098-v06-1) · [Step 2](../../tests/fault/offline_reconnect_disposition.contract.md#end-to-end-schedule-r098-v06-2). Documentary acceptance only; not executed.

V06 independent observable: independently compare original queue evidence, charge and zero-or-one authoritative effects; positive separately qualified grow-only add turns {a}→{a,b} once where fresh authorization valid. Expiry-negative leaves no new admitted O; revoked-resolution variant reveals no protected outcome and cannot infer local settlement from destination effect alone. Emit queue, authority and prefix counts separately.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R098-V06 bind exact OFF1 and grow-only profile, device incarnation, conservative granted interval and authorized queue identity. Count provisional spend, authoritative addition and local prefix separately under same destination configuration; unauthorized destination or expiry cannot produce positive settlement. Missing anchor, fresh authority or actual effect observation yields Incomplete rather than classifying queue state as remote proof.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build only after samueldb-sync/src/offline.rs owns provisional grant-backed history and samueldb-sync/src/conflict.rs declares matching eligible merge policy. Freeze independent exact device identity, original operation and destination authority fixture before queue/settlement phases. Sync release gate consumes local spend, destination decision and contiguous prefix independently; missing current destination recheck or defined nonfinancial merge profile blocks authoritative merge proof, not permission to accept locally provisional effects.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R098-V06-3: destination revocation may leave local provisional spend pending, with no new authoritative addition. Reached remote settlement from local spend alone or duplicate effect for exact same O is Fail. Missing current destination decision/reply-loss/prefix observer is Incomplete. Retain sanitized enrolled proof and separate local/remote ledgers; rerun cloned synthetic device and destination scopes, not live pending upload.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/227-p083-qualified-grow-only-merge.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Use only qualified exact nonfinancial tag-set profile: starting {a}, independently admitted Add b/Add c converge to {a,b,c} in either order only while authority and resource conditions remain valid. Replay same canonical origin operation resolves one effect, while changed digest refuses. With interleaved deletion or revocation, stop before promotion rather than apply unconditional commutativity or resurrect parent object.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later OFF1 plus separately approved merge profile, excluded from first-build local database. Signed continuity/time-budget fixture and current destination authority, independent local pending spend vs final settlement, and exact original receipt/prefix advance required. Missing expiry/settlement evidence prohibits offline qualification and must not turn tentative operation into commit; unsupported in G1-V with no implicit sync.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

samueldb-sync/src/offline.rs owns provisional local admission and samueldb-sync/src/conflict.rs supplies exact admitted profile; only the authorized destination transaction owner may publish settled effect. Fixture clock or operation queue is not destination truth. Pause commit authority after local valid spend, deny at current destination, then observe pending original and no new remote effect. No harness should write remote-ready rows to force expected convergence.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR12 fixture: qualified approved nonfinancial grow-only tag set {a}, original scoped admitted adds b,c. Approved reorders yield same independent {a,b,c}; expired/current-denied destination addition d does not merge from provisional evidence; replay of original b keeps effect count one. Retain origin identity/charge, destination authorization and contiguous settlement separately; not real device traffic. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Contract: tests/integration/offline_scope_and_merge.rs | Review section |
| Ownership | L66: Dependency and authority boundary R126 | Review section |
| Does not own | L66: Dependency and authority boundary R126 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R111 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R086 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/offline_scope_and_merge.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L64: literal candidate | Review context |
| Determinism | L16: literal candidate | Review context |
| Resource safety | L50: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R115 | Review section |
| Recovery | L48: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L60: Release qualification relevance R122 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/offline_scope_and_merge.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-54FAE70FB8425ADDC1A4-440AC05233 | 5 | evidence_group |
| TEST-54FAE70FB8425ADDC1A4-57066B8AE1 | 36 | evidence_group |
| TEST-54FAE70FB8425ADDC1A4-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R086; L17: Use one separately qualified grow-only union policy. Starting base {a}, proposals {a,b} and {a,c} converge to {a,b,c} in either order and replay of b adds no occurrence. Submit replacement {c} removing a in matching scope; not admitted under that profile, never converted to a silent union. Prove namespace and authority throughout; record canonical final set, per-proposal disposition and duplicate settlement evidence. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R126; L71: samueldb-sync/src/offline.rs owns provisional local admission and samueldb-sync/src/conflict.rs supplies exact admitted profile; only the authorized destination transaction owner may publish settled effect. Fixture clock or operation queue is not destination truth. Pause commit authority after local valid spend, deny at current destination, then observe pending original and no new remote effect. No harness should write remote-ready rows to force expected convergence.; existing IDs TEST-54FAE70FB8425ADDC1A4-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R115; L53: R098-V06-3: destination revocation may leave local provisional spend pending, with no new authoritative addition. Reached remote settlement from local spend alone or duplicate effect for exact same O is Fail. Missing current destination decision/reply-loss/prefix observer is Incomplete. Retain sanitized enrolled proof and separate local/remote ledgers; rerun cloned synthetic device and destination scopes, not live pending upload. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R134; L77: WR12 fixture: qualified approved nonfinancial grow-only tag set {a}, original scoped admitted adds b,c. Approved reorders yield same independent {a,b,c}; expired/current-denied destination addition d does not merge from provisional evidence; replay of original b keeps effect count one. Retain origin identity/charge, destination authorization and contiguous settlement separately; not real device traffic. NotRun.; existing IDs TEST-54FAE70FB8425ADDC1A4-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Independent scoped conflict, grow-only merge and device-revocation fixtures with effect count.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [226-p082-offline-conflict-resolution.md](../../docs/implementation/226-p082-offline-conflict-resolution.md) · [227-p083-qualified-grow-only-merge.md](../../docs/implementation/227-p083-qualified-grow-only-merge.md) · [228-p084-device-revocation-reenrollment.md](../../docs/implementation/228-p084-device-revocation-reenrollment.md).

### Normative behaviour and paired acceptance

**REQ-54FAE70FB8425ADDC1A4-R154-01.** Harness MUST compare independently admitted additions in both orders without treating replay as duplicate set value.

**TEST-54FAE70FB8425ADDC1A4-R154-01 (NotRun; verifies REQ-54FAE70FB8425ADDC1A4-R154-01).** NotRun — Base {x}, add y under key 8 and z under key 9, replay 8; reversed order yields {x,y,z} and no repeated element.

**REQ-54FAE70FB8425ADDC1A4-R154-02.** Harness MUST reject stale or revoked incarnation admission and preserve original unknown disposition.

**TEST-54FAE70FB8425ADDC1A4-R154-02 (NotRun; verifies REQ-54FAE70FB8425ADDC1A4-R154-02).** NotRun — Replace D incarnation 2 with 3 while op 17 unresolved; old incarnation submits new op 18, denied while original pending remains protected.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use independent per-device origin and grant histories; merge only a declared qualified commutative reducer. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [226-p082-offline-conflict-resolution.md](../../docs/implementation/226-p082-offline-conflict-resolution.md) · [227-p083-qualified-grow-only-merge.md](../../docs/implementation/227-p083-qualified-grow-only-merge.md) · [228-p084-device-revocation-reenrollment.md](../../docs/implementation/228-p084-device-revocation-reenrollment.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [offline_grant_expiry.contract.md](../fault/offline_grant_expiry.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../docs/implementation/427-r096-negative-controls-and-acceptance.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md).

**REQ-54FAE70FB8425ADDC1A4-R193-01.** Device reenrollment MUST NOT restore revoked incarnation's grant or replay its previous accepted spend.

**TEST-54FAE70FB8425ADDC1A4-R193-01 (NotRun; verifies REQ-54FAE70FB8425ADDC1A4-R193-01).** Devices A/B propose grow-only elements {x}/{y}, same authorized target and qualified reducer: expected union {x,y} once. Revoke A1, reenroll A2 and replay A1 evidence; refusal, no change to accepted union or budget. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P082 conflict resolution, P083 grow-only merge and P084 device reenrollment..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

OFF1-SETTLE0 exact synthetic grow-only set reducer and schema descriptor compatibility. New independently proposed verification-only attachment: existing source tests/integration/offline_scope_and_merge.rs as one private child module of crates/samueldb-sync/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector off1-settle0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/offline_scope_and_merge.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-sync/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-sync/src/lib.contract.md) · [390-r058-offline-settlement-contract.md](../../docs/implementation/390-r058-offline-settlement-contract.md).

**REQ-54FAE70FB8425ADDC1A4-R196-01.** Approved grow-only fixture merge MUST preserve sorted deduplicated union and distinguish deleted/recreated object identity.

**TEST-54FAE70FB8425ADDC1A4-R196-01 (NotRun; verifies REQ-54FAE70FB8425ADDC1A4-R196-01).** NotRun: OF0-03 old[A,C] additions[B,C] → count3, ordinal0 A,1 B,2 C,3 None; replay unchanged; deleted/recreated ObjectID or financial field denied. OF0-04 matching FieldID and shape rename fixture-compatible, changed scale ReviewRequired. Independent set union and exact IDs, no actual device reenrollment. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual offline grants, revocation and authoritative merges held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/offline_scope_and_merge.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-OFFLINE_SCOPE_AND_MERGE. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-54FAE70FB8425ADDC1A4-R197-01.** Preserve exact approved role tests/integration/offline_scope_and_merge.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-54FAE70FB8425ADDC1A4-R197-01 (NotRun; verifies REQ-54FAE70FB8425ADDC1A4-R197-01).** RV197-APPROVAL: compare exact tests/integration/offline_scope_and_merge.contract.md membership and scope VERIFY-OFFLINE_SCOPE_AND_MERGE with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-54FAE70FB8425ADDC1A4-R235-01.** Exact selected private registered unit attachment for original synthetic state, identity, settlement/delivery and refusal fixtures, no actual network or store. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-54FAE70FB8425ADDC1A4-R235-01 (NotRun in design; verifies REQ-54FAE70FB8425ADDC1A4-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
