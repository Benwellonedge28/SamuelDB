---
document_id: "SDB-DOC-6248C2225FA96A3EEAB1"
title: "Rust contract: crates/samueldb-testkit/src/fault_injection.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/fault_injection.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/fault_injection.contract.md"
implementation_path: "crates/samueldb-testkit/src/fault_injection.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6248C2225FA96A3EEAB1-813FFB0E44","REQ-6248C2225FA96A3EEAB1-6D2BA34116","REQ-6248C2225FA96A3EEAB1-R154-01","REQ-6248C2225FA96A3EEAB1-R154-02","REQ-6248C2225FA96A3EEAB1-R158-01","REQ-6248C2225FA96A3EEAB1-R161-01","REQ-6248C2225FA96A3EEAB1-R163-01"]
test_ids: ["TEST-6248C2225FA96A3EEAB1-A2E94225D0","TEST-6248C2225FA96A3EEAB1-3C46EDE415","TEST-6248C2225FA96A3EEAB1-R154-01","TEST-6248C2225FA96A3EEAB1-R154-02","TEST-6248C2225FA96A3EEAB1-R158-01","TEST-6248C2225FA96A3EEAB1-R161-01","TEST-6248C2225FA96A3EEAB1-R163-01"]
referenced_requirement_ids: ["F56","F82"]
prior_document_sha256: "69cfa375f558c58be48638309ff8bdfa5f51734417989bc2e7e6f427b5ec3980"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fbbe694c56ec93ccd3996c797fe422608939a82dc78fd83c082193838168b3bc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6248C2225FA96A3EEAB1-813FFB0E44","REQ-6248C2225FA96A3EEAB1-6D2BA34116"],"dependency":["TEST-6248C2225FA96A3EEAB1-3C46EDE415"],"verification":["TEST-6248C2225FA96A3EEAB1-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-6248C2225FA96A3EEAB1-R154-01","test":"TEST-6248C2225FA96A3EEAB1-R154-01","status":"NotRun"},{"requirement":"REQ-6248C2225FA96A3EEAB1-R154-02","test":"TEST-6248C2225FA96A3EEAB1-R154-02","status":"NotRun"},{"requirement":"REQ-6248C2225FA96A3EEAB1-R158-01","test":"TEST-6248C2225FA96A3EEAB1-R158-01","status":"NotRun"},{"requirement":"REQ-6248C2225FA96A3EEAB1-R161-01","test":"TEST-6248C2225FA96A3EEAB1-R161-01","status":"NotRun"},{"requirement":"REQ-6248C2225FA96A3EEAB1-R163-01","test":"TEST-6248C2225FA96A3EEAB1-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/fault_injection.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/fault_injection.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Named fixture, oracle, simulated faults/seed and profile → scoped result evidence

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Owned harnesses and deterministic assurance (R081)

Coordinate deterministic barriers by owning event and attempt generation, not wall-clock sleeps. Verify the requested barrier was reached and fault was consumed exactly once, otherwise mark test inconclusive. A late injected stop must not be mistaken for an earlier crash boundary.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Represent named hooks as reached, blocked, released, and observed outcomes carrying operation ID, owning scope and occurrence ordinal. Run two attempts staged at BeforeRootSwitch; releasing only attempt 1 cannot consume attempt 2's injection. Missing or duplicate finish event, unknown hook, timeout before hook and fault not exercised are explicit incomplete evidence. Use no wall-clock sleeps to establish order.

## Paired interface R090 · E03

