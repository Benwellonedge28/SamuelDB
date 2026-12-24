---
document_id: "SDB-DOC-804E670C120D40CDA797"
title: "Rust contract: crates/samueldb-storage-api/src/media_profile.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 227
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/media_profile.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/media_profile.contract.md"
implementation_path: "crates/samueldb-storage-api/src/media_profile.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-804E670C120D40CDA797-813FFB0E44","REQ-804E670C120D40CDA797-6D2BA34116","REQ-804E670C120D40CDA797-R150-01","REQ-804E670C120D40CDA797-R150-02","REQ-804E670C120D40CDA797-R161-01","REQ-804E670C120D40CDA797-R163-01","REQ-804E670C120D40CDA797-R223-01","REQ-804E670C120D40CDA797-R227-REOPEN-01"]
test_ids: ["TEST-804E670C120D40CDA797-A2E94225D0","TEST-804E670C120D40CDA797-054E306228","TEST-804E670C120D40CDA797-988B5DEC8E","TEST-804E670C120D40CDA797-R150-01","TEST-804E670C120D40CDA797-R150-02","TEST-804E670C120D40CDA797-R161-01","TEST-804E670C120D40CDA797-R163-01","TEST-804E670C120D40CDA797-R223-01","TEST-804E670C120D40CDA797-R227-REOPEN-01"]
referenced_requirement_ids: ["F79","P099"]
prior_document_sha256: "cd747fe29c0665a06cff6fd59aff065da996f437a3a2b876add8fc22791639b9"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "08a6d804c27b04e9f4caa03119a16903b4ecdf9766ffe6191c8db95903de2d40"
paired_requirement_tests: [{"requirement":"REQ-804E670C120D40CDA797-R150-01","test":"TEST-804E670C120D40CDA797-R150-01","status":"NotRun"},{"requirement":"REQ-804E670C120D40CDA797-R150-02","test":"TEST-804E670C120D40CDA797-R150-02","status":"NotRun"},{"requirement":"REQ-804E670C120D40CDA797-R161-01","test":"TEST-804E670C120D40CDA797-R161-01","status":"NotRun"},{"requirement":"REQ-804E670C120D40CDA797-R163-01","test":"TEST-804E670C120D40CDA797-R163-01","status":"NotRun"},{"requirement":"REQ-804E670C120D40CDA797-R223-01","test":"TEST-804E670C120D40CDA797-R223-01","status":"NotRun"},{"requirement":"REQ-804E670C120D40CDA797-R227-REOPEN-01","test":"TEST-804E670C120D40CDA797-R227-REOPEN-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/media_profile.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/media_profile.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Concrete backend, target profile, operation-specific qualified evidence and epoch → scoped media observation/evidence or unavailable.

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify operation-specific host and backend qualification; capability negotiation owns required/optional intersection and ordinary admission.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A rename-capable backend without the required directory barrier supplies no durable publication evidence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Qualify barrier, positioned I/O and identity guarantees independently for the exact backend. Atomic rename isn't evidence of power-loss persistence; file barrier isn't proof of its required directory barrier. Refuse stronger requests rather than downgrade.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-021](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-021), [M12-023](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-023), [M12-024](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-024), [M12-025](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-025).

Classify append-only, immutable, and object-backed storage by separately qualified primitives; successful create/append established under a backend grant proves neither atomic metadata publication nor durable namespace barriers. The optional profile stays disabled unless required primitive semantics and failure behavior qualify together. In particular, an eventually consistent listing cannot substitute for a supported stable read-by-identity operation.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Media qualification returns operation-specific facts for named backend and target. Inspect provider identity, validate required operation evidence independently, and check cross-operation assumptions before admitting the profile; a combined fixture must test the handoff from proved write to required parent barrier. Readback from a warm handle is not a substitute for restart evidence. Failure leaves existing authority untouched and does not admit a weaker volatile profile.

## Paired interface R091 · H01

[Integration rule H01](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h01) · [Counterpart](../../../crates/samueldb-storage-api/src/capability.contract.md).

H01 producer to storage-api/src/capability: supply qualified operation-by-operation evidence bound to concrete backend/instance, media layout, required barrier scope and grant epochs. Evidence distinguishes local file barrier from namespace durability before capability admission; hold any ongoing proof dependencies through handoff. Missing operation evidence is unavailable, not false marketing or successful downgrade. Fixture provider syncs object bytes but lacks a qualified parent barrier, leaving durable publication unproved.

## Implementation acceptance R096-STORAGE-14

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate OPERATION-SET-AFTER-RESTART: fixture provider demonstrates atomic create/rename in-process and reads new name, then restart under storage profile where qualified parent metadata barrier was deliberately withheld. Present file proof and namespace observations separately; readiness claiming durable publication refuses without required combined evidence. Control obtains both proofs under same qualified target. Cancellation drains file/directory handles without classifying a possibly landed publish as nonexistent.

## End-to-end schedule R100-S01-1

[Implementation schedule S01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s01) · [Step 2](../../../crates/samueldb-storage-api/src/capability.contract.md#end-to-end-schedule-r100-s01-2) · [Step 3](../../../crates/samueldb-storage-api/src/engine.contract.md#end-to-end-schedule-r100-s01-3). Documentary acceptance only; not executed.

S01 qualification, phase 1: fixture provider P demonstrates successful positioned write and file sync, then fails measurement of qualified parent metadata barrier after simulated reopen; control independently proves both under same exact backend and mode. Record operation-specific evidence, not installed provider or successful commit. Drain raw qualification handles on stop while retaining scope-tagged proof for admission comparison.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: qualifying provider target records separate file-data and namespace barriers with provider instance/fingerprint and phase. Independent fault removes qualified parent barrier despite successful rename/readback. Any durable-publication eligibility inferred from in-process visibility, cross-instance evidence aggregation or automatic RAM fallback blocks sign-off. Uncertain published attempt retains exact identity; only drained candidate handles are returned.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: provider-owned qualification supplies evidence for each concrete permitted operation, including exact positioned handles and approved file/namespace barriers; this module binds those facts to profile/instance and hands a scoped media evidence set to capability admission. Keep host discovery outside this crate and file proof distinct from namespace proof. Missing whole-operation guarantee blocks mandatory support, never infers durable behavior from readable platform state.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: proved exact file-data sync can satisfy its own requirement but absence of parent metadata barrier blocks durable publication capability. Uncertain barrier after effect keeps original provider/scope for resolver and cannot be recast as safe no-effect cancellation. Drain unneeded temporary handles; retry only matched authorized operation/qualification, never RAM substitute or cross-instance evidence merge.

## Master clause reconciliation R119 M12-029

[Pinned master clause M12-029](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L646-L646) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-029). Reviewed-partial; design only, runtime NotRun.

For an optional tiered provider, qualify each used tier and transfer handoff as a combined behavior, not just independently good read and write capabilities. A lower tier whose cached reads pass but cannot satisfy required identity, placement or restart durability never becomes eligible to replace source. Measure tier availability and replacement outcome separately; no temperature score or matching byte digest may promote unresolved placement or relax owner guarantees.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: explicit G1-V volatile eligibility requires a scoped safe memory provider and accounted lifecycle only; it supplies no durability. D1C release requests additionally require exact qualified native handle/fence, file and parent-namespace facts at the authorized scope. Incompatible or absent mandatory proof blocks this release before accepting new effects; do not silently open volatile fallback or infer barrier from warm readback.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: collect operation proofs supplied by qualified provider through storage-api; core/resource/error support scope and outcome, not platform feature detection. Do not add platform or concrete native/storage imports to manufacture proof. Missing same-instance parent-namespace or effect-safe handle qualification denies the requested durable profile, not just one advisory observation or implicit downgrade.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet NAMED-MEDIA-GUARANTEE, NotRun: separately test in-process visible atomic replacement and process-restart proof under same eligible backend, deliberately omitting parent barrier in negative case. Independent operation witness distinguishes readable namespace from qualified durable publication. Reviewer checks no writer-mode promotion/fallback, with uncertain actual result retained for original owner and resource release only for drained private handles.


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
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/media_profile.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-804E670C120D40CDA797-813FFB0E44 | 12 | requirement_group |
| REQ-804E670C120D40CDA797-6D2BA34116 | 17 | requirement_group |
| TEST-804E670C120D40CDA797-A2E94225D0 | 22 | evidence_group |
| TEST-804E670C120D40CDA797-054E306228 | 61 | evidence_group |
| TEST-804E670C120D40CDA797-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Operation-specific media evidence validator consumes exact backend tuple (provider, qualified profile/version, toolchain/build, OS/kernel, filesystem/mount, device/cache/barrier mode, approved root) and owner-supplied evidence of positioned I/O, live exclusive mutation exclusion, content/file barrier, same-parent atomic replace and required directory barrier; returns specific validated facts or refusal to capability boundary.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [capability.contract.md](capability.contract.md) · [engine.contract.md](engine.contract.md) · [transaction.contract.md](transaction.contract.md) · [instance.contract.md](instance.contract.md).

### Normative behaviour and paired verification

**REQ-804E670C120D40CDA797-R150-01.** MUST qualify each required physical guarantee independently and bind the exact backend/profile instance/generation. A provider declaring Store.meta flags, lock-file presence, successful rename, warm readback or successful file sync does not prove exclusion or directory durability. Unknown/stale/mismatched host evidence refuses a requested required durable capability.

**TEST-804E670C120D40CDA797-R150-01 (NotRun; verifies REQ-804E670C120D40CDA797-R150-01).** D1C fixture admits same-parent atomic replacement and file-content sync but no parent-directory sync proof. Require full profile: refuse before writable readiness. A warm readback of new slot succeeds in an isolated fixture yet cannot alter decision. Reconnected mount with same path spelling but changed qualification tuple invalidates old evidence.

**REQ-804E670C120D40CDA797-R150-02.** MUST keep namespace publication evidence tied to exact same admitted parent directory, destination slot and required ordering of qualified write and barriers under the live fence. A proof from another file/fence or rename across directories cannot satisfy the profile; absent Safe Rust mechanism means unsupported, never compensate with unsafe/FFI or timing heuristics.

**TEST-804E670C120D40CDA797-R150-02 (NotRun; verifies REQ-804E670C120D40CDA797-R150-02).** Under candidate D1C staged descriptor fixture, require data/content proof, authorized atomic replace in slot parent then same-directory barrier. Replace directory proof with one for unrelated directory or old fence generation: reject physical completeness and no terminal success from provider. In G1-V request any such barrier explicitly: unsupported before disk I/O.

### Applicability and open decisions

G1-V is in-process memory: no physical media/barrier, no prior verified persistent root. Native D1/D1C host proofs are distinct; D1C approved root spelling and F1 authority remain governed by 89/64; no new host qualification or storage path introduced.

**Open before D4:** Actual host/target Safe Rust support, OS/filesystem/device crash evidence, independent read/write and namespace ordering conformance remain NotRun; no physical media profile may be advertised through document acceptance alone.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Existing qualification is independent by provider/file/namespace, but handoff needs precise proof of continuity vs namespace creation for already reachable append. Clarification applies to the proposed synthetic D1C-ID1 profile only; no new formats or changes to mode1/2 or G1-V.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-804E670C120D40CDA797-R161-01.** Media profile MUST distinguish an already qualified active-name reachability fact from a namespace change needing fresh same-parent evidence. For existing reachable file append, exact-file barrier and unchanged qualified reachability are necessary together; if an active name or required slot ancestor changed, prove ordered same-parent publication separately before any writer using it is eligible. A live-fenced warm readback cannot substitute either fact.

**TEST-804E670C120D40CDA797-R161-01 (NotRun; verifies REQ-804E670C120D40CDA797-R161-01).** NotRun: Compare same qualified active-name append and fresh successor header with only file sync. First may qualify physical content prefix without new parent change; second cannot admit append until exact parent and slot publication qualify. Drop namespace evidence and confirm no fallback to volatile.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. An eventual protected-ID1 qualification packet names exact selected build, target, provider/media scope, current authority/fence and separately qualified custody/format profile, with independent physical fault and authenticated allocation-continuity evidence. Neither plain process-loss test nor a matching structural hash proves trusted protected history, and a qualified legacy P1R1 provider cannot be assumed to support strong-ID semantics.

Controlling design references: [capability.contract.md](capability.contract.md) · [engine.contract.md](engine.contract.md) · [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-804E670C120D40CDA797-R163-01.** MUST report unsupported or incomplete when the exact protected identity qualification tuple lacks independent required evidence.

**TEST-804E670C120D40CDA797-R163-01 (NotRun; verifies REQ-804E670C120D40CDA797-R163-01).** Proposed NotRun: same provider display name has a plain mode3 qualification and a legacy protected qualification only; no protected strong-ID qualification is inferred.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-804E670C120D40CDA797-R223-01.** Independent file barrier and active-name reachability exact identities; changed namespace requires separately recorded same-parent, slot publication and parent barrier, exact generation and operation sequence. Warm byte readback or file barrier alone never implies namespace change qualification.

**TEST-804E670C120D40CDA797-R223-01 (NotRun in documentary design; verifies REQ-804E670C120D40CDA797-R223-01).** Native local unit compares same active-name vs changed missing parent evidence, mismatched namespace and extent; only both exact evidence dimensions qualify structural comparison. No real media certification.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.


## Rev227 — provider-borrowed reopened comparison

**REQ-804E670C120D40CDA797-R227-REOPEN-01.** Read-only ReopenedMaterialization port borrows selected manifest, all ordered required immutable bytes and active bytes with media and actual owner recheck. Open Rust trait implementation is untrusted and never proof of qualified provider, durable slot publication, or logical outcome. Consumers independently match exact complete bytes and preserve source borrow and fence; failures forbid readiness.

**TEST-804E670C120D40CDA797-R227-REOPEN-01 (NotRun in design; verifies REQ-804E670C120D40CDA797-R227-REOPEN-01).** Real Native ReopenInspection implements port, full actual historical file readback, wrong order even with delegated real recheck, stale slot and media mismatch refused. Scoped runtime evidence archived separately.


## Revision 239 — Exact retained-source archive observation

Rev239 additive default-absent original retained Store.meta and selected CURRENT exact-byte observations on existing ReopenedMaterialization trait. None means unavailable, never constructed metadata, current authority or empty bootstrap. Actual concrete owner reinspection supplies exact retained bytes, not reconstructed selected descriptor; old implementations preserve existing behavior and cannot satisfy the new Backup observation with absent fields. No graph or write capability changes.
