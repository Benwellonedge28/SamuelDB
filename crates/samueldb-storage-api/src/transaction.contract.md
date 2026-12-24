---
document_id: "SDB-DOC-DCABB975D5F2916A825F"
title: "Rust contract: crates/samueldb-storage-api/src/transaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/transaction.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/transaction.contract.md"
implementation_path: "crates/samueldb-storage-api/src/transaction.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DCABB975D5F2916A825F-813FFB0E44","REQ-DCABB975D5F2916A825F-6D2BA34116","REQ-DCABB975D5F2916A825F-R150-01","REQ-DCABB975D5F2916A825F-R150-02","REQ-DCABB975D5F2916A825F-R155-01","REQ-DCABB975D5F2916A825F-R156-01","REQ-DCABB975D5F2916A825F-R159-01","REQ-DCABB975D5F2916A825F-R160-01","REQ-DCABB975D5F2916A825F-R161-01","REQ-DCABB975D5F2916A825F-R163-01","REQ-DCABB975D5F2916A825F-R223-01","REQ-DCABB975D5F2916A825F-R224-01"]
test_ids: ["TEST-DCABB975D5F2916A825F-A2E94225D0","TEST-DCABB975D5F2916A825F-BD8C88C062","TEST-DCABB975D5F2916A825F-765BC025D7","TEST-DCABB975D5F2916A825F-R150-01","TEST-DCABB975D5F2916A825F-R150-02","TEST-DCABB975D5F2916A825F-R155-01","TEST-DCABB975D5F2916A825F-R156-01","TEST-DCABB975D5F2916A825F-R159-01","TEST-DCABB975D5F2916A825F-R160-01","TEST-DCABB975D5F2916A825F-R161-01","TEST-DCABB975D5F2916A825F-R163-01","TEST-DCABB975D5F2916A825F-R223-01","TEST-DCABB975D5F2916A825F-R224-01"]
referenced_requirement_ids: ["F03","F09","F49","F79"]
prior_document_sha256: "be508f294d4d3ed1142cd9e34c7fc1ebc44ae8033c57eaa3cb52f6b35d827f63"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cd214ecb926dc4c11ffe70a43e27eac67930638e1e2ffdc7162e7fe557b069b9"
paired_requirement_tests: [{"requirement":"REQ-DCABB975D5F2916A825F-R150-01","test":"TEST-DCABB975D5F2916A825F-R150-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R150-02","test":"TEST-DCABB975D5F2916A825F-R150-02","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R155-01","test":"TEST-DCABB975D5F2916A825F-R155-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R156-01","test":"TEST-DCABB975D5F2916A825F-R156-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R159-01","test":"TEST-DCABB975D5F2916A825F-R159-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R160-01","test":"TEST-DCABB975D5F2916A825F-R160-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R161-01","test":"TEST-DCABB975D5F2916A825F-R161-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R163-01","test":"TEST-DCABB975D5F2916A825F-R163-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R223-01","test":"TEST-DCABB975D5F2916A825F-R223-01","status":"NotRun"},{"requirement":"REQ-DCABB975D5F2916A825F-R224-01","test":"TEST-DCABB975D5F2916A825F-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/transaction.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/transaction.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped staged edits produce provider write evidence for the transaction owner.

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep staged object changes private until external authoritative commit publication.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleAuthority rejects a fenced writer without touching visible objects.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Stage a page and confirm a concurrent reader cannot see it before the transaction commit.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Stage under one operation scope, writer fence and expected root. At publication recheck expected root and fence; ambiguity goes to the proper authority. Identical staged bytes do not allow transferring stages into a new writer's attempt.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Physical staged-write interface accepts scoped writer, exact predecessor and admitted plan. Record each checked stage against that private batch, freeze the member list, then transfer evidence once to the publication owner; physical creation never mints logical Commit. On stale predecessor keep only stages with uncertain ownership until resolved. Fixture intended stage copied under an equal-length but new identity is not the previously verified member.

## Paired interface R090 · B02

[Integration rule B02](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b02) · [Counterpart](../../../crates/samueldb-storage-api/src/batch.contract.md).

B02 consumer of storage-api/src/batch: bind complete stage inventory to original write attempt, predecessor and live writer fence before transferring physical proof to actual publication owner. An interrupted batch cannot be confirmed by later same-length bytes. On stale fence cancel only unowned private stages; leave unresolved transferred stages for exact Resolve. Fixture unqualified 1–3 inventory missing item 2 is not selected despite duplicate item 1.

## Implementation acceptance R095-STORAGE-07

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate STAGE-FENCE-TRANSFER: submit qualified private stages, change writer fence just after validation but before required owner handoff, then reattempt using the same raw staging locator and current fence. Stale stage must not be adopted; only separately qualified request can continue. Exact never-installed outputs may clean after borrows end; if original stage might have crossed the handoff boundary hold evidence until same-operation Resolve.

## End-to-end schedule R100-S02-3

[Implementation schedule S02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s02) · [Step 1](../../../crates/samueldb-storage-native/src/allocator.contract.md#end-to-end-schedule-r100-s02-1) · [Step 2](../../../crates/samueldb-storage-api/src/batch.contract.md#end-to-end-schedule-r100-s02-2). Documentary acceptance only; not executed.

S02 writer proof transfer, phase 3: compare exact complete stage evidence and current writer/root before owner publication handoff. Control permitted transfer does not itself create a logical commit; a late alias with identical bytes or changed fence cannot install fault stage. Release known-private resources exactly once, while uncertain earlier handoff keeps original attempt and staging protected. Prior authoritative root is unchanged unless owner independently proves its decision.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: bounded planned storage write-handoff target logs exact operation/stage manifest and expected writer generation separately from logical commit and root decision. Independently program fence replacement after staging and before transfer; stale scope and correct-looking bytes cannot cross the delegated handoff. Unknown handed-off stage retains original evidence, and positive stage transfer alone may not ACK transaction or clean required proof.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require core stage scope/fence, bounded resource admission and complete checked StoragePort staging inventory before transferring physical evidence to transaction/manifest owner via existing port. Revalidate exact expected predecessor at handoff and preserve original resolution identity thereafter. Never add transaction crate dependency, publish a logical decision from physical stage, or reuse same bytes under newly assumed writer scope.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Pre-effect refusal means the owner has evidence that no effect was handed off, so this private stage may be detached when borrowers drain. Handoff possibly accepted means original scope and operation stay protected and only the publication/transaction owner can resolve; no status conversion to known abort, caller retry with a new key or alias-based cleanup. Known completed owner evidence transfers once and cannot be reversed by delayed refusal.

## Master clause reconciliation R119 M14-056

[Pinned master clause M14-056](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L773-L773) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m14-056). Reviewed-partial; design only, runtime NotRun.

For qualified multi-record operations capture one exact complete intent inventory before transferring physical stage evidence to the decision owner under current writer fence. Individually successful stage operations are not independent commits: missing one member, conflicting ordinal or uncertain stage transfer blocks atomic handoff for the whole named operation. Preserve matching original attempt for Resolve, and do not expose accepted partial results or compensate by silently editing sibling records.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: qualified G1-V or D1C physical staging can hand off only complete exact scoped member evidence under applicable current writer/fence; logical decision stays with transaction owner. Stale proof refuses before handoff and unresolved transfer preserves original ownership. Do not release durable ACK, classify abort or automatically retry. Requalify exact predecessor and current owner after same-attempt Resolve for uncertain work.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: use core scoped ownership, resource grants and StoragePort types to describe staged-write evidence; a calling transaction owner consumes it through the existing interface. Prohibit a direct dependency back on transaction, concrete native provider or logical receipt internals. Missing exact writer fence or predecessor only constrains the physical handoff and cannot by itself produce logical Abort/Commit or provider replacement.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet TRANSFER-STALE-WRITER, NotRun: freeze complete admitted physical stage evidence, replace writer fence after validation but before owner handoff, and retry stashed locator under new fence. Independent authority ledger says old stage cannot publish or become the new request because bytes match; exact matching control transfers eligible physical proof only. Reviewer checks no durable/commit claim, and retirement is limited to known-detached private staging.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/transaction.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DCABB975D5F2916A825F-813FFB0E44 | 12 | requirement_group |
| REQ-DCABB975D5F2916A825F-6D2BA34116 | 17 | requirement_group |
| TEST-DCABB975D5F2916A825F-A2E94225D0 | 22 | evidence_group |
| TEST-DCABB975D5F2916A825F-BD8C88C062 | 55 | evidence_group |
| TEST-DCABB975D5F2916A825F-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Physical staged-write contract takes exact scoped operation/request, current qualified writer ownership, pinned predecessor/root and admitted plan plus checked retained/staged resource grant. Provider creates private members and returns identity-bound stage/physical evidence; transaction coordinator alone authorizes final logical commit and coherent root/frontier/catalog outcome. Stage identity is not a transaction receipt.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [state.contract.md](../../samueldb-transaction/src/state.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [engine.contract.md](engine.contract.md) · [instance.contract.md](instance.contract.md) · [batch.contract.md](batch.contract.md) · [media_profile.contract.md](media_profile.contract.md) · [error.contract.md](error.contract.md).

### Normative behaviour and paired verification

**REQ-DCABB975D5F2916A825F-R150-01.** MUST validate scope, current writer/fence, exact expected predecessor, member identity/ordinal and grant before stage or transfer. Retain private stage evidence under original attempt only; equal-length or equal-content bytes under a different owner/generation do not become the original member. Do not publish visible objects merely from provider evidence.

**TEST-DCABB975D5F2916A825F-R150-01 (NotRun; verifies REQ-DCABB975D5F2916A825F-R150-01).** Read R0 pins root R; writer W privately stages row/member M with expected R. Unrelated reader still sees old data. Present stage copied under new identity, and a correct stage but stale fence/root: refuse transfers, no switched root/epoch; only same admitted exact private member may be handed to current owner.

**REQ-DCABB975D5F2916A825F-R150-02.** MUST keep Stage, qualified SyncProof and physical PublicationEvidence distinct; transaction authority alone determines publication outcome and receipt after required owner checks. G1-V uses volatile evidence and one coherent root switch, no WAL or durable result. On possible terminal submission in admitted D1C without proof retain original unresolved attempt; do not fabricate abort, commit or re-execution.

**TEST-DCABB975D5F2916A825F-R150-02 (NotRun; verifies REQ-DCABB975D5F2916A825F-R150-02).** In G1-V authorize owner publication of one complete new COW root after full reservation; cancel observed before final gate leaves old root, after switch preserves known volatile result; no durable field. In separate D1C fault case, stage succeeds then possible append lacks matching file/directory barrier proof; return unresolved evidence to transaction owner, never storage-generated commit or new retry identity.

### Applicability and open decisions

Only physical stage/result evidence at storage API; provider concrete writes, MVCC pins and transaction decision remain their own authorities. Candidate durable formats and WAL admission are not enabled in G1-V.

**Open before D4:** Exact proof token types/ownership transfer, publication-owner synchronization/allocator proof and qualified durable crash matrix remain runtime/design review items.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

For G1-V the generic unresolved-transfer/Resolve wording is limited to the still-live in-process owner and original internal attempt evidence. Do not expose a historical retry resolver, retry receipt, or recoverable Unknown after process destruction. The transaction authority must classify cancel observed before the final switch as unpublished refusal and cancel after the successful switch as known CommittedVolatile. Storage stage acceptance alone is neither; no external adapter may manufacture a durable receipt or unconditionally retry an attempt whose publication observation is still unresolved in that live incarnation.

Controlling design references: [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [state.contract.md](../../samueldb-transaction/src/state.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-DCABB975D5F2916A825F-R155-01.** G1-V storage handoff MUST preserve original internal attempt while live and MUST NOT promote it to durable or exported restart resolution.

**TEST-DCABB975D5F2916A825F-R155-01 (NotRun; verifies REQ-DCABB975D5F2916A825F-R155-01).** NotRun: inject cancel after a complete stage but before the final switch, then a second attempt cancel after switch; first unpublished, second known volatile success; destroy instance, reopen same configuration and verify no historical resolver accepts either token.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

The transaction-owner generic VolatileAdapter<S: VolatileStorePort> invokes model/schema/catalog validation, resource admission, provider-private writer and stage APIs, and logical commit state. Storage-api owns PreparedRootPayload physical inventory and InstalledVolatile observable installed-root evidence. Its prepare method consumes the fully validated owner working payload and grant; returns private successor token, not commit. The provider publish method receives Commit-phase private Core permit borrowed from the owner-admitted operation, matching live writer token and exact prepared token; invalid, foreign or stale token refuses prior to switch. The transaction coordinator chooses when to invoke this physical method and maps installed evidence to its own preconstructed CommittedVolatile. No external callback under swap, serialization or durable receipt at this boundary. Prepared stage cancellation drains original private ownership; known installed evidence cannot be reclassified abort after observed cancellation. All references live within exact host/instance lifetimes.

Controlling design references: [engine.contract.md](engine.contract.md) · [batch.contract.md](batch.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-DCABB975D5F2916A825F-R156-01.** Storage handoff MUST require matching writer, complete prepared token and Commit-phase permit before changing the physical root.

**TEST-DCABB975D5F2916A825F-R156-01 (NotRun; verifies REQ-DCABB975D5F2916A825F-R156-01).** NotRun: prepare stage under qualified writer W1; pass token to W2 or replay consumed token after known install; neither changes stamp, no duplicate switch, transaction owner decides logical result.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

The transaction owner uses begin_members/inventory_len/member_shape/copy_member/end_members from VolatileStorePort to read exact counted physical member dependency; it uses the sealed member mapping in batch and the narrow existing encoding-owner route for typed reconstruction. No root membership shortcut from provider position alone. If adapter decides not to publish, call discard_prepared with exact writer/prepared token and CleanupPermit. If publish consumes the token then refuses before switch, storage owner performs discard/detach or retains its exact unresolved obligation fenced; caller must not double-discard or guess resource repayment. Successful InstalledVolatile remains known despite later cleanup failure. release_writer/release_pin and close_admission/retire_instance delegate exact owner cleanup, with DrainIncomplete until counted dependents drain; public AbortedVolatile is the logical transaction owner's distinct result only when abort/no-publication and required cleanup are proven. No storage receipt or durable outcome minted.

Controlling design references: [engine.contract.md](engine.contract.md) · [batch.contract.md](batch.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-DCABB975D5F2916A825F-R159-01.** The storage handoff MUST return only physical facts bound to the original admitted attempt and exact reachable prefix; only the transaction authority may project a durable outcome.

**TEST-DCABB975D5F2916A825F-R159-01 (NotRun; verifies REQ-DCABB975D5F2916A825F-R159-01).** NotRun: Two attempts use the same logical operation label under distinct generations. Inject a content barrier for the old generation; no durable projection for the new attempt.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-DCABB975D5F2916A825F-R160-01.** The handoff MUST preserve distinct phase, reachable extent and original operation receipt for the standalone reservation. It MUST NOT infer commit, known abort, data frontier movement or a new root from the reservation barrier.

**TEST-DCABB975D5F2916A825F-R160-01 (NotRun; verifies REQ-DCABB975D5F2916A825F-R160-01).** NotRun: Reserve ID 2 under the current fence and qualify only its physical append. Verify stable data frontier, no terminal receipt, and original scope retained for explicit reconciliation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Physical write and reserve proof are scope-bound; phrase original operation receipt should not imply physical layer constructs a durable logical receipt. Clarification applies to the proposed synthetic D1C-ID1 profile only; no new formats or changes to mode1/2 or G1-V.

Controlling design references: [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-DCABB975D5F2916A825F-R161-01.** The existing storage handoff MUST carry original opaque owner attempt and expected predecessor/current fence with separate exact reservation append and file/namespace proof kind; its return is a scoped physical stage result, never the Transaction original-operation terminal receipt. Owner rechecks identity before using any transferred proof; no new dependency or raw constructor.

**TEST-DCABB975D5F2916A825F-R161-01 (NotRun; verifies REQ-DCABB975D5F2916A825F-R161-01).** NotRun: Present reserve file proof and unrelated terminal physical proof for the same numeric generation, then replace fence before handoff; transaction can't certify either terminal from that transfer. Exact unchanged reserve proof yields physical evidence only.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. For conditional protected-ID1, storage port returns exact current qualified physical scope/coverage/barrier evidence with independent protected authority and custody references where required. It neither generates logical ObjectIDs nor decides reservations/terminals. An authenticated allocation-only range is not logical publication, and lost response remains unresolved for its original owner operation. Do not recompute high-water from live rows or erase durable evidence on close. Existing candidate typed storage proof stays opaque and nontransferable across scopes.

Controlling design references: [engine.contract.md](engine.contract.md) · [batch.contract.md](batch.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-DCABB975D5F2916A825F-R163-01.** MUST keep physical range evidence, authenticated allocation proof and owner terminal/publication distinct.

**TEST-DCABB975D5F2916A825F-R163-01 (NotRun; verifies REQ-DCABB975D5F2916A825F-R163-01).** Proposed NotRun: synthetic allocation-only physical coverage is confirmed but terminal observation absent; report physical evidence only and no terminal/receipt or logical frontier increment.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-DCABB975D5F2916A825F-R223-01.** PhysicalStage has private constructor; non-overridable reconcile checks original operation, attempt sequence, tuple, object extent and provider provenance/currentness, grant and current Core scope. Distinct NoSubmission, exact prefix, original UnknownPossibleSubmission and exact-file barrier; stale or insufficient proof never yields terminal/issued result. No public raw stage constructor; structural facts alone inert.

**TEST-DCABB975D5F2916A825F-R223-01 (NotRun in documentary design; verifies REQ-DCABB975D5F2916A825F-R223-01).** Exact [64,128) fixture 16-byte confirmation retains Unknown(80); full exact barrier with reachable original requires both independent facts; mismatched extent, missing parent, or stale current fence refuses positive proof; actual external owner fixture demonstrates all.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.


## Rev224 — shared durable owner handoff

**REQ-DCABB975D5F2916A825F-R224-01.** For independently verified original observation after provider retirement, preserve an in-range known confirmed prefix and exact matching old file extent/sequence evidence as UnknownPossibleSubmission with confirmed end. Never publish positive current barrier, retry eligibility or logical terminal. Mismatched or malformed extent/receipt cannot prove progress.

**TEST-DCABB975D5F2916A825F-R224-01 (NotRun in design; verifies REQ-DCABB975D5F2916A825F-R224-01).** Verify old exact 16-byte prefix retained, stale matching exact-file barrier retains only confirmed end as unknown, out-of-range falls back to initial offset; no positive release. Actual independent local verification in separate register. No production storage qualification.
