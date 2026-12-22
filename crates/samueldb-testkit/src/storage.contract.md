---
document_id: "SDB-DOC-910EC33095BA0E3E8626"
title: "Rust contract: crates/samueldb-testkit/src/storage.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/storage.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/storage.contract.md"
implementation_path: "crates/samueldb-testkit/src/storage.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-910EC33095BA0E3E8626-813FFB0E44","REQ-910EC33095BA0E3E8626-6D2BA34116","REQ-910EC33095BA0E3E8626-R154-01","REQ-910EC33095BA0E3E8626-R154-02","REQ-910EC33095BA0E3E8626-R161-01","REQ-910EC33095BA0E3E8626-R163-01"]
test_ids: ["TEST-910EC33095BA0E3E8626-A2E94225D0","TEST-910EC33095BA0E3E8626-054E306228","TEST-910EC33095BA0E3E8626-FCECD3959D","TEST-910EC33095BA0E3E8626-R154-01","TEST-910EC33095BA0E3E8626-R154-02","TEST-910EC33095BA0E3E8626-R161-01","TEST-910EC33095BA0E3E8626-R163-01"]
referenced_requirement_ids: ["F56","F82","P099"]
prior_document_sha256: "6317773b7a236ad8cd8d55aaa1d1a6ff0556e47ba1aef71b4d7001d8572f4342"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c5b9ea1710c4069a7cfda3b4badfeec8a575c208bbedcc4a7d7cc49e7f0dcfd3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-910EC33095BA0E3E8626-813FFB0E44","REQ-910EC33095BA0E3E8626-6D2BA34116"],"dependency":["TEST-910EC33095BA0E3E8626-FCECD3959D"],"verification":["TEST-910EC33095BA0E3E8626-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-910EC33095BA0E3E8626-R154-01","test":"TEST-910EC33095BA0E3E8626-R154-01","status":"NotRun"},{"requirement":"REQ-910EC33095BA0E3E8626-R154-02","test":"TEST-910EC33095BA0E3E8626-R154-02","status":"NotRun"},{"requirement":"REQ-910EC33095BA0E3E8626-R161-01","test":"TEST-910EC33095BA0E3E8626-R161-01","status":"NotRun"},{"requirement":"REQ-910EC33095BA0E3E8626-R163-01","test":"TEST-910EC33095BA0E3E8626-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/storage.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/storage.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified object refs and verified expected generation → bounded storage plan/manifest/operation result

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify durable referenced bytes and authorization before publish; release old only when pins allow

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt or UnknownOutcome on verification/barrier failure

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash before authority swap retains old root; verified published root can reopen
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Test staged crash and stale expected-root compare against independent expected roots, retaining old pin at controlled cut. Validate exact content and reclamation eligibility separately from file existence. A valid stale root cannot rescue a corrupt required active object without the permitted recovery authority.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M51-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m51-001), [M51-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m51-002).

Keep fixture corpus by producer storage/profile revision and compare old reader, new reader and a declared migrator independently using exact canonical value and ordering witnesses. A new reader that retains visible decimal text but loses stored scale fails equivalence even if it accepts all bytes.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Implement synthetic provider evidence as object+generation-scoped file content, namespace reachability and verified barriers, each independently controllable. Simulate bytes readable after file sync but before required parent barrier and verify incomplete publication, not all-durable. Emit distinct file/namespace/authority events and site labels; provider simulation can never certify a physical host.

## Paired interface R089 · V03

