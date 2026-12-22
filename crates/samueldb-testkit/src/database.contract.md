---
document_id: "SDB-DOC-681497F1DA3F1B554C1C"
title: "Rust contract: crates/samueldb-testkit/src/database.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 172
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/database.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/database.contract.md"
implementation_path: "crates/samueldb-testkit/src/database.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-681497F1DA3F1B554C1C-813FFB0E44","REQ-681497F1DA3F1B554C1C-6D2BA34116","REQ-681497F1DA3F1B554C1C-R154-01","REQ-681497F1DA3F1B554C1C-R154-02","REQ-681497F1DA3F1B554C1C-R159-01","REQ-681497F1DA3F1B554C1C-R163-01","REQ-681497F1DA3F1B554C1C-R164-01","REQ-681497F1DA3F1B554C1C-R168-01","REQ-681497F1DA3F1B554C1C-R169-01","REQ-681497F1DA3F1B554C1C-R171-01","REQ-681497F1DA3F1B554C1C-R172-01"]
test_ids: ["TEST-681497F1DA3F1B554C1C-A2E94225D0","TEST-681497F1DA3F1B554C1C-1559B87472","TEST-681497F1DA3F1B554C1C-FCECD3959D","TEST-681497F1DA3F1B554C1C-R154-01","TEST-681497F1DA3F1B554C1C-R154-02","TEST-681497F1DA3F1B554C1C-R159-01","TEST-681497F1DA3F1B554C1C-R163-01","TEST-681497F1DA3F1B554C1C-R164-01","TEST-681497F1DA3F1B554C1C-R168-01","TEST-681497F1DA3F1B554C1C-R169-01","TEST-681497F1DA3F1B554C1C-R171-01","TEST-681497F1DA3F1B554C1C-R172-01"]
referenced_requirement_ids: ["F56","F82","P099"]
prior_document_sha256: "1d2fb2656689520154ec98a1f5bfd3cfec45328ae24e6eb12873228021555f68"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1592406769fc22a63f5201a39cf6f59c66cfb59239bf61bd5cc4c524a7b6ba87"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-681497F1DA3F1B554C1C-813FFB0E44","REQ-681497F1DA3F1B554C1C-6D2BA34116"],"dependency":["TEST-681497F1DA3F1B554C1C-FCECD3959D"],"verification":["TEST-681497F1DA3F1B554C1C-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-681497F1DA3F1B554C1C-R154-01","test":"TEST-681497F1DA3F1B554C1C-R154-01","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R154-02","test":"TEST-681497F1DA3F1B554C1C-R154-02","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R159-01","test":"TEST-681497F1DA3F1B554C1C-R159-01","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R163-01","test":"TEST-681497F1DA3F1B554C1C-R163-01","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R164-01","test":"TEST-681497F1DA3F1B554C1C-R164-01","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R168-01","test":"TEST-681497F1DA3F1B554C1C-R168-01","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R169-01","test":"TEST-681497F1DA3F1B554C1C-R169-01","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R171-01","test":"TEST-681497F1DA3F1B554C1C-R171-01","status":"NotRun"},{"requirement":"REQ-681497F1DA3F1B554C1C-R172-01","test":"TEST-681497F1DA3F1B554C1C-R172-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/database.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/database.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved configuration, provider registry and authority evidence → composed ready façade/entry point

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or not ready until recovery qualifies; no business decisions in launcher

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupted readiness never accepts writes early
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Build isolated databases only under the requested named profile and private temporary resources. Report requested vs effective independently and fail the case if required qualification is missing. A test expecting durable recovery cannot pass using a fresh volatile fallback.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-004](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-004), [M53-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-005), [M53-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-011).

Run one relational plus structured document case through a neutral consumer fixture; after updating both, query the retained authorized cut and compare exact pre-update forms without altering current rows. If the profile cannot provide that cut, assert typed refusal rather than use the fixture's initial state as an engine substitute.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Bind delivery observers before creating fixture instance I1. Admit LV2/3, drain and explicitly create I2. Probe I1's old read token from I2 and require refusal before registry lookup or new pin; I2 must be empty with frontier 0. Emit paired profile/instance proof, scoped handle counts and zero persistent provider activity for G1-V.

## Paired interface R089 · V01

