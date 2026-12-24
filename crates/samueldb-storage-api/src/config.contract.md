---
document_id: "SDB-DOC-84F6D2D02B2EC8D57B44"
title: "Rust contract: crates/samueldb-storage-api/src/config.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/config.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/config.contract.md"
implementation_path: "crates/samueldb-storage-api/src/config.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-84F6D2D02B2EC8D57B44-813FFB0E44","REQ-84F6D2D02B2EC8D57B44-6D2BA34116","REQ-84F6D2D02B2EC8D57B44-R150-01","REQ-84F6D2D02B2EC8D57B44-R150-02","REQ-84F6D2D02B2EC8D57B44-R160-01","REQ-84F6D2D02B2EC8D57B44-R163-01","REQ-84F6D2D02B2EC8D57B44-R223-01"]
test_ids: ["TEST-84F6D2D02B2EC8D57B44-A2E94225D0","TEST-84F6D2D02B2EC8D57B44-8B424E012D","TEST-84F6D2D02B2EC8D57B44-988B5DEC8E","TEST-84F6D2D02B2EC8D57B44-R150-01","TEST-84F6D2D02B2EC8D57B44-R150-02","TEST-84F6D2D02B2EC8D57B44-R160-01","TEST-84F6D2D02B2EC8D57B44-R163-01","TEST-84F6D2D02B2EC8D57B44-R223-01"]
referenced_requirement_ids: ["F03","F09","F49","F79","P099"]
prior_document_sha256: "7eeac378728a28f1b79287988202bbd8fdfb60dfa662625955e9acce8e7a3ee2"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f33b1c29e451d099567ffd5a78c85393337528bd8ab61328f996a610524b2d3d"
paired_requirement_tests: [{"requirement":"REQ-84F6D2D02B2EC8D57B44-R150-01","test":"TEST-84F6D2D02B2EC8D57B44-R150-01","status":"NotRun"},{"requirement":"REQ-84F6D2D02B2EC8D57B44-R150-02","test":"TEST-84F6D2D02B2EC8D57B44-R150-02","status":"NotRun"},{"requirement":"REQ-84F6D2D02B2EC8D57B44-R160-01","test":"TEST-84F6D2D02B2EC8D57B44-R160-01","status":"NotRun"},{"requirement":"REQ-84F6D2D02B2EC8D57B44-R163-01","test":"TEST-84F6D2D02B2EC8D57B44-R163-01","status":"NotRun"},{"requirement":"REQ-84F6D2D02B2EC8D57B44-R223-01","test":"TEST-84F6D2D02B2EC8D57B44-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/config.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/config.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Profile and explicit typed overrides → effective configuration epoch

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve named precedence and validate safety before applying future admission; do not silently mutate live semantics

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidConfig or UnsafeProfile, keep prior approved state

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reload with unknown required entry does not change active provider
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Classify options as admission, layout or authority affecting. Existing handles pin their validated configuration. Comparator change needs qualified migration, not hot reinterpretation; invalid update leaves active routes and epoch unchanged.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-029](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-029), [M12-034](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-034), [M12-035](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-035), [M12-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-047).

For separately proposed tiered and erasure-coded providers, require explicit capabilities for recovery from partial provider loss, independent verification and barrier semantics before promotion. A faster staged copy or parity estimate is recommendation evidence only, not a profile permit. Require exact same-cut typed comparison and no weakening of transaction guarantees, and reject a recommendation lacking restore evidence; no new provider is enabled by this rule.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Effective configuration admission consumes named profile, baseline settings and scoped overrides. Normalize named values before constructing a candidate, classify transition as admission-only versus requiring explicit qualified reopen or migration, then compare expected epoch before activation. Retire losing private candidates without cancelling old scoped handles. Fixture configuration for a different comparator does not reinterpret existing records or leak into a batch pinned before reload.

## Paired interface R090 · B01

[Integration rule B01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b01) · [Counterpart](../../../crates/samueldb-storage-api/src/engine.contract.md).

B01 producer to storage-api/src/engine: resolve existing named profiles and authorized overrides into one scoped approved configuration generation, carrying profile intent and changes that require reopen or provider requalification. Recheck expected generation before exposing candidate; dispose of losing candidates without changing live handles. Fixture a reload changes comparator and happens during open: previously pinned profile cannot reinterpret the same persisted keys under the replacement comparator.

## Implementation acceptance R095-STORAGE-03

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CONFIG-COMPARE: construct two valid config candidates from same expected epoch, publish first and delay second until after the first becomes current. Only the qualified winning transition applies for fresh admission; losing reload leaves prior admitted work pinned and does not partially override two fields. Discard losing private configuration resources; if publication status unknown, resolve exact candidate before retrying.

## End-to-end schedule R101-S03-1

[Implementation schedule S03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s03) · [Step 2](../../../crates/samueldb-storage-api/src/instance.contract.md#end-to-end-schedule-r101-s03-2) · [Step 3](../../../crates/samueldb-storage-api/src/iterator.contract.md#end-to-end-schedule-r101-s03-3). Documentary acceptance only; not executed.

S03 scope freeze, phase 1: resolve approved profile, comparator and resource settings into one effective generation G. While read acquisition is staged, install valid G+1 that requires different comparator admission and separately try invalid settings. Invalid candidate leaves G unchanged; valid replacement affects future qualification, not G's persisted key interpretation. Return losing candidate budget without mutating any existing handle.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: build the planned storage profile/configuration target and instrument admitted epoch versus candidate override epoch on event-script control. Independently freeze old comparator/root metadata, then interleave a valid comparator-changing reopen with earlier reader and invalid later override. Observed old order must remain exact and new unsupported route must not activate; any in-place reinterpretation or mixed effective epoch blocks acceptance. Charge losing candidate cleanup separately from borrowed admitted roots.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: resolve explicit approved profile and typed overrides against core identities and existing resource/config semantics before making scoped effective configuration evidence available to admission. Actual host qualification comes from provider-supplied facts, not direct platform/concrete-storage imports. Incompatible persistent layout or authority-affecting setting requires qualified reopen/migration rather than mutation of pinned handles.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: valid config candidate with exact expected effective epoch can govern future admission only within approved transition scope. Invalid/stale candidate leaves active configuration/borrowers unchanged; drain private normalization and reject layout reinterpretation. Unknown activation preserves same owner attempt; any reattempt needs fresh expected epoch and required reopen/migration rather than patching existing pinned handles or using old evidence for new comparator.

## Master clause reconciliation R120 M39-164

[Pinned master clause M39-164](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2675-L2675) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-164). Reviewed-partial; design only, runtime NotRun.

Configuration admission must classify every changed field as scoped future-only, layout/profile-changing or authority-changing before publishing effective epoch. A single malformed mandatory override rejects whole candidate rather than silently applying permitted subset. Scoped policy grants are independently required, and existing handles retain admitted interpretation. Do not count a parsed config or candidate provider's suggested defaults as authority to activate or reopen.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: named G1-V/D1C config admission requires approved exact profile, compatible owned proof and current expected config generation. A layout/authority-affecting change cannot hot-retarget pinned operations; keep old admitted config or refuse new admissions. Requalify through provider/owner and any required qualified reopen before new effective epoch, not a silent downgrade or mixed comparator.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: configuration admission uses core identities, scoped resource policy and approved format descriptions supplied by the owner, not a platform or concrete provider import to infer hardware backing. Return effective scope to caller for qualification; config does not activate routes or publish roots. Unsupported semantics or stale epoch keep previous qualified settings intact and require separately admitted reopen.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PINNED-CONFIG-OVERRIDE, NotRun: start scan with frozen signed logical range and exact config/comparator epoch; during scan propose valid new physical configuration needing separate reopen and inject invalid override in same scope. Independent ordered read oracle expects previously admitted scan unchanged, no mixed applied fields from rejected candidate. Capture config generation, retained root and direct provider transition evidence without treating valid settings as active route by themselves.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/config.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L95: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-84F6D2D02B2EC8D57B44-813FFB0E44 | 12 | requirement_group |
| REQ-84F6D2D02B2EC8D57B44-6D2BA34116 | 17 | requirement_group |
| TEST-84F6D2D02B2EC8D57B44-A2E94225D0 | 22 | evidence_group |
| TEST-84F6D2D02B2EC8D57B44-8B424E012D | 61 | evidence_group |
| TEST-84F6D2D02B2EC8D57B44-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Storage-facing configuration contract consumes an admitted named profile, candidate configuration identity/epoch and typed overrides authorized by owner. It validates and distinguishes admission-only restrictions from layout, comparator or authority changes; returns a validated candidate or refusal, not active route or catalog mutation.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [config.md](../../../docs/implementation/crates/config.md) · [capability.contract.md](capability.contract.md) · [engine.contract.md](engine.contract.md) · [instance.contract.md](instance.contract.md).

### Normative behaviour and paired verification

**REQ-84F6D2D02B2EC8D57B44-R150-01.** MUST validate typed configuration and declared precedence without silently broadening requested role or qualified resource/security limits. Reject malformed, conflicting or unknown required setting before activation, and preserve the original effective configuration and epoch when candidate is invalid.

**TEST-84F6D2D02B2EC8D57B44-R150-01 (NotRun; verifies REQ-84F6D2D02B2EC8D57B44-R150-01).** Under effective epoch 7 and bounded shared memory profile, submit duplicate or unknown required namespace-barrier option as a storage reload. Refuse candidate, active epoch remains 7, previously valid cursor and provider route retain admitted configuration; do not invent supported durability. Try a stricter valid future admission budget separately; no in-flight grant retroactively increased.

**REQ-84F6D2D02B2EC8D57B44-R150-02.** MUST distinguish new-admission-only policy change from layout/authority/comparator change needing explicit qualified reopen or migration; old handles remain pinned or explicitly closed under lifecycle, not silently reinterpreted. Candidate activation must compare expected epoch and use owning config/registry route; losing private candidate is retired only after its work drains.

**TEST-84F6D2D02B2EC8D57B44-R150-02 (NotRun; verifies REQ-84F6D2D02B2EC8D57B44-R150-02).** With old snapshot of exact UTF-8 keys A and a and pinned comparator, propose folding comparator via reload: refuse as layout/semantic change, unchanged key distinctions. Stage two otherwise valid candidates at expected epoch 7, activate first by approved owner; second stale candidate cannot overwrite epoch 8 or cancel prior independently held read pin.

### Applicability and open decisions

G1-V forbids filesystem/remote/protected-mode config as silent behavior changes. Native provider root/cache/barrier/mount settings require explicit D1C host requalification. Central config and composition owners authorize activation; this module validates storage-specific effective settings only.

**Open before D4:** Exact configuration field schema and qualified storage reload/reopen modes remain owner-controlled; artifact approval, implementation and runtime conformance NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md).

