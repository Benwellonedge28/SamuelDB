---
document_id: "SDB-DOC-EEFD9C1C19152DD97C1E"
title: "Contract: tests/fault/offline_reconnect_disposition.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/fault/offline_reconnect_disposition.rs"
contract_level: 5
design_path: "tests/fault/offline_reconnect_disposition.contract.md"
implementation_path: "tests/fault/offline_reconnect_disposition.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EEFD9C1C19152DD97C1E-R154-01","REQ-EEFD9C1C19152DD97C1E-R154-02","REQ-EEFD9C1C19152DD97C1E-R193-01","REQ-EEFD9C1C19152DD97C1E-R196-01","REQ-EEFD9C1C19152DD97C1E-R197-01"]
test_ids: ["TEST-EEFD9C1C19152DD97C1E-C0E03918EF","TEST-EEFD9C1C19152DD97C1E-4491FC883B","TEST-EEFD9C1C19152DD97C1E-0D1D022C59","TEST-EEFD9C1C19152DD97C1E-R154-01","TEST-EEFD9C1C19152DD97C1E-R154-02","TEST-EEFD9C1C19152DD97C1E-R193-01","TEST-EEFD9C1C19152DD97C1E-R196-01","TEST-EEFD9C1C19152DD97C1E-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "92730ba720208a01403425a2aec092a31394cdcce7bec6ee5706364f5db82d02"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f4ba2ae298ae336d5d0c0afcd4500b472263af2e6dbc13ca712c7d53d631358"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-EEFD9C1C19152DD97C1E-0D1D022C59"],"verification":["TEST-EEFD9C1C19152DD97C1E-0D1D022C59"]}}
paired_requirement_tests: [{"requirement":"REQ-EEFD9C1C19152DD97C1E-R154-01","test":"TEST-EEFD9C1C19152DD97C1E-R154-01","status":"NotRun"},{"requirement":"REQ-EEFD9C1C19152DD97C1E-R154-02","test":"TEST-EEFD9C1C19152DD97C1E-R154-02","status":"NotRun"},{"requirement":"REQ-EEFD9C1C19152DD97C1E-R193-01","test":"TEST-EEFD9C1C19152DD97C1E-R193-01","status":"NotRun"},{"requirement":"REQ-EEFD9C1C19152DD97C1E-R196-01","test":"TEST-EEFD9C1C19152DD97C1E-R196-01","status":"NotRun"},{"requirement":"REQ-EEFD9C1C19152DD97C1E-R197-01","test":"TEST-EEFD9C1C19152DD97C1E-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified bounded reconnect protocol, sealed origin identity and destination receipt authority."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"live destination auth/receipt provider unqualified."}
approved_design_scopes: ["VERIFY-OFFLINE_RECONNECT_DISPOSITION: D4 scoped; runtime NotRun"]
---

# Contract: tests/fault/offline_reconnect_disposition.rs

**Proposed Safe Rust test source; not implemented.** Owner: testkit. [Design one](../../docs/implementation/200-offline-provisional-batches.md) · [Design two](../../docs/implementation/201-offline-bounded-reconnect.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required independent fixtures
Verify provisional receipt separation, immutable origin prefix, destination scope/receipt and no duplicate authoritative effect. Preserve explicit differences between modeled golden outcomes, fault evidence and provider qualification. No production traffic, credentials or implementation assumed.

## OFF1 schema cutover authority (R066)

Inject G7 commit with lost ACK then G8 retirement and write revocation; resolve under separate current receipt authorization without the original codec. Repeat with denied projection; no prefix advance. Race a staged operation, activation and successor; no new effect under stale tuple and no successor while original is uncertain.

## Executable examples and independent proof boundaries (R081)

Stop at offset 2 on unsupported codec with no terminal settlement; offset 1 has independent proof and offset 3 remains pending. Checkpoint cannot use later syntactically valid input as proof for earlier unsettled work. Authorized receipt inspection does not produce remote effects.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Synthetic device queues 1 valid, 2 unresolved, 3 independently valid but depending on 2. Drop response after committed 1 and stop after unprovable 2. Reconnect resolves original 1 receipt without second effect; prefix stops at 1 and 3 remains pending even if ready for transport. In control add verified exact authorized terminal assessments for all and advance contiguously. Emit settlement roots, each effect count and hidden-scope refusal category.

## Paired interface R089 · V10

[Integration rule V10](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v10) · [Counterpart](../../tests/integration/outbox_interchange_and_federation.contract.md).

V10 local order half paired with tests/integration/outbox_interchange_and_federation: queue records 1 and 2 under admitted offline origin. Drop close observation for 1 after authoritative destination decision; local retained prefix does not infer ACK from delivery of 2. Resolve 1 using bound operation and typed digest with current authority, then independently prove 2. Emit origin prefix, resolution proofs and provisional versus authoritative evidence separately.

## Implementation acceptance R095-TESTS-10

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B10 setup: sequence offsets 1 eligible, 2 unknown, 3 eligible but must await contiguous ledger. Cut after exact destination acknowledges 1 durably but before device records it. Reconnect resolves 1 with original scope/data proof; prefix cannot cross 2 even if 3's independent receipt is readable. Preserve original pending states and typed uncertainty; count destination effects separately from receipts and local advancement.

## End-to-end schedule R098-V06-2

[Implementation schedule V06](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v06) · [Step 1](../../tests/fault/offline_grant_expiry.contract.md#end-to-end-schedule-r098-v06-1) · [Step 3](../../tests/integration/offline_scope_and_merge.contract.md#end-to-end-schedule-r098-v06-3). Documentary acceptance only; not executed.

V06 controlled interruption: of admitted O, cut after authoritative destination resolves exact O and before origin acknowledges. Reconnect fresh auth and resolve with same digest, never duplicate Apply. If scope revoked, leave local pending/unknown as applicable and no forced prefix advance. Out-of-window nonadmitted control cannot invent O from transport or reset evidence; close transient upload handles only.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R098-V06 hold exact device incarnation and destination scope digest invariant across reply-loss control, save pre/post local prefix plus independently observed destination effect count, and correlate original authoritative receipts without revealing keys. Positive resolves once; revoked receipt scope discloses nothing and does not advance prefix. Missing revoke/transport-cut event is Incomplete rather than a pass for an unused refusal.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Wire after original scoped local pending and authenticated remote settlement are distinguishable via samueldb-sync/src/synchronizer.rs and samueldb-sync/src/checkpoint.rs. Establish trusted synthetic origin prefix and original request/digest before transport loss, then reauthorize exact Resolve before any advancement. Offline release reviewer consumes independent effect and prefix evidence; missing current settlement/ack observation blocks reconnect proof and never licenses new Apply identity.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R098-V06-2, if the response-loss interception or current destination resolution check was not recorded, result is Incomplete; observed re-dispatch under changed identity or prefix advance across unknown is Fail. Unsupported OFF1 capability never spends or queues. Preserve sanitized original key/digest, immutable origin prefix and destination proof IDs, then rerun a fresh scoped fixture rather than replaying live pending work.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/201-offline-bounded-reconnect.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Use original prefix 1, unknown destination record 2 and fully readable record 3 as independent synthetic observations. Reconnect permits exact current Resolve for 2, but proof at 3 alone cannot advance durable prefix beyond 1. Verify authorized settlement evidence and current receipt visibility separately; no recompute/resubmit with fresh key. If closure cannot be proven, retain pending scope without escalating transport ack to disposition.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later separately qualified OFF1 reconnect/settlement. Scope exact origin identity/digest, fresh destination authorization and contiguous terminal receipt coverage must all be observed. Missing proof leaves pending/unknown and fenced prefix without silent resend or advancing around missing item. Requalify upon codec/schema or scope change using original authorized Resolve where applicable; failure is not evidence for new key or erased history.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Test-only synthetic device supplied to samueldb-sync/src/synchronizer.rs and scoped settled-prefix checks through samueldb-sync/src/checkpoint.rs. Queue capacity and receipt fixture cannot mint current destination permission or settle beyond contiguous authority. Missing definitive proof retains unresolved entry without new effect; incomplete observer is not confirmed no-op and rerun may not send actual queued device traffic.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ11 reconnect worksheet: queue 1 settled, 2 uncertain, 3 pending under original scoped device/incarnation. Record lost reply after 1 then exact original resolving decision on fresh allowed session; prefix stops before 2 even with readable status at 3. Independent ledger counts origin pending prefix and destination effects separately. Persist sanitized proof identifiers and revoke/no-retry observer; no live pending records. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L8: OFF1 schema cutover authority (R066) | Review section |
| Does not own | L8: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L32: literal candidate | Review context |
| Invariants | L38: literal candidate | Review context |
| Dependencies | L46: Build prerequisites and handoff R110 | Review section |
| Data model | L8: OFF1 schema cutover authority (R066) | Review section |
| Interfaces | L16: Implementation handoff R086 | Review section |
| Behaviour | L20: literal candidate | Review context |
| Integration | L16: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L3: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L52: Failure decisions R112 | Review section |
| Recovery | L52: Failure decisions R112 | Review section |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L64: Release qualification relevance R124 | Review section |
| Observability | L40: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Contract: tests/fault/offline_reconnect_disposition.rs | Review section |
| Acceptance criteria | L28: Implementation acceptance R095-TESTS-10 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-EEFD9C1C19152DD97C1E-C0E03918EF | 5 | evidence_group |
| TEST-EEFD9C1C19152DD97C1E-4491FC883B | 40 | evidence_group |
| TEST-EEFD9C1C19152DD97C1E-0D1D022C59 | 76 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L17–22, Implementation handoff R086; L21: Synthetic device queues 1 valid, 2 unresolved, 3 independently valid but depending on 2. Drop response after committed 1 and stop after unprovable 2. Reconnect resolves original 1 receipt without second effect; prefix stops at 1 and 3 remains pending even if ready for transport. In control add verified exact authorized terminal assessments for all and advance contiguously. Emit settlement roots, each effect count and hidden-scope refusal category. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L71–76, Dependency and authority boundary R127; L75: Test-only synthetic device supplied to samueldb-sync/src/synchronizer.rs and scoped settled-prefix checks through samueldb-sync/src/checkpoint.rs. Queue capacity and receipt fixture cannot mint current destination permission or settle beyond contiguous authority. Missing definitive proof retains unresolved entry without new effect; incomplete observer is not confirmed no-op and rerun may not send actual queued device traffic.; existing IDs TEST-EEFD9C1C19152DD97C1E-0D1D022C59 | Review applicability and completeness |
| Failure/recovery | L53–58, Failure decisions R112; L57: For R098-V06-2, if the response-loss interception or current destination resolution check was not recorded, result is Incomplete; observed re-dispatch under changed identity or prefix advance across unknown is Fail. Unsupported OFF1 capability never spends or queues. Preserve sanitized original key/digest, immutable origin prefix and destination proof IDs, then rerun a fresh scoped fixture rather than replaying live pending work. | Review applicability and completeness |
| Acceptance evidence | L77–83, Implementation evidence packet R132; L81: VQ11 reconnect worksheet: queue 1 settled, 2 uncertain, 3 pending under original scoped device/incarnation. Record lost reply after 1 then exact original resolving decision on fresh allowed session; prefix stops before 2 even with readable status at 3. Independent ledger counts origin pending prefix and destination effects separately. Persist sanitized proof identifiers and revoke/no-retry observer; no live pending records. NotRun.; existing IDs TEST-EEFD9C1C19152DD97C1E-0D1D022C59 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic queue and destination authority cutover with independent receipt projection and prefix evidence.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [200-offline-provisional-batches.md](../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../docs/implementation/201-offline-bounded-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-EEFD9C1C19152DD97C1E-R154-01.** Harness MUST check contiguous verified terminal prefix despite a later valid operation.

**TEST-EEFD9C1C19152DD97C1E-R154-01 (NotRun; verifies REQ-EEFD9C1C19152DD97C1E-R154-01).** NotRun — Queue 21 settles, 22 unsupported codec, 23 parse-valid; watermark stays 21, 23 remains pending.

**REQ-EEFD9C1C19152DD97C1E-R154-02.** Harness MUST distinguish authorized historical resolution from authority to create new mutation.

**TEST-EEFD9C1C19152DD97C1E-R154-02 (NotRun; verifies REQ-EEFD9C1C19152DD97C1E-R154-02).** NotRun — Op Q commits at G8 then write permission revoked at G9; authorized receipt resolver returns original outcome but new op rejected.

### Applicability and remaining decisions

Scoped synthetic testkit fixture only; no production state or profile qualification inferred.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use provisional origin history distinct from destination receipts; preserve immutable prefix and part identity. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [200-offline-provisional-batches.md](../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../docs/implementation/201-offline-bounded-reconnect.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [outbox_interchange_and_federation.contract.md](../integration/outbox_interchange_and_federation.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [offline_grant_expiry.contract.md](offline_grant_expiry.contract.md).

**REQ-EEFD9C1C19152DD97C1E-R193-01.** A reconnect retry MUST resolve the original destination operation without creating a duplicate effect.

**TEST-EEFD9C1C19152DD97C1E-R193-01 (NotRun; verifies REQ-EEFD9C1C19152DD97C1E-R193-01).** Freeze two provisional records o1/o2; accept first destination operation, lose response; reconnect with same origin prefix and original identity, compare one destination receipt and effect. Present altered second-record origin hash and require refusal before new dispatch. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified bounded reconnect protocol, sealed origin identity and destination receipt authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

OFF1-SETTLE0 candidate reconnect settlement only, no upload or owner commit. New independently proposed verification-only attachment: existing source tests/fault/offline_reconnect_disposition.rs as one private child module of crates/samueldb-sync/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector off1-settle0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/fault/offline_reconnect_disposition.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-sync/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-sync/src/lib.contract.md) · [390-r058-offline-settlement-contract.md](../../docs/implementation/390-r058-offline-settlement-contract.md).

**REQ-EEFD9C1C19152DD97C1E-R196-01.** Exact original group/decision and checkpoint MUST settle whole fixture membership once; missing reply or partial evidence may not remove overlay.

**TEST-EEFD9C1C19152DD97C1E-R196-01 (NotRun; verifies REQ-EEFD9C1C19152DD97C1E-R196-01).** NotRun: OF0-01 group G seq8,9 checkpoint7; staged→Submitted then lost reply→Unknown unchanged overlay, A-only partial no settlement. Exact complete Accepted with expected checkpoint produces candidate removal and checkpoint9; repeat Existing. Wrong same group body conflicts, independently compare cardinality and checkpoint. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** live destination auth/receipt provider unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/fault/offline_reconnect_disposition.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-OFFLINE_RECONNECT_DISPOSITION. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EEFD9C1C19152DD97C1E-R197-01.** Preserve exact approved role tests/fault/offline_reconnect_disposition.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EEFD9C1C19152DD97C1E-R197-01 (NotRun; verifies REQ-EEFD9C1C19152DD97C1E-R197-01).** RV197-APPROVAL: compare exact tests/fault/offline_reconnect_disposition.contract.md membership and scope VERIFY-OFFLINE_RECONNECT_DISPOSITION with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-EEFD9C1C19152DD97C1E-R235-01.** Exact selected private registered unit attachment for original synthetic state, identity, settlement/delivery and refusal fixtures, no actual network or store. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-EEFD9C1C19152DD97C1E-R235-01 (NotRun in design; verifies REQ-EEFD9C1C19152DD97C1E-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
