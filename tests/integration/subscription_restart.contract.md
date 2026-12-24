---
document_id: "SDB-DOC-C603AD8F8CAD0B51CD1F"
title: "Contract: tests/integration/subscription_restart.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/subscription_restart.rs"
contract_level: 5
design_path: "tests/integration/subscription_restart.contract.md"
implementation_path: "tests/integration/subscription_restart.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C603AD8F8CAD0B51CD1F-R154-01","REQ-C603AD8F8CAD0B51CD1F-R154-02","REQ-C603AD8F8CAD0B51CD1F-R193-01","REQ-C603AD8F8CAD0B51CD1F-R196-01","REQ-C603AD8F8CAD0B51CD1F-R197-01"]
test_ids: ["TEST-C603AD8F8CAD0B51CD1F-5396811B67","TEST-C603AD8F8CAD0B51CD1F-0DE88809FB","TEST-C603AD8F8CAD0B51CD1F-R154-01","TEST-C603AD8F8CAD0B51CD1F-R154-02","TEST-C603AD8F8CAD0B51CD1F-R193-01","TEST-C603AD8F8CAD0B51CD1F-R196-01","TEST-C603AD8F8CAD0B51CD1F-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "9728be2a92f67b1505ac64a1d59919927f14d880aee9f16e68ffe8fcc5a7adcf"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "aa407b80794a351cf02ed5e014c7026a24091a4cdc60a6a91a454f9942dfea7e"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-C603AD8F8CAD0B51CD1F-0DE88809FB"],"verification":["TEST-C603AD8F8CAD0B51CD1F-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-C603AD8F8CAD0B51CD1F-R154-01","test":"TEST-C603AD8F8CAD0B51CD1F-R154-01","status":"NotRun"},{"requirement":"REQ-C603AD8F8CAD0B51CD1F-R154-02","test":"TEST-C603AD8F8CAD0B51CD1F-R154-02","status":"NotRun"},{"requirement":"REQ-C603AD8F8CAD0B51CD1F-R193-01","test":"TEST-C603AD8F8CAD0B51CD1F-R193-01","status":"NotRun"},{"requirement":"REQ-C603AD8F8CAD0B51CD1F-R196-01","test":"TEST-C603AD8F8CAD0B51CD1F-R196-01","status":"NotRun"},{"requirement":"REQ-C603AD8F8CAD0B51CD1F-R197-01","test":"TEST-C603AD8F8CAD0B51CD1F-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"SDL-STREAM2 independent source/retention proof, durable checkpoint and authorization."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual durable checkpoint/session/restart provider held."}
approved_design_scopes: ["VERIFY-SUBSCRIPTION_RESTART: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/subscription_restart.rs

**Proposed Safe Rust source; not implemented.** Owner: testkit. [SDL-STREAM2](../../docs/implementation/128-sdl-stream2-restart-resume.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Exercise checkpoint restart and proof boundaries against sealed synthetic histories using independent expected state and scoped authorization.

## Required acceptance
Check lost ACK, concurrent owner, gap, source fork, scope change and retention across restart.

## Independent integration oracles (R082)

Deliver whole authorized batch and lose it before durable acknowledgement. Restart with fresh exclusive lease, observe same stable batch ID and reject acknowledgement from stale lease. Accepted fresh whole-batch ACK advances exactly once; missing verified coverage cannot turn into START NOW.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

At acknowledged A, verify a source extent containing one internal nonqualifying commit followed by qualifying B. In private progress exercise, internal empty scan cannot create a visible batch; deliver B and lose response. After restart, redeliver same authorized batch identity on new lease; stale lease ACK cannot advance. Drop required sealed evidence for B in alternate run and refuse exact resumability, not start later. Emit progress and visible-batch observations separately.

## Paired interface R092 · V11

[Integration rule V11](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v11) · [Counterpart](../../tests/integration/operational_interfaces.contract.md).

V11 delivery half paired with operational_interfaces: send full authorized batch B after ack checkpoint C, lose observation before renewed acknowledgement. New exclusive lease redelivers same stable B ID with different session-local evidence. Stale acknowledgement cannot advance checkpoint; scope-refused ResolveProgress stays unknown/hidden, not C+1. Emit saved versus visible progress and authorized delivery IDs separately.

## Implementation acceptance R094-TESTS-17

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A17 condition: STREAM2 whole batch B delivered under lease L, no durable ack. Interrupt before acknowledgement observation, reopen under exclusive L2 after verified source extent. B may redeliver same stable ID; old L ack refuses and does not release B's retained progress until final fresh acknowledgment. Emit old/new lease evidence, stable B identity, exact checkpoint delta and no implicit START NOW.

## End-to-end schedule R101-V08-2

[Implementation schedule V08](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v08) · [Step 1](../../crates/samueldb-testkit/src/fixtures.contract.md#end-to-end-schedule-r101-v08-1) · [Step 3](../../tests/integration/transaction_atomicity.contract.md#end-to-end-schedule-r101-v08-3). Documentary acceptance only; not executed.

V08 controlled fault: deliver Q under lease L and cut response before authoritative checkpoint acknowledgement. Fresh qualified lease L2 may deliver same stable batch ID; L's stale receipt cannot advance checkpoint. If required source extent lost, no restart-at-latest fallback. Release abandoned lease after verified cancellation while retaining durable subscription and required immutable evidence. NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R101-V08 bind prepared subscription definition, source extent cut, durable checkpoint and new lease generation under one exact STREAM2 target. Independently compare same stable batch Q across redelivery, zero cursor advance under stale lease, and one advance after whole fresh ACK. Missing old-lease denial or checkpoint commit event is Incomplete; subscriber delivery count is not database effects.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wait until samueldb-stream/src/restart_resume.rs and samueldb-stream/src/checkpoint.rs own exact supported lease/resolution state, with separately admitted source extent and durable synthetic checkpoint. Sequence whole delivery, lost ACK, fresh lease and actual durable progress before exposing receipt/cursor trace to scope conformance. Missing durable checkpoint or matched lease observer blocks STREAM2, no implicit START NOW from test harness.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R101-V08-2, if exclusive reattach, stale ACK, or checkpoint advance evidence is missing classify Incomplete; recorded stale L receipt moving durable checkpoint is Fail; unqualified STREAM2 remains Unsupported without implicit start-latest. Preserve synthetic sealed extent and both lease shapes without raw credentials, and rerun from cloned authoritative checkpoint only, not by modifying cursor bytes.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/128-sdl-stream2-restart-resume.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Verify original stable batch identity and saved whole-batch acknowledgment separately from newly acquired ephemeral lease. Concurrent reattach or an old ACK cannot advance new checkpoint, and missing required retained extent yields refusal/waiting under correct anchored base rather than silently moving horizon. Keep stable, scoped verifier observations and do not infer exactly-once transport from one authoritative committed event.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later durable STREAM2 target with verified source extent, scoped checkpoint, current lease and original authorized progress. Missing any needed resume proof refuses/awaits evidence without replaying from a newer base or accepting stale acknowledgement. Neither W1 delivery success nor G1-V local iterator can qualify persistent resume or exactly-once transport.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Drive authorized reattach through samueldb-stream/src/restart_resume.rs and durable progress via samueldb-stream/src/checkpoint.rs with synthetic lost-ACK ordering. Harness cannot edit retained checkpoint, fabricate delivery or issue cursor by knowledge of named batch. Missing verified original extent or current exclusive lease leaves scoped waiting/refusal, not start-latest; missing observer is Incomplete rather than a proved no-advance verdict.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ22 restart worksheet: checkpoint C and sealed Q immutable extent, whole Q delivered under lease L before lost ACK. Reopen as L2 and observe same stable batch ID with new ephemeral lease correlation; old ACK cannot move durable checkpoint. Fresh proper ACK moves it once, missing source extent means unavailable/refusal not START NOW. Preserve independent expected checkpoint, delivery attempts and committed effect counts. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R130 | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L13: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/subscription_restart.rs | Review section |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L73: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R112 | Review section |
| Recovery | L51: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Contract: tests/integration/subscription_restart.rs | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-C603AD8F8CAD0B51CD1F-5396811B67 | 39 | evidence_group |
| TEST-C603AD8F8CAD0B51CD1F-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: At acknowledged A, verify a source extent containing one internal nonqualifying commit followed by qualifying B. In private progress exercise, internal empty scan cannot create a visible batch; deliver B and lose response. After restart, redeliver same authorized batch identity on new lease; stale lease ACK cannot advance. Drop required sealed evidence for B in alternate run and refuse exact resumability, not start later. Emit progress and visible-batch observations separately. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R130; L74: Drive authorized reattach through samueldb-stream/src/restart_resume.rs and durable progress via samueldb-stream/src/checkpoint.rs with synthetic lost-ACK ordering. Harness cannot edit retained checkpoint, fabricate delivery or issue cursor by knowledge of named batch. Missing verified original extent or current exclusive lease leaves scoped waiting/refusal, not start-latest; missing observer is Incomplete rather than a proved no-advance verdict.; existing IDs TEST-C603AD8F8CAD0B51CD1F-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R112; L56: For R101-V08-2, if exclusive reattach, stale ACK, or checkpoint advance evidence is missing classify Incomplete; recorded stale L receipt moving durable checkpoint is Fail; unqualified STREAM2 remains Unsupported without implicit start-latest. Preserve synthetic sealed extent and both lease shapes without raw credentials, and rerun from cloned authoritative checkpoint only, not by modifying cursor bytes. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: VQ22 restart worksheet: checkpoint C and sealed Q immutable extent, whole Q delivered under lease L before lost ACK. Reopen as L2 and observe same stable batch ID with new ephemeral lease correlation; old ACK cannot move durable checkpoint. Fresh proper ACK moves it once, missing source extent means unavailable/refusal not START NOW. Preserve independent expected checkpoint, delivery attempts and committed effect counts. NotRun.; existing IDs TEST-C603AD8F8CAD0B51CD1F-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL-STREAM2 checkpoint fixture uses sealed synthetic histories, fresh exclusive lease and stable batch identifier; verifies durable ACK and coverage.

Controlling and related design paths: [128-sdl-stream2-restart-resume.md](../../docs/implementation/128-sdl-stream2-restart-resume.md).

### Normative behaviour and paired acceptance

**REQ-C603AD8F8CAD0B51CD1F-R154-01.** Restart MUST reoffer stable batch identity from same sealed history when durable ACK absent and reject stale owner acknowledgement.

**TEST-C603AD8F8CAD0B51CD1F-R154-01 (NotRun; verifies REQ-C603AD8F8CAD0B51CD1F-R154-01).** NotRun: Deliver B under lease L1, lose durable ACK, restart L2; assert same B ID, ACK from L1 refused and L2 advances checkpoint once.

**REQ-C603AD8F8CAD0B51CD1F-R154-02.** Missing source coverage MUST NOT be converted to start-now or silently skip history.

**TEST-C603AD8F8CAD0B51CD1F-R154-02 (NotRun; verifies REQ-C603AD8F8CAD0B51CD1F-R154-02).** NotRun: Remove required covered extent between acknowledged A and qualifying C; restart at A and assert explicit incomplete/refusal, no checkpoint C and no fabricated ACK.

### Applicability and remaining decisions

Reference history oracle does not prove runtime subscription or source authority.

**Open before D4:** Actual durable ACK, exclusive leases and history coverage tests remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use sealed ordered event history and independently stored checkpoint/ack evidence; checkpoint bound to original source incarnation. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [128-sdl-stream2-restart-resume.md](../../docs/implementation/128-sdl-stream2-restart-resume.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [operational_interfaces.contract.md](operational_interfaces.contract.md) · [425-r094-implementation-acceptance-cards.md](../../docs/implementation/425-r094-implementation-acceptance-cards.md) · [432-r101-end-to-end-schedules-round-four.md](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [transaction_atomicity.contract.md](transaction_atomicity.contract.md).

**REQ-C603AD8F8CAD0B51CD1F-R193-01.** Lost ACK MUST not advance beyond the last proved durable checkpoint or fork source authority.

**TEST-C603AD8F8CAD0B51CD1F-R193-01 (NotRun; verifies REQ-C603AD8F8CAD0B51CD1F-R193-01).** Emit events IDs 1,2,3; checkpoint 1 durable, ACK for 2 lost. Restart original source, replay according to contract permitting duplicates from 2 but no skipped 3, consumer dedup by ID. Changed source incarnation/retained history gap cannot claim complete continuation. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** SDL-STREAM2 independent source/retention proof, durable checkpoint and authorization..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

STREAM1-STEP0 fixed synthetic resume/checkpoint protocol, not durable subscription restart service. New independently proposed verification-only attachment: existing source tests/integration/subscription_restart.rs as one private child module of crates/samueldb-stream/src/restart_resume.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector stream1-step0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/subscription_restart.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-stream/Cargo.toml.contract.md) · [restart_resume.contract.md](../../crates/samueldb-stream/src/restart_resume.contract.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md).

**REQ-C603AD8F8CAD0B51CD1F-R196-01.** Matching scope/cut/checkpoint MUST create resume candidate only; stale/foreign/gap cannot claim completeness.

**TEST-C603AD8F8CAD0B51CD1F-R196-01 (NotRun; verifies REQ-C603AD8F8CAD0B51CD1F-R196-01).** NotRun: ST0-04 frontier40, outstanding B(40→41) delivered, lease closes; exact same process/scope reattach with lease+1 and retained coverage gives frontier40 credits0, new receipt same BatchID, old ACK refuses. Changed source/incarnation or missing coverage refuses/gap not NOW. Independent frontier/receipt/credit, no source I/O. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual durable checkpoint/session/restart provider held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/subscription_restart.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-SUBSCRIPTION_RESTART. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C603AD8F8CAD0B51CD1F-R197-01.** Preserve exact approved role tests/integration/subscription_restart.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C603AD8F8CAD0B51CD1F-R197-01 (NotRun; verifies REQ-C603AD8F8CAD0B51CD1F-R197-01).** RV197-APPROVAL: compare exact tests/integration/subscription_restart.contract.md membership and scope VERIFY-SUBSCRIPTION_RESTART with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-C603AD8F8CAD0B51CD1F-R235-01.** Exact selected private registered unit attachment for original synthetic state, identity, settlement/delivery and refusal fixtures, no actual network or store. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-C603AD8F8CAD0B51CD1F-R235-01 (NotRun in design; verifies REQ-C603AD8F8CAD0B51CD1F-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