[Integration rule V01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#v01) · [Counterpart](../../../examples/embedded/src/main.contract.md).

V01 setup half paired with examples/embedded/src/main: construct independent fixture stores I and J with identical label local, ordered admissions and distinct opaque identities. Gate exactly after I commits K=7 at frontier 1 and before J queries. Independent oracle is a fixed identity→cut map, not database display labels. Emit creation identities (synthetic IDs only), observation order, and effect/pin counters. Wrong-gate arrival is Incomplete; does not imply authority through an instance label.

## Implementation acceptance R095-TESTS-02

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B02 setup: volatile instance I opens at root 0; create items and publish root 1 while reader R0 is pinned. Cut after stale caller handle lookup but before opening new reader; R0 cannot bind name in root 0, independent R1 can bind empty items at root 1. No WAL or receipts. Close both pins separately and emit root/epoch, bind category and exact release count.

## End-to-end schedule R098-V01-1

[Implementation schedule V01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v01) · [Step 2](../../../crates/samueldb-testkit/src/fault_injection.contract.md#end-to-end-schedule-r098-v01-2) · [Step 3](../../../tests/integration/isolation.contract.md#end-to-end-schedule-r098-v01-3). Documentary acceptance only; not executed.

V01 fixture/setup: create two independent G1-V instances I and J with identical display labels and each at frontier 0. In I create typed items at frontier 1 and pin reader R before write; J remains empty throughout. Pin expected exact tuple I frontier 2=(9007199254740993, Decimal 12.3) only after I publishes. Tag synthetic instance ownership and no-network/no-WAL provider sentinels before running any gate.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V01-1 retain exact first-build G1-V target, isolated synthetic I/J identities and independent expectations for genesis, (1,1) catalog create and (2,1) typed insertion. J cannot acquire an I-scoped reader and remains at genesis; before-switch cancellation cannot expose I's tentative tuple. Missing pin or provider-call sentinel makes Incomplete, not proof of isolated admission.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

After samueldb-core/src/database_builder.rs yields inert explicit G1-V intent, wire owner samueldb-core/src/database.rs to qualified in-memory ports and synthetic scope/budget fixture. Hold lifecycle observation separately from host setup, then publish I and J test handles. Integration/isolation consumes these fixtures, not the builder as activation authority; absent volatile owner/provider or disposition instrumentation blocks lifecycle evidence rather than enabling another profile.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R098-V01-1: expected wrong-instance handle refusal leaves J at genesis; reached cross-instance pin or eager readiness under a dormant configured provider is Fail, not Unsupported. Missing acquired I/J identity or independent lifecycle sentinel is Incomplete. Keep immutable fixture digests and scoped observed handle counters, then rerun using freshly constructed isolated I/J rather than reusing a suspect instance.

## Master clause reconciliation R120 M41-002

[Pinned master clause M41-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2824-L2824) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m41-002). Reviewed-partial; design only, runtime NotRun.

Provide a basic storage read/write fixture using typed G1-V operations: create items, pin reader, put K=7, then delete at its qualified expectation. Compare fresh read at each complete root and old read under original cut; staged write-only observation is not a public read or authoritative persistence. Evidence owner checks independent expected frontier/catalog epoch and zero durable provider effects; later durable testing must use a separately admitted provider.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required for G1-V typed embedded/lifecycle observation, with isolated I/J fixture identities, current grant and no network, file/WAL or durable-receipt sentinel. Any absent provider-interaction, handle lifetime or initial-cut observation blocks profile signoff rather than allowing simulated results to count. Unwired harness does not change product capability negotiation or open another profile implicitly.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Approved fixture uses explicit public local admission from samueldb-core/src/database.rs and counted snapshots through samueldb-storage-memory/src/snapshot.rs. Test-only observation can compare fixture roots and provider sentinels but cannot construct raw scopes, bypass writer slot or inspect another instance. Missing admitted G1-V or required observer leaves Unsupported/Incomplete as appropriate rather than starting another provider.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK04 owner identity packet: synthetic profiles I and J share display name main but independent admission IDs; only I gains relation at frontier 1 and row at 2. Probe I-owned handle in J; expected refusal and no J pin/advance. Preserve sanitized fixture IDs, exact grants, old/new typed cut observations and zero file/listener/WAL counters; no ambient provider selection is allowed. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/database.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-681497F1DA3F1B554C1C-813FFB0E44 | 12 | requirement_group |
| REQ-681497F1DA3F1B554C1C-6D2BA34116 | 17 | requirement_group |
| TEST-681497F1DA3F1B554C1C-A2E94225D0 | 22 | evidence_group |
| TEST-681497F1DA3F1B554C1C-1559B87472 | 61 | evidence_group |
| TEST-681497F1DA3F1B554C1C-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: Bind delivery observers before creating fixture instance I1. Admit LV2/3, drain and explicitly create I2. Probe I1's old read token from I2 and require refusal before registry lookup or new pin; I2 must be empty with frontier 0. Emit paired profile/instance proof, scoped handle counts and zero persistent provider activity for G1-V. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities; existing IDs REQ-681497F1DA3F1B554C1C-813FFB0E44, REQ-681497F1DA3F1B554C1C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: Approved fixture uses explicit public local admission from samueldb-core/src/database.rs and counted snapshots through samueldb-storage-memory/src/snapshot.rs. Test-only observation can compare fixture roots and provider sentinels but cannot construct raw scopes, bypass writer slot or inspect another instance. Missing admitted G1-V or required observer leaves Unsupported/Incomplete as appropriate rather than starting another provider.; existing IDs TEST-681497F1DA3F1B554C1C-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: R098-V01-1: expected wrong-instance handle refusal leaves J at genesis; reached cross-instance pin or eager readiness under a dormant configured provider is Fail, not Unsupported. Missing acquired I/J identity or independent lifecycle sentinel is Incomplete. Keep immutable fixture digests and scoped observed handle counters, then rerun using freshly constructed isolated I/J rather than reusing a suspect instance. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R131; L102: VPK04 owner identity packet: synthetic profiles I and J share display name main but independent admission IDs; only I gains relation at frontier 1 and row at 2. Probe I-owned handle in J; expected refusal and no J pin/advance. Preserve sanitized fixture IDs, exact grants, old/new typed cut observations and zero file/listener/WAL counters; no ambient provider selection is allowed. NotRun.; existing IDs TEST-681497F1DA3F1B554C1C-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-681497F1DA3F1B554C1C-813FFB0E44, REQ-681497F1DA3F1B554C1C-6D2BA34116 and existing verification identifiers TEST-681497F1DA3F1B554C1C-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic provider registry/configuration and owner access evidence → isolated database fixture observations. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

### Normative behaviour and paired acceptance

**REQ-681497F1DA3F1B554C1C-R154-01.** MUST bind distinct fixture identities and current local admission before use

**TEST-681497F1DA3F1B554C1C-R154-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R154-01).** Create fixtures I,J with same logical label; I handle cannot read J or use stale grant. (NotRun).

