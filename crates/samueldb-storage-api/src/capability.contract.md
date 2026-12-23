---
document_id: "SDB-DOC-5E50A98AAEBC93A9307D"
title: "Rust contract: crates/samueldb-storage-api/src/capability.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/capability.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/capability.contract.md"
implementation_path: "crates/samueldb-storage-api/src/capability.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5E50A98AAEBC93A9307D-813FFB0E44","REQ-5E50A98AAEBC93A9307D-6D2BA34116","REQ-5E50A98AAEBC93A9307D-R150-01","REQ-5E50A98AAEBC93A9307D-R150-02","REQ-5E50A98AAEBC93A9307D-R160-01","REQ-5E50A98AAEBC93A9307D-R162-01","REQ-5E50A98AAEBC93A9307D-R163-01","REQ-5E50A98AAEBC93A9307D-R223-01"]
test_ids: ["TEST-5E50A98AAEBC93A9307D-A2E94225D0","TEST-5E50A98AAEBC93A9307D-E3641F06A0","TEST-5E50A98AAEBC93A9307D-765BC025D7","TEST-5E50A98AAEBC93A9307D-R150-01","TEST-5E50A98AAEBC93A9307D-R150-02","TEST-5E50A98AAEBC93A9307D-R160-01","TEST-5E50A98AAEBC93A9307D-R162-01","TEST-5E50A98AAEBC93A9307D-R163-01","TEST-5E50A98AAEBC93A9307D-R223-01"]
referenced_requirement_ids: ["F03","F09","F49","F79"]
prior_document_sha256: "d532fcdd9475affad18f2a20b4d39138cd095f93872230848beff7e3fa5e9762"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5acb28312b7a5efb1b209b7cdccb9aa68153ed2baad6c6f11089932f387c95a8"
paired_requirement_tests: [{"requirement":"REQ-5E50A98AAEBC93A9307D-R150-01","test":"TEST-5E50A98AAEBC93A9307D-R150-01","status":"NotRun"},{"requirement":"REQ-5E50A98AAEBC93A9307D-R150-02","test":"TEST-5E50A98AAEBC93A9307D-R150-02","status":"NotRun"},{"requirement":"REQ-5E50A98AAEBC93A9307D-R160-01","test":"TEST-5E50A98AAEBC93A9307D-R160-01","status":"NotRun"},{"requirement":"REQ-5E50A98AAEBC93A9307D-R162-01","test":"TEST-5E50A98AAEBC93A9307D-R162-01","status":"NotRun"},{"requirement":"REQ-5E50A98AAEBC93A9307D-R163-01","test":"TEST-5E50A98AAEBC93A9307D-R163-01","status":"NotRun"},{"requirement":"REQ-5E50A98AAEBC93A9307D-R223-01","test":"TEST-5E50A98AAEBC93A9307D-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/capability.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/capability.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate mandatory and optional flags, verify scope/epochs before admitting operation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown required flag refuses before state mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Admit writer mode only from approved live provider/profile facts. Expired or unknown grant qualification cannot fall back to volatile except expressly negotiated distinct profile; do not silently weaken ACK.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Capability admission compares complete required operation semantics to evidence for the exact backend, profile, epoch and instance. Validate evidence provenance, intersect the offered capabilities, reject any missing required property, then issue the scoped handle without making it the active provider. A provider qualified for immutable reads and append does not qualify a namespace publish barrier, and successful qualification does not adopt its existing objects.

## Paired interface R091 · H01

[Integration rule H01](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h01) · [Counterpart](../../../crates/samueldb-storage-api/src/media_profile.contract.md).

H01 consumer of storage-api/src/media_profile: compare exact profile/instance and all mandatory semantics in one evidence set before issuing effective support. Do not build stronger combined capability from unrelated instances or from an optional advertisement; reject and unwind provisional grant if incomplete. Fixture file sync with missing parent barrier may qualify its own operation but not native durable publication. Fallback requires the caller expressly to negotiate a different profile, never this acceptance path.

## Implementation acceptance R095-STORAGE-02

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate EVIDENCE-EPOCH: hold read capability at epoch A, revoke or replace qualification with epoch B between check and privileged use; new writer admission must prove B independently. A transport advertisement copied from A fails before effects even if capability labels unchanged. Retain valid borrowed read protection per its named lifecycle; refusing writer cannot release another role's outstanding borrowed grant.

## End-to-end schedule R100-S01-2

[Implementation schedule S01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s01) · [Step 1](../../../crates/samueldb-storage-api/src/media_profile.contract.md#end-to-end-schedule-r100-s01-1) · [Step 3](../../../crates/samueldb-storage-api/src/engine.contract.md#end-to-end-schedule-r100-s01-3). Documentary acceptance only; not executed.

S01 required-set comparison, phase 2: consume P's operation evidence and a requested synthetic durable profile, comparing exact epoch and required combined file/namespace semantics. Missing parent durability denies complete writer capability; control supplies one qualified combined set. Reusing another backend's parent witness or silently substituting an optional profile must fail. Return provisional grants on rejection without changing active backend.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: record proof scope, requested exact mode, supported and missing operations and resulting handle eligibility before any mutable I/O. Independently fixture proof for a different backend with matching advertised capabilities; gate must refuse mixed provider/epoch evidence even if feature lists coincide. Accepted qualified controls do not activate routes by themselves. Retire rejected negotiation resources without changing old admission mode.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: consume core scoped identities plus approved provider/operation evidence through the existing storage port vocabulary, not backend autodiscovery or host-specific imports. Match required barrier and lifecycle primitives, freeze one qualified scope, then return effective support only to composition. If required durability is missing, never conflate unsupported synthetic D1C with qualified volatile G1-V; each has a distinct explicit admission.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: exact bound provider has all mandatory capability evidence and can receive eligible handle through admission, not automatic route activation. Missing parent barrier, wrong incarnation or unsupported required capability refuses before allowed effects, returning provisional grants. An independently explicitly requested weaker profile may undergo separate qualification; runtime must not silently retry durable request as volatile.

## Master clause reconciliation R117 M12-014

[Pinned master clause M12-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L627-L627) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-014). Reviewed-partial; design only, runtime NotRun.

Interchangeability must not convert a backend's operational quota to a change in logical meaning. Track ability to express the requested type/profile separately from per-instance byte and allocation grants; interchangeable providers may return scoped exhaustion at different budgets but must not round values, weaken consistency or report deterministic absence because one cannot allocate. Re-admit to a different provider only as a separately authorized compatible operation.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: G1-V and synthetic D1C admissions require explicit named choice, exact qualified provider/instance and coherent mandatory proof. Missing D1C namespace barrier means no durable release even if a volatile provider is convenient. Requalify changed target or epoch and all required operation facts before route activation; no synthesized safe weaker capability or automatic fallback.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: use core scope, approved encoding references and resource/error vocabulary to check concrete operation qualification provided by its owners. Do not import platform, native or memory crates to infer promises from host facts or use alternate providers behind the caller’s back. If mandatory proof missing or incompatible, retain prior route and return unsupported for named scope, preserving separate explicit negotiation only.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet MIXED-PROVIDER-PROOFS, NotRun: two separately qualified handles advertise equal labels, one has file-data barrier evidence and other parent-namespace proof. Indubitably matching owner/instance control passes named operation admission; mixed proof set cannot qualify D1C publication. Examiner checks quoted scope and provider identity and zero fallback to RAM or another handle. Configuration remains unchanged on refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/capability.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5E50A98AAEBC93A9307D-813FFB0E44 | 12 | requirement_group |
| REQ-5E50A98AAEBC93A9307D-6D2BA34116 | 17 | requirement_group |
| TEST-5E50A98AAEBC93A9307D-A2E94225D0 | 22 | evidence_group |
| TEST-5E50A98AAEBC93A9307D-E3641F06A0 | 55 | evidence_group |
| TEST-5E50A98AAEBC93A9307D-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Storage-specific capability report and intersection accepts named requested role/operation/version/profile and evidence from the exact backend instance, generation, configuration and admitted host scope. Outputs a scoped effective capability description or typed refusal to the owning host/composition; it cannot create an active route, select another backend, recover a store or publish a logical writer.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [registry.md](../../../docs/implementation/crates/registry.md) · [engine.contract.md](engine.contract.md) · [media_profile.contract.md](media_profile.contract.md) · [config.contract.md](config.contract.md).

### Normative behaviour and paired verification

**REQ-5E50A98AAEBC93A9307D-R150-01.** MUST compare each mandatory operation property independently against current exact provider/profile evidence, including directional read/write roles and declared encoding compatibility; unavailable optional properties stay explicitly absent. No unknown flag, version mismatch, read-only qualification, successful open or memory content may prove a required durable capability.

**TEST-5E50A98AAEBC93A9307D-R150-01 (NotRun; verifies REQ-5E50A98AAEBC93A9307D-R150-01).** Request positioned read + append + content barrier + parent-directory barrier for D1C against a tuple with only read/append/content proof. Refuse required directory barrier before handle or write; when same tuple is explicitly read-only qualified, return only read role, not writer. Explicit G1-V request remains volatile and separately admissible.

**REQ-5E50A98AAEBC93A9307D-R150-02.** MUST bind accepted intersection to one current qualification generation and provider/instance identity; evidence from another mount, generation or provider cannot be combined to fill a required missing property. An unsupported request leaves prior route and scope unchanged and must not fall back to volatile, plaintext, or unrelated provider.

**TEST-5E50A98AAEBC93A9307D-R150-02 (NotRun; verifies REQ-5E50A98AAEBC93A9307D-R150-02).** Present provider A proof for data barrier at generation G and provider B directory proof at same path spelling; request D1C A. Refuse combination and retain existing route. Change qualified provider A generation after negotiation before operation admission; stale handle refused; no active provider switched.

### Applicability and open decisions

In G1-V only explicitly requested in-process volatile capabilities apply. D1C local durability requires exact operation-specific qualification. General registry selects and binds candidates; storage-specific capability check consumes owner-supplied proof without importing concrete providers.

**Open before D4:** Concrete capability vocabulary, host qualification evidence and feature/version mapping need freezing with owning registry and physical profiles; no new format or actual provider certification declared.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-5E50A98AAEBC93A9307D-R160-01.** A current qualification MUST match exact tuple and independent file, namespace, writer-fence and replacement properties. A recognised mode or existing capability mask cannot compensate for a missing operation property.

**TEST-5E50A98AAEBC93A9307D-R160-01 (NotRun; verifies REQ-5E50A98AAEBC93A9307D-R160-01).** NotRun: Supply exact mode and profile but a namespace receipt from another instance; reject candidate qualification without modifying old modes.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Capability checks MUST require bounded private staging, qualified publication evidence and current read authorization; no candidate capability may represent native writer readiness. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-5E50A98AAEBC93A9307D-R162-01.** Capability checks MUST require bounded private staging, qualified publication evidence and current read authorization; no candidate capability may represent native writer readiness.

**TEST-5E50A98AAEBC93A9307D-R162-01 (NotRun; verifies REQ-5E50A98AAEBC93A9307D-R162-01).** A host can stream archive input but cannot prove required fresh private output staging; report capability unavailable without falling back to the source root.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. For any proposed protected strong-ID candidate, capability observations name requested format/profile, qualified provider tuple and independent current authority/custody evidence; allocation-history authenticity is mandatory, not inferred from crypto-suite labels or plain digest checks. Require separately qualified evidence before returning effective capability; unsupported, absent, stale and refused remain separate. No new feature or capability bit assigned.

Controlling design references: [config.contract.md](config.contract.md) · [media_profile.contract.md](media_profile.contract.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-5E50A98AAEBC93A9307D-R163-01.** MUST report protected strong-ID capability only under separately admitted exact evidence and profile.

**TEST-5E50A98AAEBC93A9307D-R163-01 (NotRun; verifies REQ-5E50A98AAEBC93A9307D-R163-01).** Proposed NotRun: record a matching plain mode3 digest and a detached protected format label; missing current authority and allocation proof leave effective capability unavailable.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-5E50A98AAEBC93A9307D-R223-01.** MediaTuple is inert exact physical descriptor (StoreID, incarnation, provider, qualification generation, fence and namespace generation); each independently observed required property compares exact tuple. MediaReview is not a qualified live host or authority; the actual selected provider still independently validates its physical binding before any operation.

**TEST-5E50A98AAEBC93A9307D-R223-01 (NotRun in documentary design; verifies REQ-5E50A98AAEBC93A9307D-R223-01).** Change each individual media evidence tuple and refuse; incomplete facts cannot qualify by another matching property or copied labels.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.
