---
document_id: "SDB-DOC-C932BD604F17C5E6B159"
title: "Rust contract: crates/samueldb-testkit/src/transactions.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/transactions.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/transactions.contract.md"
implementation_path: "crates/samueldb-testkit/src/transactions.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C932BD604F17C5E6B159-813FFB0E44","REQ-C932BD604F17C5E6B159-6D2BA34116","REQ-C932BD604F17C5E6B159-R154-01","REQ-C932BD604F17C5E6B159-R154-02","REQ-C932BD604F17C5E6B159-R158-01","REQ-C932BD604F17C5E6B159-R161-01","REQ-C932BD604F17C5E6B159-R163-01"]
test_ids: ["TEST-C932BD604F17C5E6B159-A2E94225D0","TEST-C932BD604F17C5E6B159-DCB9B47944","TEST-C932BD604F17C5E6B159-D1764D4AC7","TEST-C932BD604F17C5E6B159-R154-01","TEST-C932BD604F17C5E6B159-R154-02","TEST-C932BD604F17C5E6B159-R158-01","TEST-C932BD604F17C5E6B159-R161-01","TEST-C932BD604F17C5E6B159-R163-01"]
referenced_requirement_ids: ["F56","F82","P099"]
prior_document_sha256: "9f277d228cc69afa5fc6701beb40a5d964c9a910b21afe3d8abfbec14c765ece"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7de42e97c1d47a025a43a78de39f9a31bfac35deca69e36e0502836bf67fa828"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C932BD604F17C5E6B159-813FFB0E44","REQ-C932BD604F17C5E6B159-6D2BA34116"],"dependency":["TEST-C932BD604F17C5E6B159-D1764D4AC7"],"verification":["TEST-C932BD604F17C5E6B159-D1764D4AC7"]}}
paired_requirement_tests: [{"requirement":"REQ-C932BD604F17C5E6B159-R154-01","test":"TEST-C932BD604F17C5E6B159-R154-01","status":"NotRun"},{"requirement":"REQ-C932BD604F17C5E6B159-R154-02","test":"TEST-C932BD604F17C5E6B159-R154-02","status":"NotRun"},{"requirement":"REQ-C932BD604F17C5E6B159-R158-01","test":"TEST-C932BD604F17C5E6B159-R158-01","status":"NotRun"},{"requirement":"REQ-C932BD604F17C5E6B159-R161-01","test":"TEST-C932BD604F17C5E6B159-R161-01","status":"NotRun"},{"requirement":"REQ-C932BD604F17C5E6B159-R163-01","test":"TEST-C932BD604F17C5E6B159-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/transactions.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/transactions.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized transaction context and immutable snapshot plus staged actions → verified state transition or intent

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Retain permissions, read predicates and validated effects; only transaction owner publishes decision

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflict, Denied, Stale, Cancelled or UnknownOutcome according to phase

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Staged and durable differ after interruption; idempotent retry resolves recorded decision
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Drive contention by explicit deterministic barriers and compare histories to an independent isolation oracle under the requested profile. Use different keys protected by the same predicate to distinguish snapshot write-conflict checks from serializable phantom protection. Unreached scheduled interleavings are inconclusive, not passes.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-007), [M53-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-009).

Verify engine-owned uniqueness and referential invariants with two sessions and adversarial interleaving. An action rejected for a dangling reference leaves the other staged table changes invisible; exactly one conflicting unique reservation can commit under the fixture's documented constraint semantics.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Drive the test writer through typed admission, prepare, classification, release, final owner join. Compare canonical old/new state and receipt observations independently after cancelled predecision versus known postdecision. If an invalid second stage is refused while prior admissible stage remains eligible, oracle distinguishes per-stage refusal from terminal abort. Emit stage outcomes plus exact reservation baseline and sibling scope checks.

## Paired interface R089 · V02

[Integration rule V02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#v02) · [Counterpart](../../../tests/integration/transaction_atomicity.contract.md).

V02 schedule half paired with tests/integration/transaction_atomicity: in two separate G1-V runs stage A=1 and B=2 in one candidate; insert cancel on opposite sides of owner root switch. Independent observation list uses immutable old/new roots, virtual schedule and admitted effect count, not status words from façade. Emit reached-control names and root switch count; missing hook means fixture incomplete.

## Paired interface R093 · V02

[Integration rule V02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#v02) · [Counterpart](../../../examples/transactions/src/main.contract.md).

V02 phase half: configure two independent synthetic executions of a G1-V candidate staging A=3 and B=4. Capture named pre-swap and post-swap gates and authoritative root switch counter, plus independent durable-receipt spy. A cancellation injection succeeds only upon observed matched gate; unexercised phase fails fixture completeness. Expected old/old then new/new, never mixed, receipt count zero in both. Request optional savepoint with profile absent and observe no stage or custody effect.

## Implementation acceptance R096-TESTS-03

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C03 fixture: G1-V stage ordinary Put K then separately reject typed bad field M. Interrupt after rejected stage before root swap and observe no published row; qualified committed control may publish K only, with no K-before-swap success and no unconditional whole-transaction abort inferred from failed individual admission. Release private draft on controlled writer cancellation; log stage outcomes and frontier independently.

## End-to-end schedule R099-V05-1

[Implementation schedule V05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v05) · [Step 2](../../../tests/compatibility/opaque_outcome_adapters.contract.md#end-to-end-schedule-r099-v05-2) · [Step 3](../../../tests/integration/idempotency_and_delivery_receipts.contract.md#end-to-end-schedule-r099-v05-3). Documentary acceptance only; not executed.

V05 setup: choose qualified D1C operation B with original frozen digest/key and effect at position 2; track independent authority receipt and connection-local request correlation. Assign exact effect-count baseline zero and matching positive recovery scope. Keep separate journal state and durable replay evidence.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V05-1 distinguish D1C B stable key/digest, owner decision at original 2 and pre/post reconnect correlation with a separate one-effect ledger. Require no second Apply when unknown initial response is resolved with current authorization. Absent mutation counter or receipt provenance instrumentation returns Incomplete, not successful idempotency merely because final rows match.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-transaction/src/state.rs models open→staged transitions and samueldb-transaction/src/commit.rs provides owner-controlled publication, with explicit core database admission. Use fixture-defined pre/post root and independent disposition ledgers before fault adapters are armed. Lifecycle and atomicity consume visible roots and typed outcome separately; unavailable hooks or receipt-less G1-V mode cannot be padded with durable evidence.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R099-V05-1: matching durable B identity is the only eligible original receipt; wrong scoped resolution is expected refusal. A repeated Apply effect or correlation-based receipt replacement is reached Fail. Unseen timeout or missing independent effect counter is Incomplete. Preserve qualified synthetic terminal ledger and local response trace but not raw credentials; rerun isolated replay under same selected scope or a separately recorded changed-authority case.

## Master clause reconciliation R118 M42-008

[Pinned master clause M42-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2847-L2847) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m42-008). Reviewed-partial; design only, runtime NotRun.

Testkit owns one synthetic cancellation trace ID per attempt and compares private cancellation request, qualified terminal authority and public result independently. Prior to G1-V root swap cancellation leaves old frontier and drops unpublished effects; immediately after swap known CommittedVolatile survives the cancellation. Also cut during child drain to verify no second release. A cancelled wait on an optional qualified durable provider is not itself terminal Abort.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Required scoped G1-V transaction evidence: one admitted writer, independent outside snapshot, post-switch CommittedVolatile and pre-switch refusal with no frontier change. Missing phase attribution blocks this exact transaction claim rather than treating zero rows as observed rollback. The same helper's D1C lost-reply and receipt branch needs a separate qualified provider; never import durable receipt requirements into the volatile runner.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use only named owner request and current operation identity through samueldb-transaction/src/state.rs and samueldb-transaction/src/commit.rs; a test supervisor is allowed to pause a scoped attempt, not to set disposition or forcibly publish against caller scope. If exact before/after observation unavailable, stop case Incomplete and release only draft-owned items, preserving independently known authoritative outcome.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK06 stage packet: under one G1-V writer admit valid K=7, separately refuse malformed M, and inspect overlay/reservation before commit; K remains staged and M absent. Positive commit publishes precisely K, while independent explicit cancellation drops all draft stages and leaves old root. Keep per-stage result, overlay generation, terminal result and snapshots separately; no fabricated Abort, WAL or durable replay. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-014

**Large value staging.**

- **Input and exact expected result:** G1-V stage exact key K=2^128 with valid typed decimal payload, then attempt text-key spelling with identical digits where only Integer admitted. Independent stage oracle admits K and rejects Text without disturbing earlier valid overlay. Close writer in separate cancel-before control; no row/frontier effect.
- **Scope, failure and reviewer evidence:** Hold synthetic input, stage/barrier observations and retained charges separately. Bad type and grant exhaustion are independent tests; lack of current/outcome observation is Incomplete. No durable or multiwriter profile inferred. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L77: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L67: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/transactions.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C932BD604F17C5E6B159-813FFB0E44 | 12 | requirement_group |
| REQ-C932BD604F17C5E6B159-6D2BA34116 | 17 | requirement_group |
| TEST-C932BD604F17C5E6B159-A2E94225D0 | 22 | evidence_group |
| TEST-C932BD604F17C5E6B159-DCB9B47944 | 67 | evidence_group |
| TEST-C932BD604F17C5E6B159-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: Drive the test writer through typed admission, prepare, classification, release, final owner join. Compare canonical old/new state and receipt observations independently after cancelled predecision versus known postdecision. If an invalid second stage is refused while prior admissible stage remains eligible, oracle distinguishes per-stage refusal from terminal abort. Emit stage outcomes plus exact reservation baseline and sibling scope checks. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Retain permissions, read predicates and validated effects; only transaction owner publishes decision; existing IDs REQ-C932BD604F17C5E6B159-813FFB0E44, REQ-C932BD604F17C5E6B159-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Use only named owner request and current operation identity through samueldb-transaction/src/state.rs and samueldb-transaction/src/commit.rs; a test supervisor is allowed to pause a scoped attempt, not to set disposition or forcibly publish against caller scope. If exact before/after observation unavailable, stop case Incomplete and release only draft-owned items, preserving independently known authoritative outcome.; existing IDs TEST-C932BD604F17C5E6B159-D1764D4AC7 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R113; L84: R099-V05-1: matching durable B identity is the only eligible original receipt; wrong scoped resolution is expected refusal. A repeated Apply effect or correlation-based receipt replacement is reached Fail. Unseen timeout or missing independent effect counter is Incomplete. Preserve qualified synthetic terminal ledger and local response trace but not raw credentials; rerun isolated replay under same selected scope or a separately recorded changed-authority case. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R131; L108: VPK06 stage packet: under one G1-V writer admit valid K=7, separately refuse malformed M, and inspect overlay/reservation before commit; K remains staged and M absent. Positive commit publishes precisely K, while independent explicit cancellation drops all draft stages and leaves old root. Keep per-stage result, overlay generation, terminal result and snapshots separately; no fabricated Abort, WAL or durable replay. NotRun.; existing IDs TEST-C932BD604F17C5E6B159-D1764D4AC7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C932BD604F17C5E6B159-813FFB0E44, REQ-C932BD604F17C5E6B159-6D2BA34116 and existing verification identifiers TEST-C932BD604F17C5E6B159-D1764D4AC7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped owner request, independent snapshots and schedule → observed transaction outcome. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [416-r085-first-implementation-handoff.md](../../../docs/implementation/416-r085-first-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-C932BD604F17C5E6B159-R154-01.** MUST check staged invisibility and exact publication frontier under approved fixture

**TEST-C932BD604F17C5E6B159-R154-01 (NotRun; verifies REQ-C932BD604F17C5E6B159-R154-01).** Writer stages row x=1, outside reader pinned prior cut sees absent; pre-switch cancel leaves original frontier unchanged. (NotRun).

**REQ-C932BD604F17C5E6B159-R154-02.** MUST verify original-identity resolution after publication instead of simulating new commit

**TEST-C932BD604F17C5E6B159-R154-02 (NotRun; verifies REQ-C932BD604F17C5E6B159-R154-02).** Post-switch reply lost at c2; retry same op returns original CommittedVolatile in G1-V, no extra frontier advancement; changed digest conflicts. (NotRun).

### Applicability and remaining decisions

Required scoped G1-V transaction. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

Replace the G1-V interpretation of REQ-C932BD604F17C5E6B159-R154-02 and its paired legacy fixture TEST-C932BD604F17C5E6B159-R154-02: no original-key resolve or durable lookup exists. Under controlled in-process schedule, pause original commit after exact root switch before delivery, inject a later cancellation, allow same live invocation to deliver already known CommittedVolatile once. Verify new reader sees installed stamp and consumed writer cannot issue another commit. If original invocation is lost irretrievably or process destroyed, test cannot reconstruct terminal status from identity; mark observation incomplete or prove fresh independent genesis after explicit new open. Retired durable dedupe/digest-mismatch assertions only belong to separately qualified D1C/later profile and are not selected G1-V release cells. Keep historic IDs traceable, never run them with old retry expectation against this profile.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [fault_injection.contract.md](fault_injection.contract.md).

**REQ-C932BD604F17C5E6B159-R158-01.** G1-V transaction harness MUST prove one known volatile result on original live invocation, never use retry key or fresh mutation as outcome recovery.

**TEST-C932BD604F17C5E6B159-R158-01 (NotRun; verifies REQ-C932BD604F17C5E6B159-R158-01).** NotRun — Stage x=1; pause original publication response after frontier c2 installed; cancel afterward and resume same invocation. Observe CommittedVolatile(c2), one switch and no WAL/lookup call. Reuse consumed writer token refuses; separate destroyed instance fresh open starts at genesis and old token denies.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-C932BD604F17C5E6B159-R161-01.** Transaction harness MUST verify that proved reservation alone advances no logical frontier and that repeated original-key exposure cannot issue a second ID or fabricate terminal abort.

**TEST-C932BD604F17C5E6B159-R161-01 (NotRun; verifies REQ-C932BD604F17C5E6B159-R161-01).** NotRun: Under an injected owner, confirm ID 2 reservation with no terminal frame, lose reply, and repeat the same key: no second allocation, no fabricated terminal result, unchanged data frontier.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. For the conditional protected strong-ID fixture, compare a known accepted allocation witness with actual authorized original-scope disposition and independent expected high-water. Revoked current scope or absent terminal prevents new disclosure/effects without erasing prior burn; a later current-authorized original-key result remains separate. Keep physical, authenticated, allocation and logical outcome fields independent. No fixture issues a key/grant or determines real commit.

Controlling design references: [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md).

**REQ-C932BD604F17C5E6B159-R163-01.** MUST retain independently expected burned allocation evidence even when logical terminal is absent or current scope no longer admits a new effect.

**TEST-C932BD604F17C5E6B159-R163-01 (NotRun; verifies REQ-C932BD604F17C5E6B159-R163-01).** Proposed NotRun: abstract reservation accepted, no terminal observation, subsequent policy scope unavailable; preserve expected burned ID reference in private evidence and expose no terminal success or substitute identity.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