[Integration rule E03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#e03) · [Counterpart](../../../tests/fault/live_authorization.contract.md).

E03 schedule half paired with tests/fault/live_authorization: define immutable event order Bind(G7), Prepare(response), Revoke(G8), ReleaseAttempt. Independently drive the no-revocation control and post-release historical observations rather than changing effective order silently. Record reached gate and exact owner/request/event ordinal. Missing gate is Incomplete, not denial success.

## Implementation acceptance R094-TESTS-01

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A01 condition: two local operations have identical hook names but distinct ordinal/operation IDs. Interrupt only A at PreparedBeforePublish, fully close A, then admit B and let B reach normal release. Expected: G1-V A leaves old root, B completes only after valid own admission; never simulate concurrent active G1-V writers. Clear A's injected token after terminal cleanup; B's hook schedule remains intact. Evidence: exact control arrival IDs and per-operation root switch counts; missing reached hook returns Incomplete, not Passed.

## End-to-end schedule R098-V01-2

[Implementation schedule V01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v01) · [Step 1](../../../crates/samueldb-testkit/src/database.contract.md#end-to-end-schedule-r098-v01-1) · [Step 3](../../../tests/integration/isolation.contract.md#end-to-end-schedule-r098-v01-3). Documentary acceptance only; not executed.

V01 controlled interruption: after I privately stages tuple, freeze at BeforeRootSwitch; R sees no value and J cannot consume any I cursor. Cancel first isolated run before switch; positive clone instead crosses verified switch then signals cancellation. Confirm matched hook occurrence per run; drain candidate/private cursor charges on appropriate owner paths. A missed hook invalidates fixture.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Install test-only before-final-publication and after-root-switch observation gates by exact admitted operation, instance incarnation and single-use hook ordinal. Require the intended stop to be acknowledged before a cancellation fixture can advance; missed, duplicated or consumed-by-another-operation hooks return Incomplete rather than pass. Report old/new observable root and rank fault-witness scope separately from injected result, with no elapsed-time-only assertions.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wait for samueldb-storage-memory/src/store.rs to own atomic root publication and samueldb-transaction/src/commit.rs to own final decision. Provide test-target-only observation adapters for prepared, pre-switch and post-switch checkpoints after the fixture reserves exact actor identities. Integration/transaction_atomicity consumes matched hook evidence; missing target-scoped observer blocks the fault case. Hooks must not become runtime dispatch or privileged public API.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R094 A01, no matching operation/ordinal hook means Incomplete; a matching hook with an unexpected publication sequence means Fail; an unadmitted profile is Unsupported before arming. Preserve run schedule and observed counters under exact build/profile, redacting scoped data. Rerun only on a fresh fixture with restored named hook and unchanged expected order, not by editing lost timestamps into evidence.

## Master clause reconciliation R118 M50-016

[Pinned master clause M50-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2996-L2996) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m50-016). Reviewed-partial; design only, runtime NotRun.

Fault-injection signoff must require proof that the declared named owner phase was reached, selected immutable attempt and before/after observation order, not merely installed harness configuration. Matched interruption records expected result and independent state oracle, missed or wrong-owner trigger records Incomplete, and reached contradictory effect records Fail. Keep control deterministic without production APIs or wall-clock-only criteria.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required observation support for named G1-V before/after publication and cancellation schedules, scoped to test target and owner attempt. Missed/misordered hook blocks acceptance as Incomplete, rather than using wall-clock pauses as a witness. Instrumentation is diagnosis only, never public privileged API. Passing volatile hooks cannot be reused as evidence of durable crash, optional topology, or deployment readiness.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Only samueldb-transaction/src/commit.rs can authorize root terminal, and samueldb-storage-memory/src/store.rs owns coherent switch; test hooks only pause or deliver observed fixture events via safe test target. Exercise duplicate/wrong-attempt hook control and require no change to actual transition while test evidence refuses or marks Incomplete. Cannot add public cancel/switch override or recover a lost response by manipulating root state.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK05 hook packet: record reached occurrence, phase, instance and operation ID before authorizing pre-swap cancellation; after-swap cancellation belongs to a fresh identical fixture. Compare exact named gate order and root switch count instead of sleeps. Missing hook leaves Incomplete, not cancellation evidence. Retain grant-release and pause/resume events linked to unrelated-control attempt so one injection cannot consume another. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: G1-V first-build evidence R102 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/fault_injection.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6248C2225FA96A3EEAB1-813FFB0E44 | 12 | requirement_group |
| REQ-6248C2225FA96A3EEAB1-6D2BA34116 | 17 | requirement_group |
| TEST-6248C2225FA96A3EEAB1-A2E94225D0 | 22 | evidence_group |
| TEST-6248C2225FA96A3EEAB1-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: Represent named hooks as reached, blocked, released, and observed outcomes carrying operation ID, owning scope and occurrence ordinal. Run two attempts staged at BeforeRootSwitch; releasing only attempt 1 cannot consume attempt 2's injection. Missing or duplicate finish event, unknown hook, timeout before hook and fault not exercised are explicit incomplete evidence. Use no wall-clock sleeps to establish order. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Apply bounded reproducible negative/positive case, preserve pass/fail/skip and cleanup; existing IDs REQ-6248C2225FA96A3EEAB1-813FFB0E44, REQ-6248C2225FA96A3EEAB1-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: Only samueldb-transaction/src/commit.rs can authorize root terminal, and samueldb-storage-memory/src/store.rs owns coherent switch; test hooks only pause or deliver observed fixture events via safe test target. Exercise duplicate/wrong-attempt hook control and require no change to actual transition while test evidence refuses or marks Incomplete. Cannot add public cancel/switch override or recover a lost response by manipulating root state.; existing IDs TEST-6248C2225FA96A3EEAB1-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R112; L72: For R094 A01, no matching operation/ordinal hook means Incomplete; a matching hook with an unexpected publication sequence means Fail; an unadmitted profile is Unsupported before arming. Preserve run schedule and observed counters under exact build/profile, redacting scoped data. Rerun only on a fresh fixture with restored named hook and unchanged expected order, not by editing lost timestamps into evidence. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R131; L96: VPK05 hook packet: record reached occurrence, phase, instance and operation ID before authorizing pre-swap cancellation; after-swap cancellation belongs to a fresh identical fixture. Compare exact named gate order and root switch count instead of sleeps. Missing hook leaves Incomplete, not cancellation evidence. Retain grant-release and pause/resume events linked to unrelated-control attempt so one injection cannot consume another. NotRun.; existing IDs TEST-6248C2225FA96A3EEAB1-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6248C2225FA96A3EEAB1-813FFB0E44, REQ-6248C2225FA96A3EEAB1-6D2BA34116 and existing verification identifiers TEST-6248C2225FA96A3EEAB1-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Named fixture, deterministic schedule, fault point and oracle → scoped test evidence. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [416-r085-first-implementation-handoff.md](../../../docs/implementation/416-r085-first-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-6248C2225FA96A3EEAB1-R154-01.** MUST verify the exact reached hook and operation identity before claiming injected failure

**TEST-6248C2225FA96A3EEAB1-R154-01 (NotRun; verifies REQ-6248C2225FA96A3EEAB1-R154-01).** Schedule before-switch hook for op1 but receive op2 hook; mark incomplete, not pass or simulated success. (NotRun).

**REQ-6248C2225FA96A3EEAB1-R154-02.** MUST record distinct pre/post-publication observations and release test resources without changing owner state

**TEST-6248C2225FA96A3EEAB1-R154-02 (NotRun; verifies REQ-6248C2225FA96A3EEAB1-R154-02).** Inject cancellation before switch then after coherent switch in separate attempts; first no frontier change, second resolve original CommittedVolatile; runner never assigns terminal state. (NotRun).

### Applicability and remaining decisions

Required named G1-V fault schedules. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

For the R154-02 volatile fault schedule, resolve means observe completion of the same still-live admitted CommitWrite invocation whose owner already installed the root. Pause its response after switch, inject cancellation before delivery, release same invocation and inspect known CommittedVolatile. No new lookup endpoint, replay key, retry or reconstructed reply after process destruction. If harness loses the only operation/result observation, retain Incomplete/NotRun rather than claim recovered result. A stale token cannot call a second commit; a newly authorized independent writer is distinct work.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [transactions.contract.md](transactions.contract.md).

**REQ-6248C2225FA96A3EEAB1-R158-01.** Fault injection MUST observe post-switch result only on same authorized live invocation or mark evidence incomplete, without replaying G1-V original operation.

**TEST-6248C2225FA96A3EEAB1-R158-01 (NotRun; verifies REQ-6248C2225FA96A3EEAB1-R158-01).** NotRun — Pause actual invocation after swap, cancel, resume original response; exactly one switch and known volatile outcome. Destroy separate volatile instance before response and verify fresh genesis plus stale token rejection, not original outcome lookup.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-6248C2225FA96A3EEAB1-R161-01.** Fault fixture MUST separately identify no-call, submitted/unknown, and reachable/barrier-proved cuts by actual reached hook, original fence and operation; a software injected event is not hardware qualification.

**TEST-6248C2225FA96A3EEAB1-R161-01 (NotRun; verifies REQ-6248C2225FA96A3EEAB1-R161-01).** NotRun: Inject failure at three synthetic cuts around standalone append, then tag the middle hook incorrectly; report that run Invalid/Blocked rather than claiming an achieved cut.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Define only abstract synthetic fault observation boundaries around original reservation evidence admission, owner publication response and authority/custody observation. Record exact profile/root, immutable fixture identity and independently expected owner status. A missing response or unverified historical range cannot be treated as known absence; later controlled observation of original identity is separate. No real device, provider or attack exercise is specified. Mark actual hook/provider absence NotRun or Blocked.

Controlling design references: [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-6248C2225FA96A3EEAB1-R163-01.** MUST retain separately scoped protective evidence and original operation uncertainty across simulated interruption.

**TEST-6248C2225FA96A3EEAB1-R163-01 (NotRun; verifies REQ-6248C2225FA96A3EEAB1-R163-01).** Proposed NotRun: synthetic fixture records accepted allocation observation and absent subsequent authority response; output Unknown/Incomplete, original identity retained, no new allocation or terminal asserted.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
