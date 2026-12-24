---
document_id: "SDB-DOC-14E63900DE57F81C985B"
title: "Rust contract: crates/samueldb-storage-btree/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-btree/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-storage-btree/src/lib.contract.md"
implementation_path: "crates/samueldb-storage-btree/src/lib.rs"
parent_contract: "docs/implementation/crates/storage-btree.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-14E63900DE57F81C985B-813FFB0E44","REQ-14E63900DE57F81C985B-6D2BA34116","REQ-14E63900DE57F81C985B-R153-01","REQ-14E63900DE57F81C985B-R153-02","REQ-14E63900DE57F81C985B-R193-01","REQ-14E63900DE57F81C985B-R195-01","REQ-14E63900DE57F81C985B-R196-01"]
test_ids: ["TEST-14E63900DE57F81C985B-A2E94225D0","TEST-14E63900DE57F81C985B-E3641F06A0","TEST-14E63900DE57F81C985B-83E15902D6","TEST-14E63900DE57F81C985B-R153-01","TEST-14E63900DE57F81C985B-R153-02","TEST-14E63900DE57F81C985B-R193-01","TEST-14E63900DE57F81C985B-R195-01","TEST-14E63900DE57F81C985B-R196-01"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "e8dc48f59808e84271e472e5e637a46063163d8556bc7c99f5142ac6315526a2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9bce460f3619fdf5d86dfe9e4e0e5606a0e9c4f2d6a8b755df2cb6c3ddaed66e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-14E63900DE57F81C985B-813FFB0E44","REQ-14E63900DE57F81C985B-6D2BA34116"],"dependency":["TEST-14E63900DE57F81C985B-83E15902D6"],"verification":["TEST-14E63900DE57F81C985B-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-14E63900DE57F81C985B-R153-01","test":"TEST-14E63900DE57F81C985B-R153-01","status":"NotRun"},{"requirement":"REQ-14E63900DE57F81C985B-R153-02","test":"TEST-14E63900DE57F81C985B-R153-02","status":"NotRun"},{"requirement":"REQ-14E63900DE57F81C985B-R193-01","test":"TEST-14E63900DE57F81C985B-R193-01","status":"NotRun"},{"requirement":"REQ-14E63900DE57F81C985B-R195-01","test":"TEST-14E63900DE57F81C985B-R195-01","status":"NotRun"},{"requirement":"REQ-14E63900DE57F81C985B-R196-01","test":"TEST-14E63900DE57F81C985B-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["BT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-btree/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-btree/src/lib.rs` · **Owner:** [storage-btree authority](../../../docs/implementation/crates/storage-btree.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the storage-btree boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for storage-btree; bind declared sibling modules (cursor, engine, node, page, tree), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Provider façades preserve proof and format boundaries (R082)

Expose PageTree, PageId, PageRoot and RangeCursor at the nominated provider boundary; PageId/decoded PageRoot descriptions are references, not owned pin or publication evidence. Cursor construction must pass through qualified root admission and retain a counted root dependency. An externally decoded identifier from a prior generation cannot be converted directly into a current page access even when its slot number is unchanged.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Export PageTree, PageId, PageRoot and RangeCursor at the owned boundary with opaque pin-bearing cursors and no raw mutation or trusted-root shortcuts. Bind user-supplied references to scope and comparator before resolving. Drain active borrowers before dropping pin. Fixture plain decoded PageId does not qualify a PageRoot or direct file mutation, even when it names a physically readable extent.

## Paired interface R092 · P03

[Integration rule P03](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p03) · [Counterpart](../../../crates/samueldb-storage-api/src/lib.contract.md).

P03 provider counterpart to storage-api/src/lib: route PageTree, PageRoot, PageId and RangeCursor according to one qualified profile without exposing raw node mutation or root-publish shortcuts. Keep provider-owned page handles private and transfer counted authority only through its admitted port. Fixture known PageId is legal reference data yet cannot validate as a live root pin, qualified writer fence, or physical barrier receipt.

## Implementation acceptance R097-STORAGE-14

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ROOT-RAII-PUBLIC-SURFACE: create public handle to admitted immutable root; derive bounded cursor and close root owner while cursor has child borrower. Existing qualifying borrower may drain under its original pin, but structural PageId copied out of façade cannot re-admit new work or authorize mutation. A named qualified same-generation operation still succeeds through the supported port. Count final release once after all child work.

## End-to-end schedule R100-S04-3

[Implementation schedule S04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s04) · [Step 1](../../../crates/samueldb-storage-btree/src/tree.contract.md#end-to-end-schedule-r100-s04-1) · [Step 2](../../../crates/samueldb-storage-btree/src/engine.contract.md#end-to-end-schedule-r100-s04-2). Documentary acceptance only; not executed.

S04 consumer operation, phase 3: ask façade for counted RangeCursor over admitted R1 and new cursor against authorized published control root as applicable. R1 reader retains original ordered view; fault R2 pointer cannot be converted into admitted PageRoot or cursor bypassing engine. Close stalled old child read and verify final root charge drops only after drain; typed root references alone do not grant fresh lifetime or durability.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: build minimal and independently authorized optional B-tree public feature sets. External fixture may pass untrusted raw PageId but cannot construct counted PageRoot/RangeCursor or stage through unchecked mutator solely using it. Record admitted root identity and lookup/refusal traces without exposing raw files. Public shortcut, implicit provider activation or stale pin released on failed conversion blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: publish planned PageTree/PageId/PageRoot/RangeCursor surface only after private page/node/tree machinery and qualified StoragePort/comparator inputs are defined. Keep decoded IDs descriptive and hide real owned pins and mutation helpers from untrusted callers until qualification. Failed root admission is not a provider-discovery operation; release private cursor state on refusal without reinterpreting prior generation references.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A qualified comparator and exact pinned root can open a scoped point or ordered range path. If comparator/root identity or a required page check fails, refuse or quarantine within existing rules rather than returning absent or walking another root. Close only cursor-private buffers and pins; a retry requires independently verified matching root and role, not a scan over another generation.

## Master clause reconciliation R120 M39-080

[Pinned master clause M39-080](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2567-L2567) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-080). Reviewed-partial; design only, runtime NotRun.

At its planned Storage API boundary, represent optional B-tree IDs and image descriptions as references, not independently forgeable ownership/qualification. A caller can supply a bounded request and qualified StoragePort context, but trusted counted root and traversal evidence must come from admitted provider. Reverse dependency from generic storage APIs to optional B-tree helpers is not needed; no raw mutation facade or bypass of typed proof.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional B-tree/B+tree façade exposes descriptive PageId and scoped owner-qualified handles separately; imports or verified layout do not enable a runtime provider or public root installation. Unsupported profile or missing counted root/fence proof leaves that operation disabled. Requalify concrete provider under named semantics, yielding only supported read/write roles, never implicit D1C replacement or durable promise.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: PageTree/PageId/PageRoot/RangeCursor surface wraps only approved StoragePort/encoding/platform/resource contract use; no re-export of physical backend handles, query, catalog or logical transaction authority. Root-bound permits only through owner-approved pinned context. Build/profile exposure alone confers no startup or mutation, and stale references cannot construct a live cursor.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BTREE-REQUEST-NOT-ROOT-PROOF, NotRun: external fixture obtains public PageId from same-looking layout, attempts to use it as PageRoot or RangeCursor proof, then runs qualified matching owner context control. Expected rejection without physical mutation or silent provider activation; admitted control uses exact pin. Reviewer keeps compile-boundary expectation and scoped observed operation/pin inventory, not an implication that optional provider is enabled.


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
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L27: Provider façades preserve proof and format boundaries (R082) | Review section |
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
| REQ-14E63900DE57F81C985B-813FFB0E44 | 12 | requirement_group |
| REQ-14E63900DE57F81C985B-6D2BA34116 | 17 | requirement_group |
| TEST-14E63900DE57F81C985B-A2E94225D0 | 22 | evidence_group |
| TEST-14E63900DE57F81C985B-E3641F06A0 | 55 | evidence_group |
| TEST-14E63900DE57F81C985B-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-btree.md](../../../docs/implementation/crates/storage-btree.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Export PageTree, PageId, PageRoot and RangeCursor at the owned boundary with opaque pin-bearing cursors and no raw mutation or trusted-root shortcuts. Bind user-supplied references to scope and comparator before resolving. Drain active borrowers before dropping pin. Fixture plain decoded PageId does not qualify a PageRoot or direct file mutation, even when it names a physically readable extent. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for storage-btree; bind declared sibling modules (cursor, engine, node, page, tree), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-14E63900DE57F81C985B-813FFB0E44, REQ-14E63900DE57F81C985B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Dependency boundary: PageTree/PageId/PageRoot/RangeCursor surface wraps only approved StoragePort/encoding/platform/resource contract use; no re-export of physical backend handles, query, catalog or logical transaction authority. Root-bound permits only through owner-approved pinned context. Build/profile exposure alone confers no startup or mutation, and stale references cannot construct a live cursor.; existing IDs TEST-14E63900DE57F81C985B-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A qualified comparator and exact pinned root can open a scoped point or ordered range path. If comparator/root identity or a required page check fails, refuse or quarantine within existing rules rather than returning absent or walking another root. Close only cursor-private buffers and pins; a retry requires independently verified matching root and role, not a scan over another generation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet BTREE-REQUEST-NOT-ROOT-PROOF, NotRun: external fixture obtains public PageId from same-looking layout, attempts to use it as PageRoot or RangeCursor proof, then runs qualified matching owner context control. Expected rejection without physical mutation or silent provider activation; admitted control uses exact pin. Reviewer keeps compile-boundary expectation and scoped observed operation/pin inventory, not an implication that optional provider is enabled.; existing IDs TEST-14E63900DE57F81C985B-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-14E63900DE57F81C985B-813FFB0E44, REQ-14E63900DE57F81C985B-6D2BA34116 and existing verification identifiers TEST-14E63900DE57F81C985B-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

B-tree namespace exposing declared page/tree/range contracts without import effects.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [engine.contract.md](engine.contract.md) · [tree.contract.md](tree.contract.md).

### Normative behaviour and paired acceptance

**REQ-14E63900DE57F81C985B-R153-01.** Façade MUST NOT open pages or select a root merely when imported.

**TEST-14E63900DE57F81C985B-R153-01 (NotRun; verifies REQ-14E63900DE57F81C985B-R153-01).** NotRun — Minimal target imports B-tree with no mounted storage; instrumentation records zero page reads.

**REQ-14E63900DE57F81C985B-R153-02.** Façade MUST gate root mutation behind qualified owner path.

**TEST-14E63900DE57F81C985B-R153-02 (NotRun; verifies REQ-14E63900DE57F81C985B-R153-02).** NotRun — Use PageRoot declaration from unsupported F48 profile and verify no writer handle can be obtained.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep read cursor and owner mutation proposal boundaries distinct at facade import. Expose provider capability only through exact qualified composition; no implicit root selection or hidden comparator. Child modules may supply private page/node validation but do not export unrestricted byte mutation.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-14E63900DE57F81C985B-R193-01.** B-tree facade MUST refuse incompatible comparator/profile before constructing a traversal or mutation capability.

**TEST-14E63900DE57F81C985B-R193-01 (NotRun; verifies REQ-14E63900DE57F81C985B-R193-01).** Import facade with provider unselected; query capabilities, then request cursor using independently unavailable comparator. No page opens or root selection on import/inspection; no mutation authority or fallback comparator.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### BT-V1 exact library surface
Default-off isolated pure reference role set lib/tree/node/page/cursor/engine, Resource/Error only. Export narrow opaque verified fixture tree/candidate and read/edit request/results (logical labels not ABI), not unchecked constructors or mutable page/ordinal writer. Page validation and proof tables remain private; caller cannot forge a verified tree by passing bytes or a generation label. Refusal ends unsupported wider provider mode; positive scope is fully functional checked page codec, rooted proof, point/range and immutable edit rebuild within the exact u64 fixture domain. No public B-tree storage interface, database snapshot creation, durability or logical transaction truth implied. In-crate same-source tests use immutable synthetic pages and independent expectations. Source not written.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [engine.contract.md](engine.contract.md) · [page.contract.md](page.contract.md).

**REQ-14E63900DE57F81C985B-R195-01.** BT-V1 library MUST expose positive verified reference lookup/edit only under explicit isolated profile without widening authority or allowing unchecked fixture proof construction.

**TEST-14E63900DE57F81C985B-R195-01 (NotRun; verifies REQ-14E63900DE57F81C985B-R195-01).** BT-06: import default/no selector inert, then explicitly selected private fixture reads/builds expected result and attempts forge root by unverified same generation bytes; only validated candidate eligible. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-btree/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): BT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-14E63900DE57F81C985B-R196-01.** Preserve exact approved role crates/samueldb-storage-btree/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-14E63900DE57F81C985B-R196-01 (NotRun; verifies REQ-14E63900DE57F81C985B-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-btree/src/lib.contract.md membership and scope BT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-14E63900DE57F81C985B-R234-01.** Default-off BT-V1 facade admits opaque native-independent complete source and private candidate, Resource/Error only. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-14E63900DE57F81C985B-R234-01 (NotRun in design; verifies REQ-14E63900DE57F81C985B-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