[Integration rule V03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#v03) · [Counterpart](../../../tests/fault/process_crash.contract.md).

V03 provider half paired with tests/fault/process_crash: initialize independently mapped D1C current manifest G7 and staged next WAL object W8. Make W8 bytes/file barrier valid but postpone namespace parent barrier, then resolve required authority per restart clone. Fixture independently tracks data, parent reachability and effective manifest proof. Emit separate barriers and exact named authority event; do not let a synthetic file handle imply durable namespace publication.

## Implementation acceptance R095-TESTS-04

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B04 setup: synthetic new WAL file bytes receive file barrier, then installer stalls before parent-reachability barrier. Witness recorded readable body but no globally verified namespace and zero ordinary append acknowledgement. Resume matching authorized positive barrier or discard losing candidate under exact identity; do not infer safe deletion from readable old slot. Report file barrier and parent barrier separately, no host qualification.

## End-to-end schedule R099-V02-2

[Implementation schedule V02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v02) · [Step 1](../../../tests/compatibility/protected_bootstrap_metadata.contract.md#end-to-end-schedule-r099-v02-1) · [Step 3](../../../tests/fault/storage_failure.contract.md#end-to-end-schedule-r099-v02-3). Documentary acceptance only; not executed.

V02 fault hook: provider exposes authorized selected manifest G5 but withholds reachable required object after simulated parent barrier discrepancy, while G4 is structurally complete. Separate file bytes, barriers, slot proof and member existence in the model, and preserve both fixture images without reclaiming old authority dependencies. Positive clone restores exact proof and reachable candidate material.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R099-V02-2 sign-off logs exact qualified synthetic backend/target and independent phase ledger for G5’s file bytes, file barrier, parent reachability and authority witness. Readable G4 and candidate message ordering cannot cover a missing required G5 member; preserved image must show no hidden cleanup. Missing observed parent/authority/member hook makes Incomplete, not an inference that a real storage provider passed.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Compile owner port fixture against samueldb-storage-memory/src/engine.rs for G1-V and use separate synthetic durable provider semantics for tests relying on samueldb-wal/src/flush.rs. Sequence fixture setup, named barrier event, then authorized reopen; tests/fault/process_crash consumes the event witness independently of readable bytes. Absent qualified synthetic barrier observation blocks the D1C fault target, never the volatile storage target or vice versa.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R099-V02-2: G5 root proof with missing required member must remain unavailable even though G4 is locally present. Reached simulator reporting qualified reachability or permission to append from readable bytes alone is Fail; missing barrier/member event versus intentionally withheld witness distinguishes Incomplete from the controlled refusal. Retain immutable synthetic images, rerun fresh clone with same barrier model and verified ownership.

## Master clause reconciliation R119 M41-006

[Pinned master clause M41-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2828-L2828) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m41-006). Reviewed-partial; design only, runtime NotRun.

For the later qualified native B-tree profile (not D1C), build independent pinned split root at typed key m, authenticated child locator/level and expected [lo,m) coverage. Negative page with key m in the left interval or wrong child locator must not yield a successful empty/partial range, even if physically readable and structurally framed. Testkit records parser/ancestry verdicts separately, never claims a real hardware repair.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Required only for the approved G1-V memory-provider fixture and exact in-process root/pin evidence; its separately modelled synthetic durable barriers are outside first build. Missing installed memory target, accounted pins or coherent publication trace blocks scoped storage sign-off. Do not use mock D1C barriers as an alternative or claim host crash durability from storage-provider vocabulary.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

The provider harness may observe owned phase traces from samueldb-storage-memory/src/store.rs and separately qualified samueldb-wal/src/flush.rs, never decide a root or forge an acknowledged barrier. In a synthetic readable-bytes/before-barrier case, verify no terminal durable receipt and no scope promotion. Scope test-only observation adapters by fixture target; missed phase is Incomplete, not new intended provider semantics.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK07 retained-generation packet: one exact root P is held by parent and two scoped child scans during successor publication. Close parent then one child; P remains held until last child drains and independent pins released. Capture owner/retained charge ledger and final single refund, maintaining no unexpected file/namespace provider calls in G1-V. Missing independent child-stop witness marks Incomplete. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-015

**Scale retention.**

- **Input and exact expected result:** G1-V retain two immutable roots containing Decimal(1,E) for E=10^45 and successor Decimal(2,E), exact values differ by coefficient while representation exponent remains compact. Independent fixture ties memory accounting to actual owned buffers/limbs and retained root, never allocate decimal expansion to estimate retention.
- **Scope, failure and reviewer evidence:** Observe charge non-release while old child pin live and refund after actual drain. If provider/harness absent mark NotRun, not estimate as measured bytes. Retain exact provider identity, exponent payload shape and owned-grant/alloc observation, with no claim of durable storage or wall-clock cost. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/storage.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-910EC33095BA0E3E8626-813FFB0E44 | 12 | requirement_group |
| REQ-910EC33095BA0E3E8626-6D2BA34116 | 17 | requirement_group |
| TEST-910EC33095BA0E3E8626-A2E94225D0 | 22 | evidence_group |
| TEST-910EC33095BA0E3E8626-054E306228 | 61 | evidence_group |
| TEST-910EC33095BA0E3E8626-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: Implement synthetic provider evidence as object+generation-scoped file content, namespace reachability and verified barriers, each independently controllable. Simulate bytes readable after file sync but before required parent barrier and verify incomplete publication, not all-durable. Emit distinct file/namespace/authority events and site labels; provider simulation can never certify a physical host. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify durable referenced bytes and authorization before publish; release old only when pins allow; existing IDs REQ-910EC33095BA0E3E8626-813FFB0E44, REQ-910EC33095BA0E3E8626-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R126; L96: The provider harness may observe owned phase traces from samueldb-storage-memory/src/store.rs and separately qualified samueldb-wal/src/flush.rs, never decide a root or forge an acknowledged barrier. In a synthetic readable-bytes/before-barrier case, verify no terminal durable receipt and no scope promotion. Scope test-only observation adapters by fixture target; missed phase is Incomplete, not new intended provider semantics.; existing IDs TEST-910EC33095BA0E3E8626-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: R099-V02-2: G5 root proof with missing required member must remain unavailable even though G4 is locally present. Reached simulator reporting qualified reachability or permission to append from readable bytes alone is Fail; missing barrier/member event versus intentionally withheld witness distinguishes Incomplete from the controlled refusal. Retain immutable synthetic images, rerun fresh clone with same barrier model and verified ownership. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R131; L102: VPK07 retained-generation packet: one exact root P is held by parent and two scoped child scans during successor publication. Close parent then one child; P remains held until last child drains and independent pins released. Capture owner/retained charge ledger and final single refund, maintaining no unexpected file/namespace provider calls in G1-V. Missing independent child-stop witness marks Incomplete. NotRun.; existing IDs TEST-910EC33095BA0E3E8626-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-910EC33095BA0E3E8626-813FFB0E44, REQ-910EC33095BA0E3E8626-6D2BA34116 and existing verification identifiers TEST-910EC33095BA0E3E8626-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected memory/durable fixture profile and independent expected root/pins → owner observation. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [416-r085-first-implementation-handoff.md](../../../docs/implementation/416-r085-first-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-910EC33095BA0E3E8626-R154-01.** MUST verify memory profile coherent root/pin publication separately from persistent durability

**TEST-910EC33095BA0E3E8626-R154-01 (NotRun; verifies REQ-910EC33095BA0E3E8626-R154-01).** Before switch root r1 pinned, writer proposes r2; pre-switch failure sees r1, post-switch sees r2, reader retains r1 until release. (NotRun).

**REQ-910EC33095BA0E3E8626-R154-02.** MUST not claim barrier or durability from readable staged bytes

**TEST-910EC33095BA0E3E8626-R154-02 (NotRun; verifies REQ-910EC33095BA0E3E8626-R154-02).** Later durable fixture reads candidate bytes before required barrier; no durable outcome asserted, inject lost response and resolve owner attempt or report incomplete. (NotRun).

### Applicability and remaining decisions

G1-V memory fixture; durable separate qualification. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-910EC33095BA0E3E8626-R161-01.** Mode3 storage test harness MUST use generic injected owner interfaces without a storage-memory direct dependency; distinguish simulation, actual running-provider and physical evidence.

**TEST-910EC33095BA0E3E8626-R161-01 (NotRun; verifies REQ-910EC33095BA0E3E8626-R161-01).** NotRun: Build a scoped injected synthetic fixture without a memory provider link, then feed a simulated barrier to a physical-evidence request; record NotRun/Blocked rather than pass.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Keep synthetic physical read/range, structural digest, protected owner-authenticated evidence, current authority/custody and actual physical provider result in separate test observation fields. A complete plain mode3 storage fixture does not qualify protected strong-ID. Missing necessary independent evidence is Incomplete or Blocked; no synthetic test grants a real provider or custody role.

Controlling design references: [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [media_profile.contract.md](../../samueldb-storage-api/src/media_profile.contract.md).

**REQ-910EC33095BA0E3E8626-R163-01.** MUST reject qualification from structural/physical evidence without current matching protected authority and authenticated allocation coverage.

**TEST-910EC33095BA0E3E8626-R163-01 (NotRun; verifies REQ-910EC33095BA0E3E8626-R163-01).** Proposed NotRun: exact byte-count and structural hash observation with absent authenticated required-range witness; expected outcome remains incomplete.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
