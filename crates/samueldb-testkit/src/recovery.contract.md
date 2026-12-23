---
document_id: "SDB-DOC-94DF7FEE5F6389EF6137"
title: "Rust contract: crates/samueldb-testkit/src/recovery.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/recovery.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/recovery.contract.md"
implementation_path: "crates/samueldb-testkit/src/recovery.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-94DF7FEE5F6389EF6137-813FFB0E44","REQ-94DF7FEE5F6389EF6137-6D2BA34116","REQ-94DF7FEE5F6389EF6137-R154-01","REQ-94DF7FEE5F6389EF6137-R154-02","REQ-94DF7FEE5F6389EF6137-R161-01","REQ-94DF7FEE5F6389EF6137-R163-01","REQ-94DF7FEE5F6389EF6137-R238-01"]
test_ids: ["TEST-94DF7FEE5F6389EF6137-A2E94225D0","TEST-94DF7FEE5F6389EF6137-FEAEA5B23F","TEST-94DF7FEE5F6389EF6137-3C46EDE415","TEST-94DF7FEE5F6389EF6137-R154-01","TEST-94DF7FEE5F6389EF6137-R154-02","TEST-94DF7FEE5F6389EF6137-R161-01","TEST-94DF7FEE5F6389EF6137-R163-01","TEST-94DF7FEE5F6389EF6137-R238-01"]
referenced_requirement_ids: ["F56","F82"]
prior_document_sha256: "46b67e88984961dea1def7d290f8903014a52fc79e7b0b342751f78c9dfdb253"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1fc762bb06d83218797bfc812262d3bfb4e81646b25a7844f4563193a9a8550c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-94DF7FEE5F6389EF6137-813FFB0E44","REQ-94DF7FEE5F6389EF6137-6D2BA34116"],"dependency":["TEST-94DF7FEE5F6389EF6137-3C46EDE415"],"verification":["TEST-94DF7FEE5F6389EF6137-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-94DF7FEE5F6389EF6137-R154-01","test":"TEST-94DF7FEE5F6389EF6137-R154-01","status":"NotRun"},{"requirement":"REQ-94DF7FEE5F6389EF6137-R154-02","test":"TEST-94DF7FEE5F6389EF6137-R154-02","status":"NotRun"},{"requirement":"REQ-94DF7FEE5F6389EF6137-R161-01","test":"TEST-94DF7FEE5F6389EF6137-R161-01","status":"NotRun"},{"requirement":"REQ-94DF7FEE5F6389EF6137-R163-01","test":"TEST-94DF7FEE5F6389EF6137-R163-01","status":"NotRun"},{"requirement":"REQ-94DF7FEE5F6389EF6137-R238-01","test":"TEST-94DF7FEE5F6389EF6137-R238-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/recovery.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/recovery.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified manifest, retained pins and ordered verified data/evidence → bounded recovery or repair step

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use only qualified redundant history; quarantine ambiguity; never reclaim live pins or invent a commit

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Quarantined or Unsupported; no speculative fallback

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject required-prefix gap and confirm refusal; safe pin remains protected
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Snapshot expected terminal receipts and logical state from an independent fixture ledger before each crash. Restart through ordinary qualified recovery and classify known abort, known commit or unresolved by evidence. Opening successfully with an empty store cannot satisfy replay or durability parity.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Create independent phase snapshots with D1C B prepared, terminal barrier and post-response images; discard all process state before replay. Event ledger binds admitted operation identity, old frontier and expected decision from fixture, not recovery logs. Remove one required member after known success; expected ordinary-ready=false and zero reclaim. Emit per-cut reachability, exact disposition and retained evidence verdict.

## Paired interface R089 · V11