**REQ-681497F1DA3F1B554C1C-R154-02.** MUST assert readiness and first-build no file/network/durable receipt sentinels independently

**TEST-681497F1DA3F1B554C1C-R154-02 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R154-02).** Pause initialization before ready, issue write; reject/no frontier change; observe zero file/WAL/network operations and no durable receipt. (NotRun).

### Applicability and remaining decisions

Required G1-V embedded lifecycle harness. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Use the existing public owner API only to observe fixture lifecycle. Keep G1-V runs and D1/D1C synthetic durable cases in independent eligible cells; a missing actual D1C graph/provider fixture is Blocked or NotRun.

Controlling design references: [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md) · [59-durable-release-fixture-matrix.md](../../../docs/implementation/59-durable-release-fixture-matrix.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-681497F1DA3F1B554C1C-R159-01.** MUST record requested mode, actual observed mode and cell identity in lifecycle fixture results.

**TEST-681497F1DA3F1B554C1C-R159-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R159-01).** Proposed NotRun: a simulated lifecycle record claims D1C while actual fixture records G1-V; reject qualification and leave volatile evidence intact.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Future eligible fixture observes only actual public authorized owner lifecycle result and independent expected authority/root and allocation proof labels. Distinguish unavailable protected profile, recovered authenticated cut, and ordinary Ready under exact selected provider. No fixture supplies authority, raw secret material or artificial readiness. An isolated read-only inspection is not writable readiness.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [instance.contract.md](../../samueldb-storage-api/src/instance.contract.md).

**REQ-681497F1DA3F1B554C1C-R163-01.** MUST keep protected owner readiness separate from verified structural metadata and fixture records.

**TEST-681497F1DA3F1B554C1C-R163-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R163-01).** Proposed NotRun: synthetic open result reports verified logical rows but missing expected authenticated allocation history; no ordinary Ready, no writable target.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope: proposed G1-V typed native reference-only read qualification, no actual engine evidence. Legacy SQL0/SDL0 and non-reference providers remain separate. No new target, file, dependency, or default feature.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [100-sql0-goldens-and-conformance.md](../../../docs/implementation/100-sql0-goldens-and-conformance.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-681497F1DA3F1B554C1C-R164-01.** MUST identify fixture requested and observed G1-V typed read cell and retain original snapshot lease. An unexpected durable/index/frontend capability cannot qualify the run.

**TEST-681497F1DA3F1B554C1C-R164-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R164-01).** NotRun: Open explicitly volatile test fixture; establish read snapshot, then insert a matching row in a separate writer. Published complete output excludes the new matching row and a checked spy observes no durable or index calls.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Prospective SQL0-Q0 / sql0-q0 only, distinct opt-in adapter over the existing qualified Q0 borrowed read. No change to earlier SQL0 vectors or native Q0 scope, no independent source/transaction/provider authority, activation or runtime result. The harness, if separately selected, accepts sanitized observed SQL0-Q0 host identity, exact previously admitted borrowed ReadTxn descriptor and scoped outline observation; testkit does not create a replacement Read or qualify trust. Compare separately unsupported frontend before dispatch, malformed inert output, authorized matched complete read and final scope refusal. No protected, durable, parser fallback or alternative provider qualification from this fixture.