**REQ-84F6D2D02B2EC8D57B44-R160-01.** A configuration requesting D1C-ID1 MUST require verified mode3 for durable access; it MUST NOT flip an existing mode2 bit, alias a missing selection, or change G1-V defaults.

**TEST-84F6D2D02B2EC8D57B44-R160-01 (NotRun; verifies REQ-84F6D2D02B2EC8D57B44-R160-01).** NotRun: Pass explicit D1C-ID1 config and a complete mode2 fixture; reject without staging a candidate or changing the old bytes.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Archive-id1 request binds independently expected B1-ID1 or H1-ID1 version1.1 flag1, exact source mode3 StoreID/cut and authorized isolated destination declaration. This is separate mode3 archive capability request, never a writable DatabaseConfig from copied bytes. Unknown required bits, mismatched family or unsupported custody refuses before archive staging; no mode2 fallback, no changing the verified Store.meta or protected access.

Controlling design references: [capability.contract.md](capability.contract.md) · [backup.contract.md](../../samueldb-backup/src/backup.contract.md) · [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md).

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Keep protected profile request, explicit external expectation and provider qualification references distinct from untrusted on-media descriptors. Unknown or unsupported profile remains unavailable, never resolve from plausible bytes, default to legacy P1R1 or turn a plain archive into protected inspection. Configuration is inert and cannot convey provider or custody authority.

Controlling design references: [capability.contract.md](capability.contract.md) · [engine.contract.md](engine.contract.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-84F6D2D02B2EC8D57B44-R163-01.** MUST refuse unknown protected strong-ID request without defaulting or treating stored metadata as admitted authority.

**TEST-84F6D2D02B2EC8D57B44-R163-01 (NotRun; verifies REQ-84F6D2D02B2EC8D57B44-R163-01).** Proposed NotRun: synthetic explicit expected profile is absent while an observed protected label is present; preserve Unsupported/Blocked and zero adopted handle.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-84F6D2D02B2EC8D57B44-R223-01.** Explicit DurableConfig accepts only observed mode3 with exact inert expected tuple, no rewrite or mode2 fallback, no volatile configuration activation.

**TEST-84F6D2D02B2EC8D57B44-R223-01 (NotRun in documentary design; verifies REQ-84F6D2D02B2EC8D57B44-R223-01).** Fixture mode2 and invalid zero tuples refuse and no private candidate submission occurs.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.
