---
document_id: "SDB-DOC-06FADE06A74CA81C6978"
title: "Rust contract: crates/samueldb-storage-api/src/batch.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/batch.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/batch.contract.md"
implementation_path: "crates/samueldb-storage-api/src/batch.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-06FADE06A74CA81C6978-813FFB0E44","REQ-06FADE06A74CA81C6978-6D2BA34116","REQ-06FADE06A74CA81C6978-R150-01","REQ-06FADE06A74CA81C6978-R150-02","REQ-06FADE06A74CA81C6978-R156-01","REQ-06FADE06A74CA81C6978-R157-01","REQ-06FADE06A74CA81C6978-R160-01","REQ-06FADE06A74CA81C6978-R163-01","REQ-06FADE06A74CA81C6978-R223-01"]
test_ids: ["TEST-06FADE06A74CA81C6978-A2E94225D0","TEST-06FADE06A74CA81C6978-8B424E012D","TEST-06FADE06A74CA81C6978-988B5DEC8E","TEST-06FADE06A74CA81C6978-R150-01","TEST-06FADE06A74CA81C6978-R150-02","TEST-06FADE06A74CA81C6978-R156-01","TEST-06FADE06A74CA81C6978-R157-01","TEST-06FADE06A74CA81C6978-R160-01","TEST-06FADE06A74CA81C6978-R163-01","TEST-06FADE06A74CA81C6978-R223-01"]
referenced_requirement_ids: ["F03","F09","F49","F79","P099"]
prior_document_sha256: "4a51fab565bc664b1759226f85c972f1c3986961fc8abd7dac348cb201696c25"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "06212a86a4edc77754a01285262d25af69d7233437e13474dc62cdee0eaec97e"
paired_requirement_tests: [{"requirement":"REQ-06FADE06A74CA81C6978-R150-01","test":"TEST-06FADE06A74CA81C6978-R150-01","status":"NotRun"},{"requirement":"REQ-06FADE06A74CA81C6978-R150-02","test":"TEST-06FADE06A74CA81C6978-R150-02","status":"NotRun"},{"requirement":"REQ-06FADE06A74CA81C6978-R156-01","test":"TEST-06FADE06A74CA81C6978-R156-01","status":"NotRun"},{"requirement":"REQ-06FADE06A74CA81C6978-R157-01","test":"TEST-06FADE06A74CA81C6978-R157-01","status":"NotRun"},{"requirement":"REQ-06FADE06A74CA81C6978-R160-01","test":"TEST-06FADE06A74CA81C6978-R160-01","status":"NotRun"},{"requirement":"REQ-06FADE06A74CA81C6978-R163-01","test":"TEST-06FADE06A74CA81C6978-R163-01","status":"NotRun"},{"requirement":"REQ-06FADE06A74CA81C6978-R223-01","test":"TEST-06FADE06A74CA81C6978-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/batch.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/batch.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped bounded input stream and plan → ordered typed batch/outcome or checkpoint

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate stage, consume budget, preserve stable per-item identities and end-of-stream completeness

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Typed terminal failure; no partial successful outcome

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cancel after first staged batch and test cleanup and retry identity
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Stage each batch against one writer fence and ordinal range. A partial write cannot report complete. Reuse the interval only for the same canonical scoped identities and contents; a missing final chunk does not become complete through checkpoint retry.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-036](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-036), [M12-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-040).

For optional physical recommendation inputs, account once per completed logical batch at a scoped observation cut, with separate read and write operation denominators and byte volumes. Track partial work, retries and failed/cancelled work separately as cost, not successful application traffic. An identical retry must not double successful write count; a zero-sample interval is unavailable evidence, not a measured ratio.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Scoped batch staging receives an exact plan, expected writer fence and item identities, and returns complete staged evidence or a classified noncompletion. Reserve capacity for the next unit, validate its interval in the plan, append only once under that attempt, then verify the plan's terminal coverage before handing proof to the owner. Confirmed private stages can be retired only after consumers drain; retain ambiguous stages for resolution. Fixture two of three items plus a duplicate of item two does not complete the three-item plan.

## Paired interface R090 · B02

[Integration rule B02](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b02) · [Counterpart](../../../crates/samueldb-storage-api/src/transaction.contract.md).

B02 producer to storage-api/src/transaction: after validating bounded exact item intervals against one stage attempt, hand off an immutable complete stage inventory or explicit incomplete/refused/uncertain evidence. Retain original staged ownership until the consumer takes it or private cleanup is proved safe. Fixture delivery of items 1 and 3 and a duplicate of 1 cannot assert complete coverage for 1–3.

## Implementation acceptance R095-STORAGE-01

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate STAGE-READBACK: submit an exact scoped candidate with distinct per-item evidence, then retry only the lost item acknowledgement under same attempt. A repeated matching item confirms only its own ordinal and duplicate transfer cannot consume quota again. A retry with mutated bytes yields no complete stage; preserve original potentially installed identity and return only drained temporary buffers.

## End-to-end schedule R100-S02-2

[Implementation schedule S02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s02) · [Step 1](../../../crates/samueldb-storage-native/src/allocator.contract.md#end-to-end-schedule-r100-s02-1) · [Step 3](../../../crates/samueldb-storage-api/src/transaction.contract.md#end-to-end-schedule-r100-s02-3). Documentary acceptance only; not executed.

S02 stage handoff, phase 2: accept exact item leases and canonical attempt A inventory through existing provider staging; positive complete list yields immutable private evidence. Fault list has one missing item while count appears right due to a duplicate or a retry; reject completeness and retain only necessary original evidence. If a staged write reply itself was lost, retain its owning operation pending Resolve; otherwise retire provably unused private extents after drain.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: at the bounded storage staging test seam, trace the exact expected ordinal inventory, individual scoped transfer and outstanding reservation across a duplicate delivery with one item absent. An independently authored bitmap and canonical member digest list distinguish repeated evidence from actual coverage. Any complete stage, early pin release, or double debit from duplicate response is a blocker; only drained private scratch can be credited before original operation resolves.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require exact owner-approved plan, scoped stage grant and stable item identity from existing encoding/core contracts before collecting bounded batch work. Seal complete private intervals before giving typed storage evidence to phase-specific writer/owner, never a logical receipt. No dependency on concrete storage engines or transaction crate; incomplete inventory or uncertain member transfer blocks complete handoff and retains original identity for resolution.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: complete scoped stage inventory qualifies private handoff only; repeat identical evidence for one ordinal consumes no replacement slot and cannot fill a gap. Known pre-handoff refusal permits retiring borrowed resources after drain, whereas uncertain transferred stage preserves original attempt/ownership until decision owner resolves. No typed completion, effect retry or automatic ordinal reuse for incomplete list.

## Master clause reconciliation R119 M12-036

[Pinned master clause M12-036](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L657-L657) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-036). Reviewed-partial; design only, runtime NotRun.

Advisory read/write ratios must identify workload scope, sample window and unit of comparison before recommendation. Report completed logical operations separately from physical retry/amplification and mixed multi-operation batch read/write effects; comparing logical reads with physical writes can reverse advice. If the denominator or admitted observations are missing, report unknown rather than a numerical ratio or permission to retune active storage.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: admitted G1-V volatile or D1C physical-stage batch supplies private complete evidence only for exact scoped attempt and verified interval. Missing member/coverage disables transfer; unresolved member effect remains original scope with protected ownership. Requalify exact plan/fence and proof through owner before completing this batch, never rekey same unresolved items or interpret stage as logical durability.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: use core scope, encoding identity and resource-owned capacity to build bounded private staging evidence under StoragePort. No direct concrete storage, query or transaction crate is permitted to define batch membership or emit terminal outcomes. Missing item or unmatched stage completion refuses complete handoff; unresolved provider work retains its original identity for owner resolution.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet STAGE-DUPLICATE-GAP, NotRun: independent expected inventory has exact intervals A/B/C; inject duplicate A and omit B while preserving count. Control complete valid stage yields private plan evidence only. Reviewer checks identity/ordinal and resource counters, no completed batch, owner effects or double credit from duplicate. If original transfer of B might have landed, retain scoped attempt until independent resolution, not fresh stage under new key.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/batch.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-06FADE06A74CA81C6978-813FFB0E44 | 12 | requirement_group |
| REQ-06FADE06A74CA81C6978-6D2BA34116 | 17 | requirement_group |
| TEST-06FADE06A74CA81C6978-A2E94225D0 | 22 | evidence_group |
| TEST-06FADE06A74CA81C6978-8B424E012D | 61 | evidence_group |
| TEST-06FADE06A74CA81C6978-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Physical staging contract accepts an immutable admitted plan, exact ordinal range and expected predecessor/root, scoped operation identity, writer fence and held resource grant. It returns complete private staged-member evidence or a typed non-completion; batching never decides logical visibility, resumes a durable transaction on its own or assumes that a stream checkpoint proves complete coverage.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [transaction.contract.md](transaction.contract.md) · [engine.contract.md](engine.contract.md) · [error.contract.md](error.contract.md) · [iterator.contract.md](iterator.contract.md).

### Normative behaviour and paired verification

**REQ-06FADE06A74CA81C6978-R150-01.** MUST stage only the exact declared item identities, positions and contents under the same operation scope/fence. Charge the next member before staging; validate every ordinal against plan, reject conflicting duplicate content or gaps, and require exact terminal coverage before reporting complete private evidence. An exact duplicate may only reuse its earlier evidence if still qualified for that same attempt.

**TEST-06FADE06A74CA81C6978-R150-01 (NotRun; verifies REQ-06FADE06A74CA81C6978-R150-01).** Admit three ordered members ordinal 6,7,8 with distinct scoped identities. Feed 6,7,7 (same contents) then end-of-stream: no complete evidence and no advance to 8; feed 7 with altered bytes to same attempt: conflicting duplicate refused. Complete all three on a separate admissible attempt to obtain exactly one covered entry per declared ordinal, still no logical commit.

**REQ-06FADE06A74CA81C6978-R150-02.** MUST bind partial and ambiguous staged work to original attempt; cancellation stops new admission, releases only drained private reservations that are no longer used, and preserves unresolved possible I/O for owning resolver. No new identity can silently claim a predecessor batch, and stage completeness cannot manufacture a SyncProof or terminal receipt.

**TEST-06FADE06A74CA81C6978-R150-02 (NotRun; verifies REQ-06FADE06A74CA81C6978-R150-02).** With one private memory member admitted and two remaining, cancel before further staging; verify only drained unpublished state retires and old root remains unchanged. In separately qualified D1C member append fixture lose outcome evidence after submission: do not perform a fresh retry, report original unresolved attempt and preserve required evidence until owner resolves; no durability evidence inferred.

### Applicability and open decisions

G1-V permits admitted private in-memory staging only, not durable checkpoint or replay. Later D1C file batches must additionally meet physical writer fence, exact range and barriers under native provider. Stage ownership belongs here only as a contract; actual mutation and visibility remain with provider and transaction authorities.

**Open before D4:** Exact batch result representation, admitted streaming/paging shape, identity/cancellation synchronization and per-profile fault fixtures require owner review and executable evidence; no universal item-count bound or durable staging profile introduced.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

For approved G1-V only, root replacement input is a complete owned PreparedRootPayload: ordered physical members identified by checked ordinal and exact immutable byte extent, with owner supplied descriptor/row partition membership and expected coherent snapshot stamp. Provider validates member inventory, ordinal uniqueness/completeness and lengths with checked resource accounting; it does not interpret logical schemas, key semantics or type values. Each member byte vector is immutable after seal; mutation of payload requires new private stage and revalidation. Transaction/model owner selects typed semantics, order, and qualified canonical codec before handoff. No raw byte sorting replaces typed ordering; no new persisted/wire root format introduced. Snapshot copies use existing exact descriptor and canonical value semantics; all decoding/conversion remains owner boundary. If a required canonical member cannot be encoded through approved codec, refuse before physical preparation. Physical provider retains complete payload and metadata under prepared-root grant, not logical commit. This internal volatile representation is discarded at process destruction.

Controlling design references: [engine.contract.md](engine.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [canonical.contract.md](../../samueldb-encoding/src/canonical.contract.md).

**REQ-06FADE06A74CA81C6978-R156-01.** Prepared root inventory MUST retain owner-selected member order and complete checked extents without interpreting raw bytes as typed order.

**TEST-06FADE06A74CA81C6978-R156-01 (NotRun; verifies REQ-06FADE06A74CA81C6978-R156-01).** NotRun: provide two typed Integer ordered members whose canonical byte lexicographic ordering differs; physical payload preserves owner ordinal order, missing ordinal refuses prepare. Independent model oracle verifies typed order; storage does not reinterpret values.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### G1-V internal complete root member roles (in-memory only)

The complete ordered prepared-root member inventory consists of fixed scalar PhysicalMemberShape descriptors plus each immutable owned byte payload. These are physical part metadata, not public semantic types, not a new wire/persistence format and never authority by themselves. Use checked native u64 ordinal/extents (checked conversion to host usize, policy and grant); ObjectID/FieldID payloads are exact [u8;16] already assigned/validated by catalog. Conceptual shape variants:
- RelationHeader { object_id, creation_epoch, creation_position, primary_field_id, field_count, name_bytes }: payload exact UTF-8 name bytes of name_bytes. No nested descriptor CV1 frame.
- KvHeader { object_id, creation_epoch, creation_position, key_type_code, value_type_code, name_bytes }: payload exact UTF-8 name bytes.
- RelationField { object_id, field_ordinal, field_id, type_code, nullable, name_bytes }: payload exact UTF-8 field name bytes; field_ordinal is checked zero-based creation order, not numeric FieldID.
- RelationRow { object_id, visible_commit_position, key_bytes, value_bytes } and KvEntry with same physical fields: payload is exactly complete admitted canonical CV1 key frame followed by complete admitted G1-V full descriptor-bound row Sequence or KV scalar frame; checked key_bytes+value_bytes == extent. No tombstone physical member in complete current root; deletion is removal from new visible map, overlay retains private operation semantics.

Use existing 71 logical descriptor semantics and 73 type-code/value/key rules, not D1C descriptor/WAL/segment layout. Catalog/model/transaction owners validate complete unique descriptor IDs, exact names and kind, complete relation fields precisely field_count and ordinal-ordered, declared nonnullable typed primary reference, exact typed key/row equality, one visible entry per key and matching root/cut. Member order selected once by authorized owner: catalog headers in increasing creation_epoch, relation fields immediately after their header in creation order; then live data grouped by catalog ObjectID order using canonical ObjectID byte order, entries within each object in exact qualified typed key order. Admission requires contiguous physical member ordinals and complete inventory; provider checks role metadata and extents structurally, not logical type interpretation. No arbitrary raw-byte key sort: only ObjectID stable identity bytes order groups; actual Integer/Text/Bytes key comparator is owner domain-specific. Unmodified rows/entries retain original visible_commit_position, modified/inserted entries carry the prospective next frontier, committed descriptor creation positions remain immutable; object creation has its provisional successor epoch/frontier before publication, row-only successor retains catalog epoch. No visible position from provisional root is public before known owner switch. Checked field_count/member_count and complete coverage are required before any absence or complete result. Model typed carriers and codec owner define actual semantics; provider stores/removes/copies sealed payload and exact scalar shape only. A successful structural payload freeze is not transaction authorization.

This representation is an internal volatile handoff for existing G1-V logical state, discarded at process destruction. It neither persists data nor extends CV1 beyond admitted scalar and one descriptor-bound row Sequence. No D1C physical format or new encoding registry entry is allocated.

Whole-root replacement does not require or grant the writer public disclosure of every untouched object. The transaction owner must have the independently admitted internal maintenance-copy scope for complete preserved opaque members; carry unchanged extents and metadata unchanged under reserved private preparation without decoding protected unrelated values. Revalidate exact target object through normal data access scope for logical edits; unavailable maintenance scope or coverage refuses preparation, never drops untouched objects or elevates logical user read rights.

Controlling design references: [engine.contract.md](engine.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md).

**REQ-06FADE06A74CA81C6978-R157-01.** MUST reconstruct complete typed relation/KV state from exact checked physical member shapes and lengths using existing logical descriptors/codec, preserving original visible positions and exact key order without new wire representation.

**TEST-06FADE06A74CA81C6978-R157-01 (NotRun; verifies REQ-06FADE06A74CA81C6978-R157-01).** NotRun: construct G1-V root with RelationHeader and two ordered field members, then rows at keys -1,2,256 and an independent KV entry. Roundtrip via shape/extent/codec; exact descriptor and keys preserved, unchanged old row position retained after later update. Omit field ordinal 1 or truncate declared key/value extent; reject complete state, no false NotFound/normal page. Verify no general nested CV1 descriptor or WAL record encoded.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-06FADE06A74CA81C6978-R160-01.** Admission MUST preflight checked representation and custody of the new reservation and required eventual allocation evidence before any possible reservation submission, without silently pruning eligible evidence. Known pre-submission refusal MUST NOT issue or burn a tentative ID.

**TEST-06FADE06A74CA81C6978-R160-01 (NotRun; verifies REQ-06FADE06A74CA81C6978-R160-01).** NotRun: Grant enough for a frame but insufficient for its retained allocation entry. Refuse before any write and no ID issued; subsequent properly granted operation can propose the same next not-yet-reserved value.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. A protected storage batch is an ordered scoped physical observation tied to one authority/root, provider generation, immutable range and exact expected descriptor. Accept separately owner-qualified authenticity evidence and complete range coverage; missing reserve-only evidence is incomplete even if logical row/terminal counts match. Report only physical facts; WAL/recovery own allocation and terminal interpretation. Failed batch cannot publish partial completeness or release retained predecessor evidence prematurely. Use existing typed roles, checked charged extents and scope-bound errors; live authority is not serialized.

Controlling design references: [engine.contract.md](engine.contract.md) · [transaction.contract.md](transaction.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md).

**REQ-06FADE06A74CA81C6978-R163-01.** MUST distinguish authenticated complete physical prefix observation from partial or solely logical agreement.

**TEST-06FADE06A74CA81C6978-R163-01 (NotRun; verifies REQ-06FADE06A74CA81C6978-R163-01).** Proposed NotRun: synthetic batch records cover three required ranges but auth evidence is absent on the middle reserve-only observation; expected physical coverage is incomplete, regardless of equal row counts.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-06FADE06A74CA81C6978-R223-01.** PreparedPhysicalWrite binds exact original Core attempt, checked physical extent and current grant; admits complete source extent and retained buffer before submission, checks input/work and current state, releases candidate on refusal. No logical ObjectID minted or advanced, no actual provider call here.

**TEST-06FADE06A74CA81C6978-R223-01 (NotRun in documentary design; verifies REQ-06FADE06A74CA81C6978-R223-01).** Actual separately compiled Core owner fixture checks exact 64-byte admission, mismatch 63 refuses and retained cleanup, then provider-current fence refusal before submission.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.
