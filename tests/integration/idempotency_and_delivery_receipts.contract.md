---
document_id: "SDB-DOC-8943AAEEF97E2CD1FBBB"
title: "Contract: tests/integration/idempotency_and_delivery_receipts.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/idempotency_and_delivery_receipts.rs"
contract_level: 5
design_path: "tests/integration/idempotency_and_delivery_receipts.contract.md"
implementation_path: "tests/integration/idempotency_and_delivery_receipts.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8943AAEEF97E2CD1FBBB-R150-01","REQ-8943AAEEF97E2CD1FBBB-R150-02","REQ-8943AAEEF97E2CD1FBBB-R193-01","REQ-8943AAEEF97E2CD1FBBB-R196-01","REQ-8943AAEEF97E2CD1FBBB-R197-01"]
test_ids: ["TEST-8943AAEEF97E2CD1FBBB-440AC05233","TEST-8943AAEEF97E2CD1FBBB-C0A1699B44","TEST-8943AAEEF97E2CD1FBBB-88B49A6CAB","TEST-8943AAEEF97E2CD1FBBB-R150-01","TEST-8943AAEEF97E2CD1FBBB-R150-02","TEST-8943AAEEF97E2CD1FBBB-R193-01","TEST-8943AAEEF97E2CD1FBBB-R196-01","TEST-8943AAEEF97E2CD1FBBB-R197-01"]
referenced_requirement_ids: ["P088","P089","P090"]
prior_document_sha256: "8045f13e9082281990a05512d207552fa90d7028eca9f0bbf21a6cdfb6c8cea8"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "94402d46bd3173550412444de5268da60d293a89842a39d216c618858f8b9be3"
paired_requirement_tests: [{"requirement":"REQ-8943AAEEF97E2CD1FBBB-R150-01","test":"TEST-8943AAEEF97E2CD1FBBB-R150-01","status":"NotRun"},{"requirement":"REQ-8943AAEEF97E2CD1FBBB-R150-02","test":"TEST-8943AAEEF97E2CD1FBBB-R150-02","status":"NotRun"},{"requirement":"REQ-8943AAEEF97E2CD1FBBB-R193-01","test":"TEST-8943AAEEF97E2CD1FBBB-R193-01","status":"NotRun"},{"requirement":"REQ-8943AAEEF97E2CD1FBBB-R196-01","test":"TEST-8943AAEEF97E2CD1FBBB-R196-01","status":"NotRun"},{"requirement":"REQ-8943AAEEF97E2CD1FBBB-R197-01","test":"TEST-8943AAEEF97E2CD1FBBB-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P088 import replay ledger, P089 multi-region continuity and P090 delivery receipt provider."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"real idempotency owner/import, publisher delivery and application receipts held."}
approved_design_scopes: ["VERIFY-IDEMPOTENCY_AND_DELIVERY_RECEIPTS: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/idempotency_and_delivery_receipts.rs

**Proposed test source, design only.** Owner: testkit. [P088](../../docs/implementation/264-p088-import-replay-and-receipts.md) · [P089](../../docs/implementation/265-p089-multi-region-offline-continuity.md) · [P090](../../docs/implementation/266-p090-publisher-delivery-receipts.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Differentiate original receipt lookup, retry of same canonical digest, and reuse of identity with changed intent. Count logical effects independently of delivery attempts; after one lost acknowledgement, only the same authorized decision can be resolved, and redelivery is not a second logical effect.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Once B commits under V9 lose ack, then issue probe E with the original key and exact digest. Repeat after the checkpoint restarts verified store. Both entitled resolves return position 2, while changed canonical request under same key refuses with unchanged frontier 4. Emit operation/resolution discriminator and typed scope outcome without raw credentials.

## Paired interface R090 · E09

[Integration rule E09](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e09) · [Counterpart](../../tests/compatibility/opaque_outcome_adapters.contract.md).

E09 authority half paired with tests/compatibility/opaque_outcome_adapters: publish one original operation O on qualified durable path, then lose response. Independent decision ledger stores exact operation identity/digest and count one. Same authorized Resolve retrieves same status; changed digest or independently removed permission does not alter original disposition. Emit effects and receipt identity separately from transport counters.

## Implementation acceptance R094-TESTS-11

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A11 condition: trace B at logical position 2 and trace F abort measured at unchanged frontier 4. Interrupt after B/F authoritative dispositions and before caller learns results, then checkpoint/reopen qualified branch. Both original keys/digests resolve separately with current scope; substituting B's digest for F refuses, no new disposition. Emit exact receipt-origin coordinates and effect count while clearing stale local correlation state.

## End-to-end schedule R099-V05-3

[Implementation schedule V05](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v05) · [Step 1](../../crates/samueldb-testkit/src/transactions.contract.md#end-to-end-schedule-r099-v05-1) · [Step 2](../../tests/compatibility/opaque_outcome_adapters.contract.md#end-to-end-schedule-r099-v05-2). Documentary acceptance only; not executed.

V05 independent observable: one effect at position 2 and exact original authorized receipt after fresh resolution; duplicate valid Resolve leaves row and frontier unchanged. Wrong scoped/digest probe neither discloses receipt nor changes count. Emit initial response loss, new session/request ID, stable operation authority and independent Apply count.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V05-3 record qualified durable target, B's exact original effect and receipt coordinates, caller correlation rotation and independent mutation count. A valid repeat Resolve must leave frontier unchanged and wrong scope/digest must produce neither exposure nor duplicate effect. Missing scope rejection or Apply-versus-Resolve observation marks Incomplete, not verified delivery behavior.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require verified samueldb-transaction/src/retry.rs resolution and samueldb-transaction/src/durability.rs proof before integrating D1C B receipt fixtures. Freeze original key/digest and independent effects ledger, publish one qualified decision, then isolate the initial response and exercise fresh authorized resolution. SDK/operational evidence consumes exact original identity and frontier, not local correlation. Missing reached barrier or independent Apply-count observer blocks idempotency evidence; no production loss hooks are required.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R099-V05-3: a mismatched digest or scope is expected to refuse original authorized receipt without effect. Reached new Apply, rewritten terminal or second commit for original B is Fail; absent independent mutation count or observed correlation rollover is Incomplete. Preserve private receipt identity and redacted attempt trace, close transient session only, rerun original scoped cloned decision without fabricating a new effect.

## Master clause reconciliation R117 M42-007

[Pinned master clause M42-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2846-L2846) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m42-007). Reviewed-partial; design only, runtime NotRun.

Retry fixture owner checks three independent cases against same qualified durable scope: exact replay of lost-response B, same key/different canonical digest, and absent retained evidence on a different fresh query. The first returns original admitted position/receipt with one effect, second refuses without disclosing protected original data, third does not prove no prior admission. Record actual Apply vs Resolve calls, not client status text.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified receipt replay/settlement profiles, not G1-V volatile success. Transaction/outcome owner must show exact original scoped effect and authorized resolution trace with counts independent of delivery. Missing proof maintains Unknown or refusal, no fresh effect from retry. Requalify codec, custody, replay window and destination/provider semantics; local cache proof or display ACK cannot transfer one profile's durable claim.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Record independently expected receipt through samueldb-transaction/src/retry.rs and qualified terminal facts through samueldb-transaction/src/durability.rs. Test dropping the response may not itself write a new decision, fabricate original receipt or infer historical NotAdmitted. Missing durable identity/current authorized resolve leaves UnknownOutcome or denied scope; no fresh automatic Apply through a fixture shortcut.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP22 original-outcome worksheet: admitted durable B one committed Apply, drop response, then two eligible Resolve calls return original receipt with unchanged frontier. Negative same human operation label but mismatched digest or unauthorized receipt scope cannot disclose prior proof or launch another write. Archive independent Apply/decision/delivery counters and current-scope comparator observation, not raw operation credentials. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L66: Dependency and authority boundary R129 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L42: Build prerequisites and handoff R109 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R085 | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/idempotency_and_delivery_receipts.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L50: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R115 | Review section |
| Recovery | L48: Failure decisions R115 | Review section |
| Serialization | L64: literal candidate | Review context |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/idempotency_and_delivery_receipts.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8943AAEEF97E2CD1FBBB-440AC05233 | 5 | evidence_group |
| TEST-8943AAEEF97E2CD1FBBB-C0A1699B44 | 36 | evidence_group |
| TEST-8943AAEEF97E2CD1FBBB-88B49A6CAB | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Harness counts owner decisions/effects separately from local transport attempts, job receipts and delivery observations. Input includes original authenticated scope, operation identity/digest, admitted receipt profile, and injected response loss. G1-V has no exported durable retry identity.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [403-r062-native-concurrent-writer-profile.md](../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [retry.contract.md](../../crates/samueldb-transaction/src/retry.contract.md) · [job_receipts.contract.md](../../crates/samueldb-transaction/src/job_receipts.contract.md) · [264-p088-import-replay-and-receipts.md](../../docs/implementation/264-p088-import-replay-and-receipts.md) · [266-p090-publisher-delivery-receipts.md](../../docs/implementation/266-p090-publisher-delivery-receipts.md).

### Normative behaviour and paired verification

**REQ-8943AAEEF97E2CD1FBBB-R150-01.** MUST distinguish current local volatile success from qualified durable original-key resolution. Lost acknowledgement after durable terminal invocation with no proof at caller is unresolved; retry may only resolve/reuse original authorized scoped key/digest where profile supports it. No new operation to fix response uncertainty.

**TEST-8943AAEEF97E2CD1FBBB-R150-01 (NotRun; verifies REQ-8943AAEEF97E2CD1FBBB-R150-01).** D1C admitted B commits once, lose response. Probe same authorized key/digest before/after qualified restart and verify original receipt/position; same key changed digest conflicts, wrong scope discloses no existence. Compare independent owner effect counter 1 versus multiple delivery attempts. G1-V restart yields fresh empty incarnation, no historical receipt.

**REQ-8943AAEEF97E2CD1FBBB-R150-02.** MUST distinguish job/publisher delivery evidence from mutation commit or receipt. Verified ack records delivery only, stale ack or changed intent cannot authorize cursor advance or replay to new effect; expired-window fence prevents re-admission as a new operation.

**TEST-8943AAEEF97E2CD1FBBB-R150-02 (NotRun; verifies REQ-8943AAEEF97E2CD1FBBB-R150-02).** In qualified receipt lane accept one job decision and lose publish ack. Re-deliver same canonical identity with proof; owner effect remains 1. Inject ack of different digest/epoch or expired original retry window, reject/explicitly unresolved as applicable without new effect. Preserve actual delivery/decision statuses independently.

### Applicability and open decisions

Testkit cannot mint receipts, prove external delivery or trigger real payment/operation; only synthetic fixture with named owner and profile.

**Open before D4:** Exact durable recovery/receipt retention, job/outbox and CDC integration profiles require independent qualification; all runtime cases NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Store original source change identity separate from local intake and delivery claim; evaluate owner effect and delivery at different boundaries. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [264-p088-import-replay-and-receipts.md](../../docs/implementation/264-p088-import-replay-and-receipts.md) · [265-p089-multi-region-offline-continuity.md](../../docs/implementation/265-p089-multi-region-offline-continuity.md) · [266-p090-publisher-delivery-receipts.md](../../docs/implementation/266-p090-publisher-delivery-receipts.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [opaque_outcome_adapters.contract.md](../compatibility/opaque_outcome_adapters.contract.md) · [425-r094-implementation-acceptance-cards.md](../../docs/implementation/425-r094-implementation-acceptance-cards.md) · [430-r099-end-to-end-schedules-round-two.md](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md).

**REQ-8943AAEEF97E2CD1FBBB-R193-01.** Lost publisher acknowledgement MUST not cause a new logical import or duplicate authoritative operation.

**TEST-8943AAEEF97E2CD1FBBB-R193-01 (NotRun; verifies REQ-8943AAEEF97E2CD1FBBB-R193-01).** Import source event E once, make owner receipt R durable, lose publish ack; repeat original E and resolve R. Count one committed effect and distinguish absent delivery confirmation from failure; compare independent record and attempt traces. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P088 import replay ledger, P089 multi-region continuity and P090 delivery receipt provider..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

STREAM1-STEP0 fixture credit, receipt and checkpoint transitions. New independently proposed verification-only attachment: existing source tests/integration/idempotency_and_delivery_receipts.rs as one private child module of crates/samueldb-stream/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector stream1-step0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/idempotency_and_delivery_receipts.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-stream/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-stream/src/lib.contract.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md).

**REQ-8943AAEEF97E2CD1FBBB-R196-01.** Same current receipt ACK MUST advance fixture frontier only once with separately preserved credit; admission or delivery is not owner commitment.

**TEST-8943AAEEF97E2CD1FBBB-R196-01 (NotRun; verifies REQ-8943AAEEF97E2CD1FBBB-R196-01).** NotRun: ST0-01 caps100 bytes/2 batches grant70/1, deliver71 pauses unchanged; deliver60 succeeds credit10/0 and one outstanding. ACK current receipt advances frontier, credits10/0; duplicate Existing no additional charge or advance. Independent exact counter ledger, never actual publish or outbox effect. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** real idempotency owner/import, publisher delivery and application receipts held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/idempotency_and_delivery_receipts.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-IDEMPOTENCY_AND_DELIVERY_RECEIPTS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8943AAEEF97E2CD1FBBB-R197-01.** Preserve exact approved role tests/integration/idempotency_and_delivery_receipts.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8943AAEEF97E2CD1FBBB-R197-01 (NotRun; verifies REQ-8943AAEEF97E2CD1FBBB-R197-01).** RV197-APPROVAL: compare exact tests/integration/idempotency_and_delivery_receipts.contract.md membership and scope VERIFY-IDEMPOTENCY_AND_DELIVERY_RECEIPTS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-8943AAEEF97E2CD1FBBB-R235-01.** Exact selected private registered unit attachment for original synthetic state, identity, settlement/delivery and refusal fixtures, no actual network or store. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-8943AAEEF97E2CD1FBBB-R235-01 (NotRun in design; verifies REQ-8943AAEEF97E2CD1FBBB-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