[Integration rule V11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#v11) · [Counterpart](../../../tests/integration/backup_restore.contract.md).

V11 structural half paired with tests/integration/backup_restore: build the independently reviewed named cut C over items k=8, catalog epoch 1 and authorized retained abort outcome F. Snapshot C bytes and recovery metadata while later writable source moves to k=9. Create one exact archive clone and one lacking required F coverage; treat same positive row verification but different exact completion. Emit separate row, catalog and outcome checks.

## Implementation acceptance R095-TESTS-03

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B03 setup: independent ledger marks original D1C B commit at position 2 and qualified selected root references required WAL. Remove one required coverage artifact after known success on isolated clone, then reopen with prior process state discarded. Refuse ordinary Ready, preserve exact input image/no speculative repair, and record missing evidence vs known terminal; complete clone recovers B once without a new operation ID.

## End-to-end schedule R098-V02-1

[Implementation schedule V02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v02) · [Step 2](../../../tests/fault/process_crash.contract.md#end-to-end-schedule-r098-v02-2) · [Step 3](../../../tests/integration/crash_recovery.contract.md#end-to-end-schedule-r098-v02-3). Documentary acceptance only; not executed.

V02 fixture/setup: freeze D1C vectors V1 mode-2 metadata and B exact request/effect, independently log expected B position 2 and original scoped retry identity. Create separate immutable images for complete terminal before known barrier, after proven barrier before reply, and known successful authority with required member absent. Evidence ledger is an external synthetic oracle, not recovery's output.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V02-1 check exact fixture-image fingerprints and real test-target/provider identity against independently entered D1C B request/position 2 expected ledger. Stage precise before/after barrier and known-success-with-missing-member images as distinct, including intentional retained original artifact. Missing signed-off cut or same-profile replay hook is Incomplete, not recovered proof from readable bytes.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Keep this target dormant until samueldb-recovery/src/validation.rs and samueldb-recovery/src/replay.rs can admit a verified D1C input under its separately qualified owner. Freeze independent expected cut/terminal/custody fixture before spool and restart sequence. tests/integration/crash_recovery consumes boundary traces, not a second replay authority. Missing original cut, fixture member or recovery observer blocks signoff and must not weaken G1-V's no-recovery promise.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R098-V02-1: reachable known-success but missing-member clone must refuse Ready; readiness or altered input is Fail when arrived at exact cut. Uncertain original cut proof or unmatched barrier observer leaves Incomplete, not failed physical media. Keep independently authorized cloned image digests read-only; rerun from a new matching isolated clone rather than altering the captured original.

## Master clause reconciliation R119 M42-004

[Pinned master clause M42-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2843-L2843) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m42-004). Reviewed-partial; design only, runtime NotRun.

Durability fixture owner compares D1C acknowledged proof of frame ending exactly at barrier prefix with a second complete readable frame past that prefix under same member/fence. Only covered terminal can be independently resolved as proven durable; copied bytes or later discovery alone are not the original acknowledgement. Record attempted, persisted and visible states independently, and refuse unresolved prefix rather than recategorizing as known abort.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later D1C recovery harness needs independently admitted expected current cut and original receipt inventory plus exact qualified provider and reached phases. Recovery authority owns Ready, testkit only observes. If custody, barrier/required history or target proof missing, retain isolated images and deny ordinary readiness. Requalify with unchanged independently authenticated fixture or fresh exact tuple after provider/format changes, never salvage pass by editing captured image.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Synthetic recovery runner can supply independent read-only clone and approved target profile to samueldb-recovery/src/validation.rs and samueldb-recovery/src/replay.rs, but may not assign winning root or declare an unmatched terminal. Missing authoritative expected cut or custody witness leaves fixture Incomplete and ordinary scope unavailable. Keep original evidence immutable rather than testing by live repair or namespace mutation.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK17 later D1C packet only: freeze approved Mode-2 input and independent original position-2 B receipt expectation after qualified terminal, cut before reply and clone process-loss image. Record original owner/fence, exact winning/member proof and no auto Apply. Missing known authority keeps outcome unknown or blocks ready; do not label content readability as confirmed barrier. G1-V has no compatible recovery analogue. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-testkit/src/recovery.rs | Review section |
| Serialization | L83: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/recovery.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-94DF7FEE5F6389EF6137-813FFB0E44 | 12 | requirement_group |
| REQ-94DF7FEE5F6389EF6137-6D2BA34116 | 17 | requirement_group |
| TEST-94DF7FEE5F6389EF6137-A2E94225D0 | 22 | evidence_group |
| TEST-94DF7FEE5F6389EF6137-FEAEA5B23F | 55 | evidence_group |
| TEST-94DF7FEE5F6389EF6137-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: Create independent phase snapshots with D1C B prepared, terminal barrier and post-response images; discard all process state before replay. Event ledger binds admitted operation identity, old frontier and expected decision from fixture, not recovery logs. Remove one required member after known success; expected ordinary-ready=false and zero reclaim. Emit per-cut reachability, exact disposition and retained evidence verdict. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use only qualified redundant history; quarantine ambiguity; never reclaim live pins or invent a commit; existing IDs REQ-94DF7FEE5F6389EF6137-813FFB0E44, REQ-94DF7FEE5F6389EF6137-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Synthetic recovery runner can supply independent read-only clone and approved target profile to samueldb-recovery/src/validation.rs and samueldb-recovery/src/replay.rs, but may not assign winning root or declare an unmatched terminal. Missing authoritative expected cut or custody witness leaves fixture Incomplete and ordinary scope unavailable. Keep original evidence immutable rather than testing by live repair or namespace mutation.; existing IDs TEST-94DF7FEE5F6389EF6137-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: R098-V02-1: reachable known-success but missing-member clone must refuse Ready; readiness or altered input is Fail when arrived at exact cut. Uncertain original cut proof or unmatched barrier observer leaves Incomplete, not failed physical media. Keep independently authorized cloned image digests read-only; rerun from a new matching isolated clone rather than altering the captured original. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R131; L96: VPK17 later D1C packet only: freeze approved Mode-2 input and independent original position-2 B receipt expectation after qualified terminal, cut before reply and clone process-loss image. Record original owner/fence, exact winning/member proof and no auto Apply. Missing known authority keeps outcome unknown or blocks ready; do not label content readability as confirmed barrier. G1-V has no compatible recovery analogue. NotRun.; existing IDs TEST-94DF7FEE5F6389EF6137-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-94DF7FEE5F6389EF6137-813FFB0E44, REQ-94DF7FEE5F6389EF6137-6D2BA34116 and existing verification identifiers TEST-94DF7FEE5F6389EF6137-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified clone, independent expected committed cut/receipt inventory → recovery test observation. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [416-r085-first-implementation-handoff.md](../../../docs/implementation/416-r085-first-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../../docs/implementation/420-r089-paired-interface-consistency-review.md).

### Normative behaviour and paired acceptance

**REQ-94DF7FEE5F6389EF6137-R154-01.** MUST require reached phases, provider/barrier and independent expected inventory before classifying recovery

**TEST-94DF7FEE5F6389EF6137-R154-01 (NotRun; verifies REQ-94DF7FEE5F6389EF6137-R154-01).** Lost acknowledged receipt c4 in restored clone c3 yields failure; absent recovery-phase trace yields incomplete, not success. (NotRun).

**REQ-94DF7FEE5F6389EF6137-R154-02.** MUST preserve uncertain outcomes and live pin protections without assigning winning root

**TEST-94DF7FEE5F6389EF6137-R154-02 (NotRun; verifies REQ-94DF7FEE5F6389EF6137-R154-02).** Inject required-prefix gap with surviving reader pin; owner quarantines/refuses, test confirms no invented commit or reclaimed live object. (NotRun).

### Applicability and remaining decisions

Later D1C recovery fixture. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-94DF7FEE5F6389EF6137-R161-01.** Recovery harness MUST compare exact object/operation allocation history and coverage before declaring a candidate recovered, even if live rows and logical frontier match; only injected owner ports supply observations.

**TEST-94DF7FEE5F6389EF6137-R161-01 (NotRun; verifies REQ-94DF7FEE5F6389EF6137-R161-01).** NotRun: Check two position-zero fixtures with equal row state but one missing its reserve-only allocation entry. Correct fixture can qualify under mock assumptions; incomplete fixture cannot qualify.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. A future selected recovery fixture compares actual authorized protected owner recovery result with separately expected source authority/custody, exact allocation prefix/H, terminal set and logical cut. Missing authenticated reserve evidence, stale authority or unknown terminal must remain unavailable; known burn persists even if no logical row exists. Independent result not inferred from same candidate parser. No real recovery or provider action performed.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-94DF7FEE5F6389EF6137-R163-01.** MUST require independent authenticated allocation coverage and current scope before qualifying protected recovery.

**TEST-94DF7FEE5F6389EF6137-R163-01 (NotRun; verifies REQ-94DF7FEE5F6389EF6137-R163-01).** Proposed NotRun: fixture contains expected reserve-only witness absent from reported restored prefix, while rows and terminal set match; recovery result fails exact qualification, no new writer/ID result.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 238 — Proposed private D1C verification fixture (pending grouped approval)

Independent expected scope and exact allocation inventory audit for private mode3 fixture, not recovery engine. Check H-1 contiguous allocation IDs, unique original key+tenant+client+window and tx, exact reservation and terminal positions under required physical coverage, unique terminal locations/positions, committed count equals epoch. Compare expected cut, complete exact logical fixture bytes and ordered allocation entries including key and digest. Missing evidence -> Incomplete, mismatched cut/coverage -> Wrong, ordinary ready or reclaim -> Wrong, exact match only MatchedCandidate (no public authority). Work charged for all rows/key bytes and pair uniqueness checks; no allocation. Equal logical bytes cannot hide missing reserve-only evidence. Selected d1c-recovery-fixture remains pending grouped owner approval.

**REQ-94DF7FEE5F6389EF6137-R238-01.** Preserve the exact scoped independent fixture and withheld public authority; no approval follows from tested draft.

**TEST-94DF7FEE5F6389EF6137-R238-01 (NotRun contractual register; verifies REQ-94DF7FEE5F6389EF6137-R238-01).** Reproduce the named selected actual owner/private observations and independent negative cases; separately record local draft tests. No production or hosted readiness follows.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