Controlling design references: [100-sql0-goldens-and-conformance.md](../../../docs/implementation/100-sql0-goldens-and-conformance.md) · [fixtures.contract.md](fixtures.contract.md) · [main.contract.md](../../../examples/embedded/src/main.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-681497F1DA3F1B554C1C-R168-01.** MUST observe actual original read ownership/effect boundaries rather than treating parser output as database success.

**TEST-681497F1DA3F1B554C1C-R168-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R168-01).** Proposed NotRun: same synthetic host scope with unsupported frontend produces zero SQL dispatch; approved variant produces one exact original cut before wrapper releases and host Ends once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Prospective separately opted-in SDL-Q0 only over the existing qualified volatile Q0 borrowed Read. Preserve older SDL-0, SQL0-Q0, native Q0 and all published vectors, authority, graphs and byte formats; no implementation or runtime evidence. Record the exact selected SDL-Q0 requested and observed candidate and sanitized inherited ReadTxn descriptor/cut. Testkit never binds arbitrary relation or creates/replaces a Read, supplies a forgery or emits authority from observed rows. Syntax, unsupported recognized forms and descriptor/argument refusal have no owner Scan; authorized branch uses same Q0 exact completion. Retain distinct owner-disposal and frontend buffer disposition observations.

Controlling design references: [110-sdl-reference-cases.md](../../../docs/implementation/110-sdl-reference-cases.md) · [fixtures.contract.md](fixtures.contract.md) · [main.contract.md](../../../examples/embedded/src/main.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-681497F1DA3F1B554C1C-R169-01.** MUST keep syntax/bind observations separate from actual owner read/transfer and require original pinned scope in each eligible fixture.

**TEST-681497F1DA3F1B554C1C-R169-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R169-01).** Proposed NotRun: fixture pinned to items at S1 parses FROM other SELECT id, assert no second read, no owner Scan, nondisclosing refusal. Eligible items case yields only S1 rows and one original host End after wrapper releases.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed typed G1-V-AGG0 / agg0-global only, one already authorized immutable volatile relation and existing owner read/transfer boundary. No syntax, WHERE, grouping, sort, DISTINCT, index, alternate plan, spill or parallel reduction. Preserve existing Q0, SQL/SDL/join, earlier formats and profile qualification; no new target, runtime enablement or actual qualified fixture. Test harness records exact admitted original instance/Read and sanitized attempted result descriptor/type/ordinal, what actually reached user and which resource owner released it. Do not construct a replacement Read, inject completed math as authoritative source truth or convert missing fixture result to typed empty. Classify profile/refusal before attempt, source/ownership observations and actual final complete output separately.

Controlling design references: [fixtures.contract.md](fixtures.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [main.contract.md](../../../examples/embedded/src/main.contract.md).

**REQ-681497F1DA3F1B554C1C-R171-01.** MUST distinguish actually qualified complete empty input from blocked, unsupported or incomplete fixture state.

**TEST-681497F1DA3F1B554C1C-R171-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R171-01).** Proposed NotRun: compare proven empty owner cut leading to one typed-row result [Null,0,0,Null] against unverified missing last/drain yielding no row; no helper reports fake success.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed local typed GROUP0 / agg0-grouped only; one authorized original immutable G1-V relation and one exact nullable BigInteger grouping key. No SQL/SDL text, WHERE, HAVING, caller ORDER/sort, alternate comparator, parallelism, index, spill, or more than one grouping key. Key ordering is intrinsic output semantics, not an admitted sort operation. Preserve agg0-global, Q0 and other earlier profiles; no new target/format or actual evidence. Observe approved group descriptor, exact original Read scope, requested reducer occurrence order and actual complete transfer or refusal via existing public harness. Never synthesize an empty group count row on absent last/drain. Count successful complete empty transfer separately from successfully issued nonempty result; fixture cannot activate or forge authority.

Controlling design references: [fixtures.contract.md](fixtures.contract.md) · [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [main.contract.md](../../../examples/embedded/src/main.contract.md).

**REQ-681497F1DA3F1B554C1C-R172-01.** MUST distinguish actual authorized complete empty grouping from blocked/unknown evidence and separate global one-row empty behavior.

**TEST-681497F1DA3F1B554C1C-R172-01 (NotRun; verifies REQ-681497F1DA3F1B554C1C-R172-01).** Proposed NotRun: compare approved grouped empty (zero groups with descriptors) to separately approved global empty (one bound result row) and withheld reader completion (no result).

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
