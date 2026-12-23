---
document_id: "SDB-DOC-720EC44B2659CC02578B"
title: "Rust contract: crates/samueldb-core/src/database_id.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/database_id.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/database_id.contract.md"
implementation_path: "crates/samueldb-core/src/database_id.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-720EC44B2659CC02578B-813FFB0E44","REQ-720EC44B2659CC02578B-6D2BA34116","REQ-720EC44B2659CC02578B-R149-01","REQ-720EC44B2659CC02578B-R149-02","REQ-720EC44B2659CC02578B-R158-01","REQ-720EC44B2659CC02578B-R161-01","REQ-720EC44B2659CC02578B-R223-01"]
test_ids: ["TEST-720EC44B2659CC02578B-A2E94225D0","TEST-720EC44B2659CC02578B-FEAEA5B23F","TEST-720EC44B2659CC02578B-3C46EDE415","TEST-720EC44B2659CC02578B-R149-01","TEST-720EC44B2659CC02578B-R149-02","TEST-720EC44B2659CC02578B-R158-01","TEST-720EC44B2659CC02578B-R161-01","TEST-720EC44B2659CC02578B-R223-01"]
referenced_requirement_ids: ["F01","F04","F20"]
prior_document_sha256: "74c0306eaa348ef812de3c7c9c5f7749d0d1547dd318531d8182acd7e95b48b8"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e96588f6c8452b4f10116287ed36596c302820360b379e7caa4f01a1b73dca91"
paired_requirement_tests: [{"requirement":"REQ-720EC44B2659CC02578B-R149-01","test":"TEST-720EC44B2659CC02578B-R149-01","status":"NotRun"},{"requirement":"REQ-720EC44B2659CC02578B-R149-02","test":"TEST-720EC44B2659CC02578B-R149-02","status":"NotRun"},{"requirement":"REQ-720EC44B2659CC02578B-R158-01","test":"TEST-720EC44B2659CC02578B-R158-01","status":"NotRun"},{"requirement":"REQ-720EC44B2659CC02578B-R161-01","test":"TEST-720EC44B2659CC02578B-R161-01","status":"NotRun"},{"requirement":"REQ-720EC44B2659CC02578B-R223-01","test":"TEST-720EC44B2659CC02578B-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/database_id.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/database_id.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved entropy or validated persisted bytes yield a typed 16-byte DatabaseId within its declared identity domain.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep DatabaseId distinct from tenant, writer and operation IDs; never derive an authority token from an integer offset or implicitly reuse restored writer identity.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Malformed width or an identity that belongs to another required store fails before service admission.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject 15-byte identity and confirm an otherwise identical TenantId cannot be passed as a DatabaseId.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Use the canonical scoped identifier when binding storage, never the current display name. Reattaching a relocated copy of the requested store requires the applicable adoption procedure, not just successful 16-byte decode. Test same display name with a different ID and matching ID with an incompatible incarnation; neither proves the requested writer attachment.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindIdentity accepts typed expected database identifier and exact verified store identity proof; keep writer incarnation separate. On unverified alias or path do not compare display names to guess the identity. An allowed relocation may reopen the same logical database after its own authority transition, but a stale writer token must fail even when both stories share the same DatabaseId bytes.

## Paired interface R092 · R02

[Integration rule R02](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r02) · [Counterpart](../../../crates/samueldb-mvcc/src/lib.contract.md).

R02 producer for mvcc/src/lib: supply exact qualified database identity and separately admitted current incarnation under stable ownership. A reopened same logical store does not automatically inherit prior process handles. Fixture stable store ID and changed writer/incarnation require newly acquired read state rather than slot reuse or alias matching.

## Implementation acceptance R095-ROOT-04

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-04. Two qualified fixture databases get distinct opaque widths/IDs even if display labels match. Present exact ID of A in B's scope and a reader after permitted A reopen using older incarnation; both refuse before object resolution. Matching current A reference with current authorization passes. Observe zero lookups or new pins on denied cases and avoid inferring cryptographic authentication from test IDs.

## End-to-end schedule R101-T03-1

[Implementation schedule T03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t03) · [Step 2](../../../crates/samueldb-transaction/src/transaction_id.contract.md#end-to-end-schedule-r101-t03-2) · [Step 3](../../../crates/samueldb-transaction/src/job_receipts.contract.md#end-to-end-schedule-r101-t03-3). Documentary acceptance only; not executed.

T03 · Step 1 of 3. Create store fixtures A and B with separately typed valid 16-byte database IDs; each independently has an admitted writer incarnation and may carry identical operation label X. Malformed identity or another store's proof cannot reach the target writer. A setup identity is not by itself permission to read a receipt.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T03 preserve two known distinct allowed 16-byte database IDs and the shared operation label as separate witness fields. Exercise the persisted-identity parser or validated constructor appropriate to the qualified fixture, then check downstream lookup calls independently when A's proof is supplied to B. A valid-width identifier from the wrong store cannot be treated as a matching key or authorize any disclosure.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require validated identifier material from the owning store's authorized creation or persisted identity path before constructing the typed 16-byte DatabaseID. Forward it as identity to context and catalog matching, separate from operation labels and grants. Correct width without proof of the intended store is not a match and cannot start a scoped lookup or authorize disclosure.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An exact-width identifier from the owning store's validated creation or persisted path can be compared as typed identity for that store. Identical operation labels or a valid-width identifier proven only for a different store do not authorize lookup. Retire attempt-only identity state; restart only with correct store-bound proof, not regenerated identity or a fallback to similar logical row IDs.

## Master clause reconciliation R119 M36-003

[Pinned master clause M36-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2355-L2355) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m36-003). Reviewed-partial; design only, runtime NotRun.

Keep database identity canonical and scoped independently of a filesystem path, storage root or engine algorithm. Identical labels or valid-width IDs from a different verification scope cannot qualify opening or disclose a receipt. The owning storage provider still gives actual lineage proof; core identity neither selects nor reconstructs a physical store.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First-build G1-V uses instance identity distinct from consumer IDs and operation scope. Require independent comparison of foreign and matching identities before qualified access, even when row labels match. If restart reuses an old handle or silently borrows another store, stop local qualification; no D1C or durability capability is implied.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use canonical foundational identity plus error classification; storage proves the backing identity separately through the existing engine boundary. Never import concrete file layout, WAL or catalog to derive ID from offsets or names. A different persistent identity or scope refuses the open before creating or mutating a store; a typed ID is not a permission token.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-INC-HANDOVER: Destroy an instance, open another with identical config, recreate items and use the same frontier number. Present the old handle to the new instance and verify scope rejection before any key lookup; retain matching logical coordinate values and differing incarnation evidence, avoiding secrets or native pointer values.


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
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-720EC44B2659CC02578B-813FFB0E44 | 12 | requirement_group |
| REQ-720EC44B2659CC02578B-6D2BA34116 | 17 | requirement_group |
| TEST-720EC44B2659CC02578B-A2E94225D0 | 22 | evidence_group |
| TEST-720EC44B2659CC02578B-FEAEA5B23F | 55 | evidence_group |
| TEST-720EC44B2659CC02578B-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Accept approved entropy or validated persisted bytes of exact typed 16-byte identity in declared database domain; return inert DatabaseId or typed refusal. Binding uses expected ID + independent backing store/incarnation evidence, not display/path labels. Distinguishes tenant, writer, transaction and operation types.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [identity.contract.md](identity.contract.md) · [database.contract.md](database.contract.md) · [lifecycle.contract.md](lifecycle.contract.md).

### Normative behaviour and paired verification

**REQ-720EC44B2659CC02578B-R149-01.** MUST validate width and kind before comparison or use; equal numeric positions, raw IDs of different typed kind or current display name cannot prove attachment. Writer incarnation is a separate scope coordinate; successful ID decode cannot grant authority or infer verified backing store identity.

**TEST-720EC44B2659CC02578B-R149-01 (NotRun; verifies REQ-720EC44B2659CC02578B-R149-01).** Pass byte arrays of length 15/16/17 and an equal-width tenant ID at typed database boundary. Only admitted valid typed database bytes accepted, tenant cannot be relabeled into authority. Present same store display name but a distinct expected ID; attachment refuses, zero backing store replacement/mutation.

**REQ-720EC44B2659CC02578B-R149-02.** MUST preserve non-reuse and incarnation fencing within the declared identity scope. New volatile open or qualified restore/reattach must not re-enable stale writer/read handles; durable adoption proof is owned elsewhere. No deriving a usable handle from raw offsets, path alias or ID alone.

**TEST-720EC44B2659CC02578B-R149-02 (NotRun; verifies REQ-720EC44B2659CC02578B-R149-02).** Reopen after destroying G1-V, using identical config and a recreated object at equal frontier. Present old cursor/write handle and require incarnation refusal before key lookup even if visible database name/local coordinates match. Separately document a candidate durable relocation at same DatabaseId with old writer token; its qualification must be independent and stale writer refused, conditional on later G2.

### Applicability and open decisions

Logical identity type, not entropy provider, physical format, persistence, or permission issuer; production CSPRNG qualification remains host-owned and G1-V synthetic identities do not certify it.

**Open before D4:** Exact authority-owned generation/non-reuse protocol and valid typed constructors require review. No executable identity source or restore proof here.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For selected volatile G1-V only, the inert logical identity and process-local incarnation are distinct. The general fixed-width 16-byte DatabaseId encoding/entropy/persistence acceptance applies only where separately qualified; G1-V does not call an entropy source, serialize an incarnation, accept persisted ID bytes, or infer a backing store. The exact live instance authority binds its original opaque checked registry owner identity plus owner-issued non-reused checked incarnation sequence and local scope. The sequence is not raw object offset or display name; equal numeric ordinals in distinct isolated roots do not alias. Issue through owner synchronization before provisional instance adoption, reserve representation and refuse exhaustion before wrap; a failed open never publishes an ID-based authority, and previously issued sequence is not reissued. Core does not mint Security grants from this identity.

Controlling design references: [context.contract.md](context.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md) · [principal.contract.md](../../samueldb-security/src/principal.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-720EC44B2659CC02578B-R158-01.** G1-V instance identity MUST remain non-reused and qualified to exact registry-root owner; raw identity bytes and matching numeric incarnation counters cannot reconstruct a live handle.

**TEST-720EC44B2659CC02578B-R158-01 (NotRun; verifies REQ-720EC44B2659CC02578B-R158-01).** NotRun: Bootstrap isolated roots A/B with same display names and first local sequence 1. Open distinct authorized instances; present A token at B and expect Denied before lookup. Exhaust a synthetic checked issue sequence in A, attempt new open; no wrap, no active binding and zero entropy/storage provider calls.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

The D1C-ID1 StoreID is a validated inert persisted opaque 16-byte value whose expected identity matches independently qualified physical root and live provider evidence. It is not a runtime incarnation, ObjectID, TxID or operation-key component constructor. Candidate allocation H is transaction/WAL/recovery fact, not generated or derived in Core. Same StoreID across successful restart identifies same logical store only under verified source; old runtime tokens remain invalid. Do not derive identity from path or claim reusable scope from raw bytes.

Controlling design references: [database.contract.md](database.contract.md) · [identity.contract.md](identity.contract.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-720EC44B2659CC02578B-R161-01.** MUST preserve distinct typed StoreID, ObjectID and current runtime incarnation identities without treating a copied value as authority.

**TEST-720EC44B2659CC02578B-R161-01 (NotRun; verifies REQ-720EC44B2659CC02578B-R161-01).** Proposed NotRun: two synthetic open observations use the same persisted StoreID with different live incarnations; current read token differs and old token refuses, while original scoped lookup evidence remains owner-validated.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-720EC44B2659CC02578B-R223-01.** StoreId validates nonzero persisted bytes distinct from runtime incarnation. DurableIdentity binds exact Registry root by original InstanceIdentity plus StoreID, provider label and registry generation; same_instance checks all, metadata projection preserves root and cannot extend lifetime or mint authorization.

**TEST-720EC44B2659CC02578B-R223-01 (verifies REQ-720EC44B2659CC02578B-R223-01).** Separate healthy reopen same persisted StoreId has nonreused incarnation; foreign StoreId refused before lookup. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.
