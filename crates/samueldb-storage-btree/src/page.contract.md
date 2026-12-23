---
document_id: "SDB-DOC-822F034B273B3A6D3B17"
title: "Rust contract: crates/samueldb-storage-btree/src/page.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-btree/src/page.rs"
contract_level: 4
design_path: "crates/samueldb-storage-btree/src/page.contract.md"
implementation_path: "crates/samueldb-storage-btree/src/page.rs"
parent_contract: "docs/implementation/crates/storage-btree.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-822F034B273B3A6D3B17-813FFB0E44","REQ-822F034B273B3A6D3B17-6D2BA34116","REQ-822F034B273B3A6D3B17-R153-01","REQ-822F034B273B3A6D3B17-R153-02","REQ-822F034B273B3A6D3B17-R193-01","REQ-822F034B273B3A6D3B17-R195-01","REQ-822F034B273B3A6D3B17-R196-01"]
test_ids: ["TEST-822F034B273B3A6D3B17-A2E94225D0","TEST-822F034B273B3A6D3B17-E3641F06A0","TEST-822F034B273B3A6D3B17-83E15902D6","TEST-822F034B273B3A6D3B17-R153-01","TEST-822F034B273B3A6D3B17-R153-02","TEST-822F034B273B3A6D3B17-R193-01","TEST-822F034B273B3A6D3B17-R195-01","TEST-822F034B273B3A6D3B17-R196-01"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "2b06494db300997759cb23c69ca1e9935bedc1a3b4837bf41e07b188e794b42f"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c4686169efc6cdc325ca272e59aa00069cd6d6d36be9f10ebee493d644e88127"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-822F034B273B3A6D3B17-813FFB0E44","REQ-822F034B273B3A6D3B17-6D2BA34116"],"dependency":["TEST-822F034B273B3A6D3B17-83E15902D6"],"verification":["TEST-822F034B273B3A6D3B17-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-822F034B273B3A6D3B17-R153-01","test":"TEST-822F034B273B3A6D3B17-R153-01","status":"NotRun"},{"requirement":"REQ-822F034B273B3A6D3B17-R153-02","test":"TEST-822F034B273B3A6D3B17-R153-02","status":"NotRun"},{"requirement":"REQ-822F034B273B3A6D3B17-R193-01","test":"TEST-822F034B273B3A6D3B17-R193-01","status":"NotRun"},{"requirement":"REQ-822F034B273B3A6D3B17-R195-01","test":"TEST-822F034B273B3A6D3B17-R195-01","status":"NotRun"},{"requirement":"REQ-822F034B273B3A6D3B17-R196-01","test":"TEST-822F034B273B3A6D3B17-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["BT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-btree/src/page.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-btree/src/page.rs` · **Owner:** [storage-btree authority](../../../docs/implementation/crates/storage-btree.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded region of typed records plus expected generation → layout fragment or verified decoded range

This file operates inside the storage-btree boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check offsets/ordinal/typed representation and build privately before activation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/ResourceExhausted on invalid boundary; never truncate committed visible bytes

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Near maximum/padded malformed length safely refuses without excessive allocation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Validate checked slot arithmetic, containment and no overlapping slot extents unless the exact qualified format permits sharing. Both slots individually in bounds does not excuse overlap; compare page generation with its authoritative reference, not with a guessed logical snapshot.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Page validation takes bounded bytes and exact authoritative generation. Check directory extents and required ownership metadata before decoding values, then verify full layout, with temporary charges released on any malformed slot. Fixture last slot whose end equals the permitted payload boundary can be valid; a one-byte overflow or a partial validity result cannot qualify that page or new root.

## Paired interface R091 · H05

[Integration rule H05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h05) · [Counterpart](../../../crates/samueldb-storage-btree/src/node.contract.md).

H05 producer to storage-btree/src/node: deliver verified bounded page layout facts with exact scoped page generation/identity; slot range, extent and overlap validity precede logical node decoding. Preserve only owned necessary buffer until typed consumer drains it. Fixture individually in-bounds overlapping extents fail layout even when child separators, if read, look sorted.

## Implementation acceptance R096-STORAGE-17

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate SLOT-EXTENT-FAULT: hold exact declared page size while modifying two slot entries to overlap, with otherwise valid local checksum and key candidates. Layout verification must refuse prior to node interpretation; nonoverlapping slots exactly ending at admitted payload limit succeed. Resource charge failure halfway through directory inspection returns no partial page and cannot alter committed page bytes.

## End-to-end schedule R099-S04-1

[Implementation schedule S04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s04) · [Step 2](../../../crates/samueldb-storage-btree/src/node.contract.md#end-to-end-schedule-r099-s04-2) · [Step 3](../../../crates/samueldb-storage-btree/src/cursor.contract.md#end-to-end-schedule-r099-s04-3). Documentary acceptance only; not executed.

S04 layout proof, phase 1: build an optional B-tree range fixture with two immutable leaf pages, then produce a replacement parent page with exact valid offsets/slots. Negative page has nonoverlapping checked layout too, yet deliberately describes wrong child link. Both can pass physical page syntax; layout evidence carries identity and scope to node verification, not topology approval. Release failed layout allocations on independent bounds fault without freeing roots.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: optional B-tree layout target receives independently generated same-size good and overlapping-slot pages with locally valid checksum. Capture checked slot bounds, private space debit and page handoff count. Overlap must fail before logical node interpretation; qualified control yields exact slot extent including boundary-equal final byte terminus. Read of overwritten/partial bytes or slot-grant leak on refusal blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: optional B-tree page work begins with bounded exact bytes and scope from existing StoragePort plus pinned format/encoding policy. Decode and check directory, extents and local identity privately, then pass layout-verified handle and declared node kind to node verifier. Do not create new core/catalog dependency. Valid page checksum cannot admit routing topology; missing boundary/identity or unqualified layout refuses instead of accepting truncated slots.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: exact validated nonoverlapping slot layout supplies typed private entries to node verifier, not proof of range topology/publication. Slot bounds overflow or incompatible extent rejects page and releases unowned decode memory; do not expose stale buffer or apparently valid partial keys. Owning provider can re-read same authorized immutable identity if source access recovered, not substitute convenient sibling bytes.

## Master clause reconciliation R119 M39-082

[Pinned master clause M39-082](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2569-L2569) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-082). Reviewed-partial; design only, runtime NotRun.

Build optional page acceptance around ownership of exact required extents, not just validation of every entry separately. A directory containing two distinct entries for overlapping physical bytes must quote registered shared representation if supported, otherwise reject before node traversal. Fixture both ordinal/offset arithmetic fit individually but combined coverage violates layout; no repair through in-place rewriting or wider provider bounds.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later optional B-tree layout verifier accepts only bounded exact page identity and validated directory/slot extents under the qualified page layout. Overlap, cycle evidence at later node check or unsupported required representation keeps page from contributing to accepted traversal. Retain expected root protection and requalify exact immutable member independently of readable adjacent bytes; structural layout alone does not activate topology or install root.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: physical layout validation uses bounded qualified StoragePort bytes, encoding and resource primitives (platform only through approved owner operations where needed). Do not require transaction or query membership to check slot overlap, or turn valid layout into logical topology/visibility. Missing expected identity, bad extent or corrupt directory stops node handoff without replacing it with nearby readable bytes.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BTREE-OVERLAP-EXACT-EXTENTS, NotRun: two independently prepared same-size pages have locally valid checksums, but negative has two individually in-bounds slots overlapping; control ends final nonoverlapping slot exactly at permitted boundary. Expected bounded layout refusal before value/node handoff. Reviewer retains precise extent worksheet, read/decode resource trace and zero partial commit/auto-repair outcomes on failure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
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
| REQ-822F034B273B3A6D3B17-813FFB0E44 | 12 | requirement_group |
| REQ-822F034B273B3A6D3B17-6D2BA34116 | 17 | requirement_group |
| TEST-822F034B273B3A6D3B17-A2E94225D0 | 22 | evidence_group |
| TEST-822F034B273B3A6D3B17-E3641F06A0 | 55 | evidence_group |
| TEST-822F034B273B3A6D3B17-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-btree.md](../../../docs/implementation/crates/storage-btree.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Page validation takes bounded bytes and exact authoritative generation. Check directory extents and required ownership metadata before decoding values, then verify full layout, with temporary charges released on any malformed slot. Fixture last slot whose end equals the permitted payload boundary can be valid; a one-byte overflow or a partial validity result cannot qualify that page or new root. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check offsets/ordinal/typed representation and build privately before activation; existing IDs REQ-822F034B273B3A6D3B17-813FFB0E44, REQ-822F034B273B3A6D3B17-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Dependency check: physical layout validation uses bounded qualified StoragePort bytes, encoding and resource primitives (platform only through approved owner operations where needed). Do not require transaction or query membership to check slot overlap, or turn valid layout into logical topology/visibility. Missing expected identity, bad extent or corrupt directory stops node handoff without replacing it with nearby readable bytes.; existing IDs TEST-822F034B273B3A6D3B17-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Failure decision: exact validated nonoverlapping slot layout supplies typed private entries to node verifier, not proof of range topology/publication. Slot bounds overflow or incompatible extent rejects page and releases unowned decode memory; do not expose stale buffer or apparently valid partial keys. Owning provider can re-read same authorized immutable identity if source access recovered, not substitute convenient sibling bytes. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet BTREE-OVERLAP-EXACT-EXTENTS, NotRun: two independently prepared same-size pages have locally valid checksums, but negative has two individually in-bounds slots overlapping; control ends final nonoverlapping slot exactly at permitted boundary. Expected bounded layout refusal before value/node handoff. Reviewer retains precise extent worksheet, read/decode resource trace and zero partial commit/auto-repair outcomes on failure.; existing IDs TEST-822F034B273B3A6D3B17-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-822F034B273B3A6D3B17-813FFB0E44, REQ-822F034B273B3A6D3B17-6D2BA34116 and existing verification identifiers TEST-822F034B273B3A6D3B17-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded byte extent and reference generation to verified structural page entries.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [node.contract.md](node.contract.md) · [tree.contract.md](tree.contract.md).

### Normative behaviour and paired acceptance

**REQ-822F034B273B3A6D3B17-R153-01.** Page decode MUST use checked offset addition and reject forbidden overlap.

**TEST-822F034B273B3A6D3B17-R153-01 (NotRun; verifies REQ-822F034B273B3A6D3B17-R153-01).** NotRun — Slots (offset 12,len 9) and (offset 20,len 4) overlap; decode fails before handing entries to node.

**REQ-822F034B273B3A6D3B17-R153-02.** Page decode MUST not substitute another generation when expected reference differs.

**TEST-822F034B273B3A6D3B17-R153-02 (NotRun; verifies REQ-822F034B273B3A6D3B17-R153-02).** NotRun — Request page identity P/g4 and present structurally valid P/g5 bytes; reject, not repaired by layout match.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Page parsing uses checked bounded offsets, exact expected generation and selected layout registry. Validate region ownership before constructing decoded views; overlapping or out-of-range regions never produce partial entries. Confirm the entire declared extent and release only page-owned scratch when decode stops; never zero-fill absent bytes.

For candidate layout validation, a declared subregion (offset o, length l) is inside admitted extent N only if o ≤ N and l ≤ N−o before computing endpoint o+l. Store validated intervals in existing checked bounded private metadata; compare ownership-defined forbidden overlap using half-open [o,o+l). Disjoint adjacent regions ending/starting at e do not overlap; zero-length region role legality remains layout-owned. Do not use cast truncation or sum of lengths to establish coverage.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [node.contract.md](node.contract.md) · [page.contract.md](../../samueldb-storage-native/src/page.contract.md).

**REQ-822F034B273B3A6D3B17-R193-01.** B-tree page MUST NOT expose any entry view until checked region extent and exact expected generation are verified together. Any candidate region arithmetic MUST use checked subtraction-bounds before endpoint plus compare ownership-defined interval overlap.

**TEST-822F034B273B3A6D3B17-R193-01 (NotRun; verifies REQ-822F034B273B3A6D3B17-R193-01).** Admit 64-byte extent: one region offset 60 length 8 and another valid region at start. Refuse whole decode before exposing either entry. For exact extent, substitute byte-identical page from different generation and refuse identity mismatch. Under N=64, [56,64) and [48,56) are adjacent, not overlapping; [55,57) overlaps both; o=65 rejected before subtraction; at maximum representable N, o=N and l=1 reject before addition.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### BT-V1 private frame (volatile fixture, not public storage format)
Key and value are explicitly synthetic u64 numeric scalars, not encoded catalog rows, arithmetic types or arbitrary Value comparator. Only admitted integer domain ascending mathematical u64 order; no implicit signed, text or byte-domain adaptation. Page frame exactly [ASCII BTV1 four octets][kind:u8, 0 leaf/1 branch][3 zero reserved][generation:u64 BE nonzero][ordinal:u64 BE][count:u64 BE], header 32 bytes. Follow with count records of 16 bytes each, all integers big endian: leaf key/value, branch first-child-key/child-ordinal. No trailing bytes, padding or embedded checksum; private in-memory frame owner supplies immutable original capture, independent generation/ordinal and slot extent, not durable/data integrity proof. Existing public checksum/format/provider requirements unaffected. Empty root leaf allowed, other leaf nonempty; branch count>=2. Selected frame bound P admitted per attempt; K=floor((P−32)/16) checked only when P≥32, require K≥3 (minimum useful branch shape, not semantic count ceiling), count≤K and exact 32+16count via checked mul/add/subtraction and host conversion. Reject unknown tag, nonzero reserved, wrong identity, undersized/oversized extent or key order. Decode by borrowed checked spans, no copied frame header/payload, retain original backing until drain. Encode each private page into preheld exact measured capacity, no reallocation or partial view. Fixture layout only, no native/F1 mode or persisted compatibility claim.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [node.contract.md](node.contract.md) · [tree.contract.md](tree.contract.md).

**REQ-822F034B273B3A6D3B17-R195-01.** BT-V1 codec MUST prove exact original frame identity, checked extent and canonical fixed-width fields before any entry view; unsupported/wrong mode refuses before parsing.

**TEST-822F034B273B3A6D3B17-R195-01 (NotRun; verifies REQ-822F034B273B3A6D3B17-R195-01).** BT-01: generation1 ordinal0 leaf count1 key2 value9 = exact 48-byte frame; 32+16=48. Verify header BTV1/00/000000/0000000000000001/0000000000000000/0000000000000001 and record 0000000000000002/0000000000000009. Truncate/add one byte, nonzero reserved or generation swap: no view. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-btree/src/page.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): BT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-822F034B273B3A6D3B17-R196-01.** Preserve exact approved role crates/samueldb-storage-btree/src/page.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-822F034B273B3A6D3B17-R196-01 (NotRun; verifies REQ-822F034B273B3A6D3B17-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-btree/src/page.contract.md membership and scope BT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-822F034B273B3A6D3B17-R234-01.** Exact BTV1 header and fixed scalar records, allocated and charged before fill, complete canonical frame identity and order validated. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-822F034B273B3A6D3B17-R234-01 (NotRun in design; verifies REQ-822F034B273B3A6D3B17-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
