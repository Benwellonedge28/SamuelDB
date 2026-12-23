---
document_id: "SDB-DOC-3D2B3633482A2AD8E71F"
title: "Rust contract: crates/samueldb-storage-native/src/page_id.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 222
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/page_id.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/page_id.contract.md"
implementation_path: "crates/samueldb-storage-native/src/page_id.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3D2B3633482A2AD8E71F-813FFB0E44","REQ-3D2B3633482A2AD8E71F-6D2BA34116","REQ-3D2B3633482A2AD8E71F-R151-01","REQ-3D2B3633482A2AD8E71F-R151-02","REQ-3D2B3633482A2AD8E71F-R193-01","REQ-3D2B3633482A2AD8E71F-R195-01","REQ-3D2B3633482A2AD8E71F-R196-01","REQ-3D2B3633482A2AD8E71F-R222-01"]
test_ids: ["TEST-3D2B3633482A2AD8E71F-A2E94225D0","TEST-3D2B3633482A2AD8E71F-E3641F06A0","TEST-3D2B3633482A2AD8E71F-765BC025D7","TEST-3D2B3633482A2AD8E71F-R151-01","TEST-3D2B3633482A2AD8E71F-R151-02","TEST-3D2B3633482A2AD8E71F-R193-01","TEST-3D2B3633482A2AD8E71F-R195-01","TEST-3D2B3633482A2AD8E71F-R196-01","TEST-3D2B3633482A2AD8E71F-R222-01"]
referenced_requirement_ids: ["F09","F10","F22"]
prior_document_sha256: "26ed600fc45f6de1f8e984126657acd1747c896278d27c66fcc5a4ead2f3e2a5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "81c833a742bdf37ff250f33fabc9ca2acfac3bfa9a11f695a46dcfc6c7b9d334"
paired_requirement_tests: [{"requirement":"REQ-3D2B3633482A2AD8E71F-R151-01","test":"TEST-3D2B3633482A2AD8E71F-R151-01","status":"NotRun"},{"requirement":"REQ-3D2B3633482A2AD8E71F-R151-02","test":"TEST-3D2B3633482A2AD8E71F-R151-02","status":"NotRun"},{"requirement":"REQ-3D2B3633482A2AD8E71F-R193-01","test":"TEST-3D2B3633482A2AD8E71F-R193-01","status":"NotRun"},{"requirement":"REQ-3D2B3633482A2AD8E71F-R195-01","test":"TEST-3D2B3633482A2AD8E71F-R195-01","status":"NotRun"},{"requirement":"REQ-3D2B3633482A2AD8E71F-R196-01","test":"TEST-3D2B3633482A2AD8E71F-R196-01","status":"NotRun"},{"requirement":"REQ-3D2B3633482A2AD8E71F-R222-01","test":"TEST-3D2B3633482A2AD8E71F-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact selected page locator identity layout and provider authority/generation lifecycle still held."}
r195_review: {"disposition":"Scoped pure locator candidate","remaining_gate":"Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation."}
approved_design_scopes: ["NATIVE-EXTENT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-native/src/page_id.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/page_id.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed raw identity plus authority scope → stable scoped identifier or lookup

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidIdentity, ScopedNotFound or Denied

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same raw bytes from wrong namespace cannot validate as target ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Separate persistent page ID, physical location and transient handle. Dereference must prove exact member generation or digest as required; reusing an extent at equal address and length never validates a stale ID.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Page identity lookup consumes bounded typed raw identifier plus exact qualified store/manifest scope. Validate domain, admitted reference and expected incarnation/digest before mapping to a physical handle; release failed lookups without interpreting location as identity. Fixture reuse of an object offset after retirement cannot validate a precutover PageId even if old nominal length matches.

## Paired interface R091 · H02

[Integration rule H02](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h02) · [Counterpart](../../../crates/samueldb-storage-native/src/file.contract.md).

H02 producer to storage-native/src/file: resolve typed physical identity under selected manifest/store authority and provide exact expected object reference and qualified relative lookup, not a filename-based capability. If scope/generation mismatches, issue no lookup; release private mapping work after handoff. Fixture same relative path reused for a new object cannot translate an older object's PageId into the replacement handle.

## Implementation acceptance R096-STORAGE-25

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate REUSED-LOCATION-FENCE: allocate new qualified physical object at demonstrably reused extent after allowed cleanup. Compare lookups under old versus current manifest scope: old stale reference refuses, valid new reference resolves; matching physical length and offsets are insufficient. Preserve in-flight old borrowers per prior lease lifecycle and do not grant new read on an old token; release candidate lookup state after refusal.

## End-to-end schedule R100-S03-1

[Implementation schedule S03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s03) · [Step 2](../../../crates/samueldb-storage-native/src/file.contract.md#end-to-end-schedule-r100-s03-2) · [Step 3](../../../crates/samueldb-storage-native/src/checksum.contract.md#end-to-end-schedule-r100-s03-3). Documentary acceptance only; not executed.

S03 expected identity, phase 1: select one authoritative physical member identity under exact store incarnation and pinned generation. The scripted replacement at same location is deliberate but must not be reflected by re-parsing raw path. Control lookup carries selected scoped reference; stale previous identity unable to qualify current lookup refuses before effect. Retain appropriate descriptor pin, not any location authority.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: drive exact page ID lookup with independently assembled root/member identity mapping before and after legitimate storage location reuse. The stale old ID may not resolve by identical offset/length or label, and selected new identity succeeds only in matching scope. Record counted handle ownership and failed lookup closure; any stale borrower upgraded into a new-authority pin, or current pin released by stale callback, blocks acceptance.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: resolve typed IDs from anchored native selected manifest, and validate exact store/role and required scope before asking native I/O to obtain backing handle. Keep stable physical identity distinct from locator, runtime generation and logical data identifier. Exact authoritative context precedes any path derivation; stale path equal by spelling or byte extent cannot be reopened as prior page. No alternate provider lookup when required identity is unavailable.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: typed scoped identity resolved under exact selected membership may request qualified backing handle; reused physical offset or different incarnation refuses before read/write. Return temporary lookup and leave owner root pins intact. Later scoped admission can resolve a different exact reference if independently requested, but same spelling after reuse is not retry, lease resurrection or proof that prior advisory identity persisted.

## Master clause reconciliation R119 M12-011

[Pinned master clause M12-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L621-L621) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-011). Reviewed-partial; design only, runtime NotRun.

Physical storage metadata must distinguish reference context from a raw typed ID's printable or serializable representation. Returning a PageId across the provider boundary does not carry its earlier root pin or validate reused location; any metadata lookup must prove exact eligible root/object incarnation independently. Incompatible old scope gets qualified stale/refusal; an identical offset or encoded key cannot overwrite metadata of a newer object.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C native reference admission requires exact owner/manifest expected identity, type and store incarnation before resolving authorized physical access. Stale offset or reused location refuses with no destructive effect and no location-based fallback. Requalify exact current admitted reference to obtain a new handle; unresolved old lease stays with original owner and no stale token renews protection.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: resolve scoped physical reference from owning native manifest/qualified StoragePort context and existing encoding, never direct catalog namespace, MVCC or transaction ID machinery. Page identity cannot be constructed from an authorized path or reused numeric slot. Unknown or stale manifest context denies lookup and returns private work; expected current descriptor must come from owner.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet REUSED-EXTENT-STALE-ID, NotRun: after lawful retire/reuse assign same physical offset/length to new immutable member with different identity. Independent selected-root reference map expects old stale lookup refusal and exact new lookup success under current scope. Reviewer checks same-path substitution refused before positioned access, old borrower drains without new authorization, and candidate handle teardown does not drop other owner's pin.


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
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3D2B3633482A2AD8E71F-813FFB0E44 | 12 | requirement_group |
| REQ-3D2B3633482A2AD8E71F-6D2BA34116 | 17 | requirement_group |
| TEST-3D2B3633482A2AD8E71F-A2E94225D0 | 22 | evidence_group |
| TEST-3D2B3633482A2AD8E71F-E3641F06A0 | 55 | evidence_group |
| TEST-3D2B3633482A2AD8E71F-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Scoped physical reference from selected lineage/root, object role/immutable identity and exact generation maps to qualified backing handle; locator offset/name does not constitute PageID.

Controlling and related design paths: [manifest.contract.md](manifest.contract.md) · [file.contract.md](file.contract.md) · [free_space.contract.md](free_space.contract.md).

### Normative behaviour and paired verification

**REQ-3D2B3633482A2AD8E71F-R151-01.** MUST validate exact scope, role, store incarnation and selected manifest membership before deriving a locator or requesting handle; never infer identity from offset, path or matching byte length, and do not construct logical catalog IDs.

**TEST-3D2B3633482A2AD8E71F-R151-01 (NotRun; verifies REQ-3D2B3633482A2AD8E71F-R151-01).** Two qualified stores have same page offset 4096 and length 64 but different object identities. Request store A identifier through store B context: reject before positioned read; B valid identifier succeeds only with current exact membership (NotRun).

**REQ-3D2B3633482A2AD8E71F-R151-02.** MUST distinguish retired identity from successor occupying reused physical extent; stale borrow may drain only under its original pin, and old identifier cannot authorize new lookup, mutation or release of successor.

**TEST-3D2B3633482A2AD8E71F-R151-02 (NotRun; verifies REQ-3D2B3633482A2AD8E71F-R151-02).** After eligible retirement, assign same [4096,4160) to new immutable page B. New scoped B reference passes, old A reference rejects prior to I/O; stale A handle close cannot release B ownership (NotRun).

### Applicability and open decisions

Physical identifier mapping only; no logical object/tenant identity ownership, no path-derived authorization or serialization changes.

**Open before D4:** Exact admitted identifier/locator layout and observed generation/fence validation require implementation and qualified provider test.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 193 — Remaining source-companion contract reconciliation

Treat a page locator as scoped physical reference, not logical object identity. Before deriving a handle match expected store incarnation, selected manifest membership, role and original occupant identity; no arithmetic on raw offsets may grant access. An old borrower can drain its own exact original pin after retirement but cannot resolve successor occupant by matching path or extent.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [03-native-storage-protocol.md](../../../docs/implementation/03-native-storage-protocol.md) · [free_space.contract.md](free_space.contract.md) · [page.contract.md](page.contract.md).

**REQ-3D2B3633482A2AD8E71F-R193-01.** Page identity lookup MUST fail stale occupant references following reused physical span, with no lookup or release delegated to successor occupant.

**TEST-3D2B3633482A2AD8E71F-R193-01 (NotRun; verifies REQ-3D2B3633482A2AD8E71F-R193-01).** Page A at offset 32 generation G retires and B uses the same offset under generation G+1. Lookup A through current manifest refuses; an old admitted A borrower drains only its own pin. No new B read or release using A identity.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact selected page locator identity layout and provider authority/generation lifecycle still held..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### Private physical locator identity model
Only exact synthetic medium identity [16 octets] nonzero, original independent fixture generation u64>0, occupant ID [16 octets] nonzero (external nonreuse admission, no issuance here), start u64,length u64>0 checked length≤medium_size−start, role Page fixture discriminant. Identity is entire tuple and exact selected inventory, not offset, filename, matching byte length, address, checksums or logical catalog ID. Admission queries one original closed interval ledger from free_space: bounded lookup by occupant ID, compare full tuple and Active state. Positive yields opaque borrowed exact locator with original retained inventory, not host physical page read/write. Old locator after confirmed retirement or successor occupant at same span cannot resolve active; original borrower may still release own original pin only under exact generation/occupant. Unknown/incomplete source/occupation scope does not prove missing or successor alias. No public/native serialization assignment; fixed synthetic input fields, equality raw octets and exact u64 only. Debit checked actual lookup work before observing rows and preserve holder identity.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [free_space.contract.md](free_space.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [03-native-storage-protocol.md](../../../docs/implementation/03-native-storage-protocol.md).

**REQ-3D2B3633482A2AD8E71F-R195-01.** Private locator resolution MUST positively bind exact active original occupant and medium generation and reject stale/reused spans without granting successor authority.

**TEST-3D2B3633482A2AD8E71F-R195-01 (NotRun; verifies REQ-3D2B3633482A2AD8E71F-R195-01).** NE-03: mediumA,g1,occupantX span[8,16) active positive; same offset successor Y in g2, old X rejected. ScopeB with identical X/span also refuses. Unknown inventory no inferred absence. NotRun.

**Design handoff disposition:** Scoped pure locator candidate.

**Remaining gate:** Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-native/src/page_id.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): NATIVE-EXTENT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3D2B3633482A2AD8E71F-R196-01.** Preserve exact approved role crates/samueldb-storage-native/src/page_id.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3D2B3633482A2AD8E71F-R196-01 (NotRun; verifies REQ-3D2B3633482A2AD8E71F-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-native/src/page_id.contract.md membership and scope NATIVE-EXTENT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — Scoped synthetic native implementation

**REQ-3D2B3633482A2AD8E71F-R222-01.** The exact synthetic locator is all identity, generation, occupant, span, medium size and fixed page-fixture role. Only an Active row of the admitted immutable original ledger yields an opaque borrowed locator; matching successor offset alone is not sufficient.

**TEST-3D2B3633482A2AD8E71F-R222-01 (verifies REQ-3D2B3633482A2AD8E71F-R222-01).** NE-03 rejects wrong generation and foreign medium, retired old locator fails after new occupant at same offset. Local verification evidence is recorded separately; actual host, durable and production qualification remain NotRun.
