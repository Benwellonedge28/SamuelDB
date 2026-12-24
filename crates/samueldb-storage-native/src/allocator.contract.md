---
document_id: "SDB-DOC-B08B44868B9F1C16E9AB"
title: "Rust contract: crates/samueldb-storage-native/src/allocator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/allocator.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/allocator.contract.md"
implementation_path: "crates/samueldb-storage-native/src/allocator.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B08B44868B9F1C16E9AB-813FFB0E44","REQ-B08B44868B9F1C16E9AB-6D2BA34116","REQ-B08B44868B9F1C16E9AB-R151-01","REQ-B08B44868B9F1C16E9AB-R151-02","REQ-B08B44868B9F1C16E9AB-R160-01","REQ-B08B44868B9F1C16E9AB-R163-01","REQ-B08B44868B9F1C16E9AB-R224-01"]
test_ids: ["TEST-B08B44868B9F1C16E9AB-A2E94225D0","TEST-B08B44868B9F1C16E9AB-054E306228","TEST-B08B44868B9F1C16E9AB-988B5DEC8E","TEST-B08B44868B9F1C16E9AB-R151-01","TEST-B08B44868B9F1C16E9AB-R151-02","TEST-B08B44868B9F1C16E9AB-R160-01","TEST-B08B44868B9F1C16E9AB-R163-01","TEST-B08B44868B9F1C16E9AB-R224-01"]
referenced_requirement_ids: ["F09","F10","F22","P099"]
prior_document_sha256: "1e4f8c57210a8ee4c7017cbcab6c1323fb2fd5d3f91f63a23946bafd38f522be"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "97c51a0b6a1625ed8880dbc594575085932f350b964874fffbdf48c5fdf81d4e"
paired_requirement_tests: [{"requirement":"REQ-B08B44868B9F1C16E9AB-R151-01","test":"TEST-B08B44868B9F1C16E9AB-R151-01","status":"NotRun"},{"requirement":"REQ-B08B44868B9F1C16E9AB-R151-02","test":"TEST-B08B44868B9F1C16E9AB-R151-02","status":"NotRun"},{"requirement":"REQ-B08B44868B9F1C16E9AB-R160-01","test":"TEST-B08B44868B9F1C16E9AB-R160-01","status":"NotRun"},{"requirement":"REQ-B08B44868B9F1C16E9AB-R163-01","test":"TEST-B08B44868B9F1C16E9AB-R163-01","status":"NotRun"},{"requirement":"REQ-B08B44868B9F1C16E9AB-R224-01","test":"TEST-B08B44868B9F1C16E9AB-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-native/src/allocator.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/allocator.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested encoded length and granted reservation produce an owned object/range lease.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check every offset and charge, granting nonoverlapping ranges only under qualified authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
NoSpace or ResourceExhausted leaves no partially reserved range.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Request one byte beyond grant and show unchanged accounting and allocation state.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Compute checked alignment, end and total resource charge before reserving. Padding can cause a refusal even when payload fits. Quarantine unresolved I/O or publication ranges so they cannot be recycled upon ordinary drop.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M39-085](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-085), [M39-092](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-092).

Budget and reserve the actual allocation cost including existing format alignment/framing, using checked offsets prior to reserving an extent under scoped authority. Fixture with sufficient payload bytes but insufficient padding/overhead declines before granting ownership. A lease whose stage might be published remains charged until the exact operation is resolved; no new reuse mechanism or byte changes.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Allocation request takes exact scope, extent need, alignment and owner grant. Check alignment overhead and numeric end, reserve one eligible extent under generation fence, then attach it to private stage ownership. Do not return an extent held by uncertain publication to reusable space. Fixture alignment overflow leaves capacity unchanged even when unaligned payload alone fits remaining quota.

## Paired interface R092 · P05

[Integration rule P05](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p05) · [Counterpart](../../../crates/samueldb-storage-native/src/lib.contract.md).

P05 producer to storage-native/src/lib private staging boundary: allocation grants a bounded exact extent and owned lease under current generation; it does not expose a writable object reference to callers or imply bytes published. Reserve checked padding and extent before returning ownership. Retain uncertain installed leases pending resolution; never credit these a second time on handle drop. Fixture requested payload fits without alignment but complete aligned allocation exceeds available credit, so no lease or partial object is returned.

## Implementation acceptance R094-STORAGE-03

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate RESERVE-EXACT: calculate checked extent/alignment and compare scoped eligibility, then atomically acquire the accounted range. Interleave two requests both fitting the last aligned extent; only one may obtain the lease. Refused request changes neither charged bytes nor free ownership, and after an ambiguous mutation only owner Resolve—not lease drop—can establish reuse. Test one exactly aligned fit and one request whose one-byte expansion crosses available space.

## End-to-end schedule R100-S02-1

[Implementation schedule S02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s02) · [Step 2](../../../crates/samueldb-storage-api/src/batch.contract.md#end-to-end-schedule-r100-s02-2) · [Step 3](../../../crates/samueldb-storage-api/src/transaction.contract.md#end-to-end-schedule-r100-s02-3). Documentary acceptance only; not executed.

S02 resource reservation, phase 1: in existing qualified native staged-write path, plan N exact bounded items including alignment/physical extent and attempt identity A. Control exact grant for planned extents allocates private leases; fault consumes final alignment byte so last item cannot be reserved. No ungranted extent or visible root changes. Earlier leases remain privately scoped and release on proved no-handoff drain; stage set is not complete.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: native provider reservation fixture records requested bytes, checked alignment, owning generation, independently tracked capacity and scoped placement intervals. Script two allocations competing for one qualified exact extent plus overflow in alignment. Any partial/overlapping success, release of uncertain possible publication or double credit under duplicated receipt blocks. Control stages exact aligned grant, draining isolated ownership on definite failure.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: native allocation requires existing resource-ledger grants, qualified provider medium and exact layout charges from checked type widths before choosing an eligible extent. Issue an owned lease only to private native staging, using current ancestry/retirement evidence provided by the physical owner. No directory-based reclamation or durable claim from capacity availability. Unknown stage/publish keeps protected lease charged until owning authority resolves.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: checked need plus proven reuse eligibility and current grant can reserve one exact extent; insufficient or overflowing alignment refuses before modifying free-set accounting. Uncertain installation keeps exact extent charged until owner Resolve; stale slot close cannot credit a replacement lease. Retry uses scoped fresh grant only for known no-effect refusal, while unresolved attempt cannot reallocate its held bytes.

## Master clause reconciliation R117 M12-007

[Pinned master clause M12-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L617-L617) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-007). Reviewed-partial; design only, runtime NotRun.

When a candidate lease reserves a padded extent, track required charge against that exact lease through its verified reclamation, not against only bytes physically touched. A short write does not release its untouched tail while the reservation may still define the admitted object range. Restore quota only through matched shrink/retire evidence from physical owner; confirm tested exact-fit and padding-overflow controls do not duplicate credit under repeated cleanup.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: qualified synthetic D1C allocator reserves only exact aligned extent, present scope grant and verified eligibility for unused location/reuse under current ownership. Overflow or failed coverage leaves no partial reservation; uncertain stage ownership keeps extents charged and non-reusable. Requalify exact original publication/removal result before refund or reuse, never infer reclaim from pathname disappearance or file capacity.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: native allocator may consume resource-owned capacity, qualified storage-api/platform facts and approved layout information. Pin/retirement facts arrive as scoped owner evidence, not by importing MVCC, checkpoint or backup to infer old roots gone. Incomplete eligibility or uncertain adoption retains charged leases and denies reuse; transient shortage never authorizes arbitrary raw filesystem allocation.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet ALIGNED-EXTENT-COMPARE, NotRun: create exact remaining-aligned-capacity fixture with two competing requests and a payload fitting only without padding. Independent interval ledger expects one checked nonoverlapping lease, padding failure with no private leak, and charged uncertainty on lost installation. Reviewer verifies stale removal callback cannot release replacement occupant or credit an extent twice.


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
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B08B44868B9F1C16E9AB-813FFB0E44 | 12 | requirement_group |
| REQ-B08B44868B9F1C16E9AB-6D2BA34116 | 17 | requirement_group |
| TEST-B08B44868B9F1C16E9AB-A2E94225D0 | 22 | evidence_group |
| TEST-B08B44868B9F1C16E9AB-054E306228 | 61 | evidence_group |
| TEST-B08B44868B9F1C16E9AB-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume exact scoped extent need, alignment, current owner/resource grant and detached eligibility; return one private owned non-overlapping range lease, not file access or a logical receipt.

Controlling and related design paths: [free_space.contract.md](free_space.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

### Normative behaviour and paired verification

**REQ-B08B44868B9F1C16E9AB-R151-01.** MUST compute checked aligned start, exclusive end and full overhead before charging; validate current generation and detached availability atomically, and reserve exact eligible capacity with no partial hold on refusal.

**TEST-B08B44868B9F1C16E9AB-R151-01 (NotRun; verifies REQ-B08B44868B9F1C16E9AB-R151-01).** Given free interval [5,16), alignment 8, payload length 9: aligned [8,17) does not fit. Refuse without altering free-set or charge; an admitted request 8 uses [8,16) only, and a competing overlapping request cannot win (NotRun).

**REQ-B08B44868B9F1C16E9AB-R151-02.** MUST keep a possibly installed extent charged and unavailable until owner resolves original attempt; cleanup compares exact ownership generation/identity, and stale handle cannot credit a successor or authorize unknown reuse.

**TEST-B08B44868B9F1C16E9AB-R151-02 (NotRun; verifies REQ-B08B44868B9F1C16E9AB-R151-02).** Lose installation reply for lease A at [8,16), attempt same-range request B: refuse pending resolution; after owner proves detached and actual removal, release A once then allow B under new generation. Late A drop cannot refund B (NotRun).

### Applicability and open decisions

Only physical allocation for qualified native lane; G1-V memory has no file lease; no independent retention, commit, quota or logical retirement ownership.

**Open before D4:** Provider allocation and safe cleanup primitives, checked representation and deterministic concurrency proof remain target/profile-specific.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-B08B44868B9F1C16E9AB-R160-01.** Native allocator MUST NOT generate user ObjectIDs from physical extent, filename, maximum live ID, or reusable free space. Uncertain extent cleanup cannot undo a verified identity reservation.

**TEST-B08B44868B9F1C16E9AB-R160-01 (NotRun; verifies REQ-B08B44868B9F1C16E9AB-R160-01).** NotRun: Burn ObjectID 2 then abandon its private staged extent. After qualified removal the extent may become reusable; ObjectID 2 never does.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Logical ID1 burn/coverage, physical space recycling and protected owner reservation are independent. Neither reader readiness nor context acceptance can create an allocation proof or grant reuse. A future handshake must retain original identity and coverage through the independently authorized replay and restore owners.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md).

**REQ-B08B44868B9F1C16E9AB-R163-01.** Allocator MUST NOT initialize or advance combined protected-ID1 allocation from maximum visible object, free-page list, unbound protected record metadata, or independently successful custody checks.

**TEST-B08B44868B9F1C16E9AB-R163-01 (NotRun; verifies REQ-B08B44868B9F1C16E9AB-R163-01).** NotRun: Recover visible objects through ID2 but retained reachable reservation history refers to ID3. Combined profile remains unsupported; neither allocator emits ID3 or any new ID. Mode3-only checked reference scenario still burns ID3.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-B08B44868B9F1C16E9AB-R224-01.** PhysicalName uses only exact checked FilePair writer/object and fixed format maximum hexadecimal and decimal width; canonical log-/obj-/man- paths, no derivation of logical or issued object ID from physical path or reusable capacity. Independent 16-byte physical object identity remains owner supplied.

**TEST-B08B44868B9F1C16E9AB-R224-01 (verifies REQ-B08B44868B9F1C16E9AB-R224-01).** Exact maximum u64 filename and nonzero writer/number checks. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.
