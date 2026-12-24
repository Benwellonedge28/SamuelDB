---
document_id: "SDB-DOC-9165EB6D26EDC7365BB3"
title: "Rust contract: crates/samueldb-storage-api/src/engine.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 22
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/engine.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/engine.contract.md"
implementation_path: "crates/samueldb-storage-api/src/engine.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9165EB6D26EDC7365BB3-813FFB0E44","REQ-9165EB6D26EDC7365BB3-6D2BA34116","REQ-9165EB6D26EDC7365BB3-R150-01","REQ-9165EB6D26EDC7365BB3-R150-02","REQ-9165EB6D26EDC7365BB3-R156-01","REQ-9165EB6D26EDC7365BB3-R156-02","REQ-9165EB6D26EDC7365BB3-R156-03","REQ-9165EB6D26EDC7365BB3-R157-01","REQ-9165EB6D26EDC7365BB3-R157-02","REQ-9165EB6D26EDC7365BB3-R160-01","REQ-9165EB6D26EDC7365BB3-R161-01","REQ-9165EB6D26EDC7365BB3-R162-01","REQ-9165EB6D26EDC7365BB3-R163-01","REQ-9165EB6D26EDC7365BB3-R167-01","REQ-9165EB6D26EDC7365BB3-R209-01","REQ-9165EB6D26EDC7365BB3-R214-01","REQ-9165EB6D26EDC7365BB3-R216-01","REQ-9165EB6D26EDC7365BB3-R223-01","REQ-9165EB6D26EDC7365BB3-R224-01","REQ-9165EB6D26EDC7365BB3-R225-01","REQ-9165EB6D26EDC7365BB3-R227-01","REQ-9165EB6D26EDC7365BB3-R228-01","REQ-9165EB6D26EDC7365BB3-R229-01","REQ-9165EB6D26EDC7365BB3-R241-01","REQ-9165EB6D26EDC7365BB3-R243-HISTORY-01","REQ-9165EB6D26EDC7365BB3-R244-ORIGIN-01","REQ-9165EB6D26EDC7365BB3-R252-01"]
test_ids: ["TEST-9165EB6D26EDC7365BB3-A2E94225D0","TEST-9165EB6D26EDC7365BB3-E3641F06A0","TEST-9165EB6D26EDC7365BB3-3C46EDE415","TEST-9165EB6D26EDC7365BB3-R150-01","TEST-9165EB6D26EDC7365BB3-R150-02","TEST-9165EB6D26EDC7365BB3-R156-01","TEST-9165EB6D26EDC7365BB3-R156-02","TEST-9165EB6D26EDC7365BB3-R156-03","TEST-9165EB6D26EDC7365BB3-R157-01","TEST-9165EB6D26EDC7365BB3-R157-02","TEST-9165EB6D26EDC7365BB3-R160-01","TEST-9165EB6D26EDC7365BB3-R161-01","TEST-9165EB6D26EDC7365BB3-R162-01","TEST-9165EB6D26EDC7365BB3-R163-01","TEST-9165EB6D26EDC7365BB3-R167-01","TEST-9165EB6D26EDC7365BB3-R209-01","TEST-9165EB6D26EDC7365BB3-R214-01","TEST-9165EB6D26EDC7365BB3-R216-01","TEST-9165EB6D26EDC7365BB3-R223-01","TEST-9165EB6D26EDC7365BB3-R224-01","TEST-9165EB6D26EDC7365BB3-R225-01","TEST-9165EB6D26EDC7365BB3-R227-01","TEST-9165EB6D26EDC7365BB3-R228-01","TEST-9165EB6D26EDC7365BB3-R229-01","TEST-9165EB6D26EDC7365BB3-R241-01","TEST-9165EB6D26EDC7365BB3-R243-HISTORY-01","TEST-9165EB6D26EDC7365BB3-R244-ORIGIN-01","TEST-9165EB6D26EDC7365BB3-R252-01"]
referenced_requirement_ids: ["F03","F09","F49","F79"]
prior_document_sha256: "47dd07ce011ff3be835f78bf9bd795d1a7a373f55cdd11d74304f58cb1517c38"
source_revision: "Rev145"
coverage_status: "R209 local owner liveness refinement; scoped runtime evidence separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fb55b060c46589936f2b6fd1a5165e51ab696612520aa191d92c366e588b90d0"
paired_requirement_tests: [{"requirement":"REQ-9165EB6D26EDC7365BB3-R150-01","test":"TEST-9165EB6D26EDC7365BB3-R150-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R150-02","test":"TEST-9165EB6D26EDC7365BB3-R150-02","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R156-01","test":"TEST-9165EB6D26EDC7365BB3-R156-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R156-02","test":"TEST-9165EB6D26EDC7365BB3-R156-02","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R156-03","test":"TEST-9165EB6D26EDC7365BB3-R156-03","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R157-01","test":"TEST-9165EB6D26EDC7365BB3-R157-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R157-02","test":"TEST-9165EB6D26EDC7365BB3-R157-02","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R160-01","test":"TEST-9165EB6D26EDC7365BB3-R160-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R161-01","test":"TEST-9165EB6D26EDC7365BB3-R161-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R162-01","test":"TEST-9165EB6D26EDC7365BB3-R162-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R163-01","test":"TEST-9165EB6D26EDC7365BB3-R163-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R167-01","test":"TEST-9165EB6D26EDC7365BB3-R167-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R209-01","test":"TEST-9165EB6D26EDC7365BB3-R209-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R214-01","test":"TEST-9165EB6D26EDC7365BB3-R214-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R216-01","test":"TEST-9165EB6D26EDC7365BB3-R216-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R223-01","test":"TEST-9165EB6D26EDC7365BB3-R223-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R224-01","test":"TEST-9165EB6D26EDC7365BB3-R224-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R225-01","test":"TEST-9165EB6D26EDC7365BB3-R225-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R227-01","test":"TEST-9165EB6D26EDC7365BB3-R227-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R228-01","test":"TEST-9165EB6D26EDC7365BB3-R228-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R229-01","test":"TEST-9165EB6D26EDC7365BB3-R229-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R241-01","test":"TEST-9165EB6D26EDC7365BB3-R241-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R243-HISTORY-01","test":"TEST-9165EB6D26EDC7365BB3-R243-HISTORY-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R244-ORIGIN-01","test":"TEST-9165EB6D26EDC7365BB3-R244-ORIGIN-01","status":"NotRun"},{"requirement":"REQ-9165EB6D26EDC7365BB3-R252-01","test":"TEST-9165EB6D26EDC7365BB3-R252-01","status":"NotRun"}]
r216_prior_document_sha256: "8a7e39d13db032186c2f38c5e68e06e653fc0c35772cf2efee96f22dd726ce79"
---

# Rust contract: crates/samueldb-storage-api/src/engine.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/engine.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Provider identity and requested capabilities produce a scoped provider handle.

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Intersect qualified features before opening bytes and leave visibility authority with transaction.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
UnsupportedCapability rejects durability or repair promises the provider cannot prove.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Request durable mode on memory and observe refusal before handle creation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Verify immutable provider and root identity before admitting operational handles, with a current writer fence separately required for writes. Where reads cannot prove full coverage, do not substitute a weaker provider. Release owned leases on failed open.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

StorePort qualification receives provider identity, requested capabilities and bound profile grants; return a scoped handle with supported operation semantics. Verify provider/instance and mandatory evidence before opening effects, then leave route activation and recovery to composition. Failure closes private handles and preserves previous route. Fixture granted native read-only access cannot be converted into a durable writer by selecting another constructor.

## Paired interface R090 · B01

[Integration rule B01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b01) · [Counterpart](../../../crates/samueldb-storage-api/src/config.contract.md).

B01 consumer of storage-api/src/config: qualify exact provider identity, requested semantics and matched configuration generation, then acquire only the permitted scoped handle. If new qualification is required or the admitted configuration has become stale before activation, leave active routing unchanged and drain the candidate handle. Fixture old verified provider evidence plus a comparator-changing reload cannot be combined into one current writable open.

## Implementation acceptance R096-STORAGE-12

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NATIVE-NO-IMPLICIT-FAILOVER: configure requested durable profile and a readable lower-capability provider, then fail required qualification for intended native writer after acquiring private read handle. No automatic selection or lower-mode write; drain candidate handles without replacing current route. Control with exact mandatory proof returns qualified scoped StorePort, not a logical durable result.

## End-to-end schedule R100-S01-3

[Implementation schedule S01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s01) · [Step 1](../../../crates/samueldb-storage-api/src/media_profile.contract.md#end-to-end-schedule-r100-s01-1) · [Step 2](../../../crates/samueldb-storage-api/src/capability.contract.md#end-to-end-schedule-r100-s01-2). Documentary acceptance only; not executed.

S01 operation admission, phase 3: with control proof and matching provider identity acquire scoped handle; normal writer readiness still requires its own authority/qualification. Negative tries to instantiate after proof absent or from another generation: no admission despite healthy lower-capability provider. Instrument no mutable I/O in refusal branch, close any private read handles, and do not switch to volatile mode.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: instrument read-open, write-stage and live-route registration on planned StorePort admission target. Independent grant fixture permits a native physical read and denies durable writer after initial open. Exposing writer-ready state, mutable effect, or volatile substitution is no-go. Positive exact qualified handle proves only intended operation semantics; failures drain acquired private handles and preserve current authority.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: qualify the requested profile against owner-supplied provider identity, effective config and scoped operation proofs before admitting any effects through StorePort. Return only a scoped qualified operation handle to composing owners; ownership of application readiness and logical decisions stays outside storage-api. No concrete storage/platform import. Missing proof denies open and drains acquired private handle, never choosing a lower-durability provider.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: matching scoped provider admission can return exact eligible operation handle; readable native source with no qualified writer proof cannot open writable candidate. Close refused private handles while active routes remain unchanged. If handoff to publication may already occur, retain exact owner resolution rather than fresh provider startup. No fallback to available volatile backend unless explicitly negotiated as different request.

## Master clause reconciliation R119 M12-047

[Pinned master clause M12-047](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L669-L669) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-047). Reviewed-partial; design only, runtime NotRun.

Selecting among providers must require named evidence of equal logical contract, not similarity of supported type labels and performance. Compare exact typed values, tombstone visibility and requested transaction/isolation semantics at the same authorized cut across eligible candidate and current provider; preserve failure dispositions as observable semantics. Refuse candidate selection if exactness, transaction scope or qualified durability differs, without borrowing fallback grant.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: scoped provider handle admission is independently qualified for explicit volatile G1-V or synthetic durable D1C requested semantics; live route readiness belongs composing owners. Readability or qualifying weaker operation leaves mandatory stronger mode disabled before effects. Requalify exact provider/instance capabilities and current role under authorized config; do not create mutable handle from feature presence or alternate provider availability.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: qualify StorePort instance based on owner-supplied capability/config facts and scoped core/resource context, not dependency on concrete media, composition or transaction implementation. A usable scoped handle may supply narrowly proven operation facts, not logical commit or service READY. Missing requested proof refuses before effects and drains candidate handle without secretly changing route or profile.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-OPEN-MISMATCH, NotRun: use independent fixture bootstrap reference with mode 2 intended, then present valid mode 1 without changing explicitly requested scope. Review exact provider touching trace from both opens; wrong-mode open must not stage writes, choose decoder by plausible data or enter G1-V. Control qualified mode-2 open reports only its actual readiness level as applicable; require separate rooted recovery proof before ordinary use.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/engine.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9165EB6D26EDC7365BB3-813FFB0E44 | 12 | requirement_group |
| REQ-9165EB6D26EDC7365BB3-6D2BA34116 | 17 | requirement_group |
| TEST-9165EB6D26EDC7365BB3-A2E94225D0 | 22 | evidence_group |
| TEST-9165EB6D26EDC7365BB3-E3641F06A0 | 55 | evidence_group |
| TEST-9165EB6D26EDC7365BB3-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

StorePort qualification boundary accepts caller-injected provider reference, requested/effective role and profile, independently qualified identity/root and scope/resource evidence. Returns a scoped operational provider handle only for admitted semantics; read handles bind immutable root, generation and grant, mutation requires live WriterFence. StorePort returns physical evidence, not committed transaction results.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [instance.contract.md](instance.contract.md) · [capability.contract.md](capability.contract.md) · [transaction.contract.md](transaction.contract.md) · [media_profile.contract.md](media_profile.contract.md) · [error.contract.md](error.contract.md).

### Normative behaviour and paired verification

**REQ-9165EB6D26EDC7365BB3-R150-01.** MUST require exact provider instance/root identity, current profile capability and approved scope before any open effects or persistent handle creation; a requested required guarantee unsupported by the injected provider is refused rather than choosing a weaker mode. Writable opens additionally require independently verified exclusive writer ownership under their qualified profile.

**TEST-9165EB6D26EDC7365BB3-R150-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R150-01).** Given a memory provider whose volatile profile is approved, request required durable open with no qualified disk host: rejected before any provider open, file, handle or quota admission. In a separate explicit G1-V open, verify a fresh incarnation and volatile-only handle. Present read-only D1C capability and attempt writable constructor: no writer admission and no altered active route.

**REQ-9165EB6D26EDC7365BB3-R150-02.** MUST distinguish complete exact-root positioned read from unavailable, short or integrity-invalid result. Validate offset+length and physical member identity before read, pin the declared root and hold actual resource lease until downstream release; no truncated success or substitute newer member bytes. Failure releases only drained owned private leases.

**TEST-9165EB6D26EDC7365BB3-R150-02 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R150-02).** Under qualified immutable read, request 8 bytes at scoped member M/root R1; inject 7-byte short read while another root R2 has full matching-prefix data. Refuse complete result, no data from R2 and release only failed operation lease after drain. An authorized reader with retained R1 pin can read correct 8-byte member independently; no commit proof inferred.

### Applicability and open decisions

G1-V is a synthetic in-process provider with volatile subset and owner-published coherent roots; no disk, backup or durable receipt. D1C exact named ranges/barriers/recovery qualification are separate. Core/composition activate routes; provider reports evidence and transaction owner publishes logical outcome.

**Open before D4:** Concrete StorePort signatures, sealed provider evidence, exact synchronization/host profiles and actual conformance tests require activation review. No provider or format has been qualified by this design.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

G1-V storage subtype is a physical, volatile-only interface implemented by safe storage-memory and injected into reusable transaction adapter. Core EnginePort is the logical facade, StorePort is its provider dependency; do not combine the two or grant a logical receipt from physical evidence. Conceptual design signatures:

    trait VolatileStorePort {
        type Instance; type ReadPin; type Writer; type PreparedRoot;
        fn initialize(&self, permit: &OpenPermit<'_>, grant: RequestGrant)
          -> Result<(Self::Instance, SnapshotStamp), G1vError>;
        fn pin(&self, permit: &OperationPermit<'_>, i: &Self::Instance,
          grant: RequestGrant) -> Result<(Self::ReadPin, SnapshotStamp), G1vError>;
        fn admit_writer(&self, permit: &OperationPermit<'_>, i: &Self::Instance,
          grant: RequestGrant) -> Result<(Self::Writer, SnapshotStamp), G1vError>;
        fn writer_base_pin<'w>(&self, permit: &OperationPermit<'_>, writer: &'w Self::Writer)
          -> Result<&'w Self::ReadPin, G1vError>;
        fn copy_member(&self, permit: &OperationPermit<'_>, pin: &Self::ReadPin,
          ordinal: MemberOrdinal, offset: u64, out: &mut [u8]) -> Result<CheckedExtent, G1vError>;
        fn prepare(&self, permit: &OperationPermit<'_>, writer: &mut Self::Writer,
          expected: SnapshotStamp, payload: PreparedRootPayload, grant: RequestGrant)
          -> Result<Self::PreparedRoot, G1vError>;
        fn publish(&self, permit: &OperationPermit<'_>, writer: &mut Self::Writer,
          prepared: Self::PreparedRoot) -> Result<InstalledVolatile, G1vError>;
        fn release_pin(&self, permit: &CleanupPermit<'_>, pin: Self::ReadPin) -> Result<(), G1vError>;
        fn release_writer(&self, permit: &CleanupPermit<'_>, writer: Self::Writer) -> Result<(), G1vError>;
    }

Associated tokens are provider-owned opaque identities, not offsets, authority-bearing public mutable references or Copy/Clone. Existing core permits checked for operation, scope and incarnation, while storage rechecks live provider-private IDs and exact expected root/owner/grant; publish specifically requires Commit phase. Request grants owned by resource authority; preparation and output capacity admitted before copying/allocating. The typed adapter handles canonical model ordering/copies outside the publication lock. Storage-owned physical PreparedRootPayload contains complete checked ordered opaque member extents handed by transaction/model owner, with plain byte member payloads; storage preserves exact member order and extent without creating a second value type, parsing semantics or raw-CV1 sorting as logical comparator. Bounded copy reads only exact admitted pin into already reserved caller buffer, checks extent before writing, and returns no provider memory reference; model/transaction reconstructs qualified typed rows/descriptors via owner-approved codec. The prepared token binds private successor slot, same instance/owner/generation, expected root and grant; physical root switch consumes it once under the single validated publication lock with no allocations or callbacks. InstalledVolatile is storage-provided evidence of installed incarnation/root ID/frontier/catalog epoch, never logical CommitReceipt, barrier, durable acknowledgement or exported resolver. Logical transaction owner maps exact installed evidence to preconstructed known CommittedVolatile outcome; provider cannot mint it. No persistent I/O, WAL or dynamic registry assumptions. Provider cleanup drains owned pins/writer slots once under existing lifecycle and retains charges while borrowers remain.

Resolved associated token and payload types, owner cleanup and phase guard must compile under present approved dependency ceiling; actual builds and fault tests remain NotRun. The writer has an already-counted base pin captured atomically at writer admission. Borrow writer_base_pin only while that exact live writer owns it; no new pin charge, no borrowed root bytes and no caller-supplied cut. For copy_member the offset is a checked within-member position, never authority: verify the pin, ordinal, offset and requested slice extent, calculate end with checked arithmetic, copy at most the remaining extent into pre-reserved buffer, and return CheckedExtent {copied_bytes, next_offset, total_member_bytes}. Empty slice cannot advance; out-of-range offset refuses before modifying output; terminal requires next_offset == total_member_bytes. Use repeated positive chunks to serve large members without requiring whole-member buffer. Grant/owner and output checks apply to each copy; no partial public typed value may escape.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [instance.contract.md](instance.contract.md) · [transaction.contract.md](transaction.contract.md) · [batch.contract.md](batch.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-9165EB6D26EDC7365BB3-R156-01.** Storage port MUST expose only scoped volatile physical operations and MUST return InstalledVolatile exclusively after exact prepared slot is installed, never a logical receipt.

**TEST-9165EB6D26EDC7365BB3-R156-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R156-01).** NotRun: stage valid successor for writer W with current root R, try publish using Stage rather than Commit permit and then using writer from foreign instance; both refuse and old root unchanged. Correct Commit permit switches root once and transaction owner, not provider, returns CommittedVolatile.

**REQ-9165EB6D26EDC7365BB3-R156-02.** Storage provider MUST copy only admitted member extent into a pre-reserved bounded output under exact live pin, without interpreting canonical keys or leaking backing references.

**TEST-9165EB6D26EDC7365BB3-R156-02 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R156-02).** NotRun: pin old root, publish successor, request old member into insufficient buffer then correct-size buffer; first no partial output, latter old exact bytes and no latest jump; typed comparator oracle belongs to model.

**REQ-9165EB6D26EDC7365BB3-R156-03.** The physical copy port MUST carry a checked explicitly scoped within-member offset and use the writer-owned counted base pin without creating an independent root selection.

**TEST-9165EB6D26EDC7365BB3-R156-03 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R156-03).** NotRun: In a member of extent 9, copy into reserved slices of length 4, 4, 4 from offsets 0,4,8, expecting 4,4,1 bytes and terminal offset 9. Attempt offset 10 or foreign writer-base pin, assert typed refusal and unchanged output. Verify writer admission captured base pin once; copied member never changes pinned stamp or produces a logical result.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### R157 physical copy, complete inventory and disposal contract

Retain initialized Instance, ReadPin, Writer, PreparedRoot and physical InstalledVolatile only. Extend/refine VolatileStorePort at its existing owner boundary with these conceptual Safe Rust signatures:
    type ReadBorrow; // non-Clone opaque counted owner token
    fn begin_members(&self, permit: &OperationPermit<'_>, pin: &Self::ReadPin,
        scope: MemberAccessScope, grant: RequestGrant) -> Result<Self::ReadBorrow,G1vError>;
    fn inventory_len(&self, permit: &OperationPermit<'_>, borrow: &Self::ReadBorrow)
        -> Result<CheckedMemberCount,G1vError>;
    fn member_shape(&self, permit: &OperationPermit<'_>, borrow: &Self::ReadBorrow,
        ordinal: MemberOrdinal) -> Result<PhysicalMemberShape,G1vError>;
    fn copy_member(&self, permit: &OperationPermit<'_>, borrow: &Self::ReadBorrow,
        ordinal: MemberOrdinal, offset: u64, out: &mut [u8]) -> Result<CheckedExtent,G1vError>;
    fn end_members(&self, permit: &CleanupPermit<'_>, borrow: Self::ReadBorrow)
        -> Result<(),G1vError>;
    fn discard_prepared(&self, permit: &CleanupPermit<'_>, writer: &Self::Writer,
        prepared: Self::PreparedRoot) -> Result<(),G1vError>;
    fn close_admission(&self, permit: &CleanupPermit<'_>, instance: &Self::Instance,
        deadline: CloseDeadline) -> Result<DrainObservation,G1vError>;
    fn retire_instance(&self, permit: &CleanupPermit<'_>, instance: &Self::Instance,
        deadline: CloseDeadline) -> Result<DrainObservation,G1vError>;

One child ReadBorrow is admitted under the same provider mutex against exact live pin/root/incarnation/operation/scope/grant; it protects that root for the entire bounded inventory traversal and multi-chunk copy until drained. It need not borrow provider memory; associated owned token cannot act on another pin/root. Writer base member reads use writer_base_pin's scoped reference to admit a child under the same registry, not an additional base pin. After close/revoke/expiry no new child, existing child protects memory until drain but no further copy/disclosure authorization; output release gates remain owner checked. Count is complete immutable physical inventory for that exact borrow; members are the checked consecutive ordinals [0,count), each with the fixed role/metadata/extent in batch. Out-of-range ordinal or offset refuses before changing output. Each shape is fixed scalar metadata, not borrowed bytes or an allocating data projection. Copy bounds, context and exact member extent recheck on each chunk; empty output never advances, a positive chunk cannot return no progress before exact extent end. Independent complete member count and coverage is required before model certifies absence/complete result. Inventory is private to authorized transaction/model adapter; never expose raw catalog or root shapes, hidden counts, provider ordinal or bytes through public user result. The adapter validates complete typed mapping under granted relevant scope and derives nondisclosing public result/errors.

PreparedRoot stays nonduplicable and provider-owned; discard_prepared consumes exact private unpublished slot only with same writer/instance and cleanup authority. On publish success, consumed token is installed once and cannot be discarded. On publish pre-switch failure the provider owns cleanup of consumed prepared slot or retains unresolved exact charge/fenced state; it cannot silently forget token accounting or report a false release. If caller refuses/cancels before calling publish, explicitly discard. release_pin/release_writer/end_members/discard_prepared consume only originating tokens and acknowledge success only after exact release/detach obligation assigned and resources relinquished as defined by owner; failed or unprovable cleanup retains internal exact owner evidence/charges and fences Unavailable. Close marks gate non-admitting; retire observes Closed only after all child borrows/pins/writer/prepared/cleanup obligations safely drain, otherwise DrainIncomplete, with no new I/O or reopening. No memory reference, durable receipt or public raw-member API.

The codec route is narrowly re-exported from the existing direct encoding dependency at the storage-api owner facade (design exports G1vTypedEncoder/G1vTypedDecoder selecting only admitted existing encoding owner entry roles). It is a pass-through of those exact owner-defined codec types/functions over canonical types::Value; no new encoder, raw-semantic public database API, generic all-codec re-export or direct transaction→encoding/types dependency. The transaction adapter uses model-owned carriers containing the identical canonical value type without naming an independent type. Encoding owns scalar/descriptor-bound row bytes; storage-api owns only the physical grouping/extents, never canonical type or comparator semantics. This does not activate arbitrary CV1 sequences, durable framing or future codec paths.

Scope selection: begin_members also carries an owner-validated MemberAccessScope alongside the current operation permit and grant. MemberAccessScope selects an exact authorized object data partition, an authorized catalog binding metadata view used by catalog owner, or the separately admitted internal transaction maintenance-copy role. It is private typed operation evidence tied to same pin/root/tenant; no raw caller selection or user-data permission inferred from it. inventory_len and member_shape apply to the selected complete view, with consecutive view-relative ordinals resolved privately to the sealed root; raw global count/other-object metadata never crosses an object-scoped read. Owner-authorized maintenance copy of unchanged protected members is internal to private root preparation, not a public read or permission to decode/project unrelated values. Missing required maintenance/copy permission refuses write before preparing an incomplete replacement root. The provider validates exact owner-supplied role/partition against its recorded physical membership and scope, not policy semantics. The maintenance-copy role derives only from the existing current exclusive transaction-owner/root-preparation authority and separately checked retained-root/temporary-byte/work grant at that exact instance, root, writer, operation and deadline; it cannot be carried by a public user read request or invoked as an arbitrary provider traversal. Catalog binding metadata role likewise derives from the existing authorized catalog resolver, not unrestricted enumeration. Transaction/model validate target object identity and authorized projection before decoding any data payload; catalog-internal descriptor validation does not emit other object identities or counts.

Controlling design references: [batch.contract.md](batch.contract.md) · [transaction.contract.md](transaction.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [lib.contract.md](../../samueldb-encoding/src/lib.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-9165EB6D26EDC7365BB3-R157-01.** MUST retain a registered exact child borrow for complete member inventory traversal and checked chunk copies, then drain only originating dependency.

**TEST-9165EB6D26EDC7365BB3-R157-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R157-01).** NotRun: pin root with two members, admit child, enumerate count and both shape extents, copy second member in several positive chunks. Close parent midway; no new child or post-fence copy/disclosure, root retained until registered child drains. Foreign ordinal/borrow and out-of-range offset do not modify output.

**REQ-9165EB6D26EDC7365BB3-R157-02.** MUST dispose consumed private prepared candidate exactly once on discard or pre-switch publish refusal, never release a known installed root via discard.

**TEST-9165EB6D26EDC7365BB3-R157-02 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R157-02).** NotRun: prepare candidate A, cancel before publish and explicitly discard; candidate inventory/charge disappears only after exact disposal, prior root unchanged. Prepare B and inject publication pre-switch refusal: observe owner cleanup or fenced unresolved accounting, not leaked token. Install C successfully, verify no discard can release current C. Close cannot return Closed until pending cleanup drains.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-9165EB6D26EDC7365BB3-R160-01.** The storage port MUST accept checked instance, fence, owner operation reference and exact reachable object extent, returning typed physical progress and receipt facts only. Storage types MUST NOT parse WAL tags, import WAL or transaction orchestration, or mint committed/issued outcomes.

**TEST-9165EB6D26EDC7365BB3-R160-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R160-01).** NotRun: Provide a successful native byte receipt before the transaction owner has verified the reservation and frontier. The engine exposes only scoped physical evidence; no ObjectID or result is issued.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

The existing port is opaque to WAL but did not state how partial write acknowledgement is correlated to the attempted exact subrange and which evidence may leave backend. Clarification applies to the proposed synthetic D1C-ID1 profile only; no new formats or changes to mode1/2 or G1-V.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-9165EB6D26EDC7365BB3-R161-01.** Physical write/barrier ports MUST bind input to qualified StorePort instance/root incarnation, current fence, original owner attempt, exact reachable object identity, checked offset/end and ordered operation sequence. Output MUST separately distinguish known no submission, positively known confirmed prefix, qualified exact-file barrier, and unresolved possible submission. These are semantic carriers inside the existing role, not new public ABI, catalog authority, WAL tag parser or a logical receipt.

**TEST-9165EB6D26EDC7365BB3-R161-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R161-01).** NotRun: Submit bounded reservation bytes at [64,128); report 16 bytes confirmed then missing callback. Verify prefix ends at 80, no proof at 128, no generic stage result presented as barrier, and a receipt from another handle or generation refuses. Config plus old comparable bytes alone cannot recreate scope.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

### Archive-id1 independently injected physical role
Use a separate conceptual ArchiveIoPort (same existing storage-api module): associated opaque qualified immutable source-member borrow, private destination-staging token, immutable published archive observation and scoped read-only scratch token. No public raw-path setters or writable database instance tokens. Methods: acquire exact member range under source cut pin and owned scoped grant; read_exact_range returns complete charged bytes or classified refusal (a short extent is not success); create exclusive fresh destination in separately authorized trusted directory; append exact checked staged extent preserving original attempt/offset and confirmed range; barrier_staged returns qualified exact file bytes/length proof; publish_absent_target consumes the current staging claim under exclusive qualified same-parent destination custody, records rename and independent parent barrier, then returns immutable physical publication observation. Ambiguity retains original destination attempt and identity until independently resolved; never overwrite, retry under a new name automatically or issue Published from readback. Scratch inspection has no CURRENT/live native root, lock/writer or upgrade method, only counted scoped immutable evidence, private staging and owner cleanup. Return physical facts only. Backup owns qualified archive and expected-cut proof and can release source pins only when exact dependent work drains; no provider callback under transaction/registry lock. Existing durable writer port and G1-V port remain separate. No new dependency or public stable ABI.

Controlling design references: [instance.contract.md](instance.contract.md) · [file.contract.md](../../samueldb-storage-native/src/file.contract.md) · [io.contract.md](../../samueldb-storage-native/src/io.contract.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [restore.contract.md](../../samueldb-backup/src/restore.contract.md).

**REQ-9165EB6D26EDC7365BB3-R162-01.** The archive physical role MUST publish only exact authorized absent-target immutable bytes after file and parent barriers, and never issue any database writer authority from archived bytes.

**TEST-9165EB6D26EDC7365BB3-R162-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R162-01).** NotRun: under exclusive synthetic destination admit candidate, then inject possible rename and unknown parent barrier; retain original attempt, no Published, no alternate retry or overwrite. Separate read-only scratch proves no writable token; denied source extent does not advance stage.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Existing abstract provider interfaces may carry scoped opaque owner-verified proof references only once independently reviewed for a future protected candidate. Require exact same admitted root, StoreID, provider/authority generation, custody epoch, immutable range and expected object role; pass current verified authenticity and freshness evidence separately from structural digest. Until exact protected ports and authority qualification are decided, no authorized protected handle or Ready is supplied here. Do not expose raw keys, plaintext, provider handles, allocation or commit authority through this API.

Controlling design references: [instance.contract.md](instance.contract.md) · [capability.contract.md](capability.contract.md) · [transaction.contract.md](transaction.contract.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-9165EB6D26EDC7365BB3-R163-01.** MUST preserve current scope and separate structural range proof from authenticated/freshness proof before any protected owner read result.

**TEST-9165EB6D26EDC7365BB3-R163-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R163-01).** Proposed NotRun: provide two inert observations with same structural digest and different authority scope references; reject mismatched observation without returning data or a readiness claim.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [iterator.contract.md](iterator.contract.md) · [batch.contract.md](batch.contract.md).

**REQ-9165EB6D26EDC7365BB3-R167-01.** Storage engine port MUST preserve the existing begin_members/inventory_len/member_shape/copy_member/end_members physical seam for Q0; exact prior pinned root, existing scoped view and complete structural range are required without new Catalogue iterator or public layout. End_members success indicates exact physical drain, never logical exhaustion/authorization, and failure leaves provider-owned tracked cleanup.

**TEST-9165EB6D26EDC7365BB3-R167-01 (NotRun; verifies REQ-9165EB6D26EDC7365BB3-R167-01).** NotRun: Scoped count 4, child successfully copies 3 extents then stops on the fourth; successful physical drain alone grants no logical terminal proof. Substitute an unrelated pin and receive typed refusal before any tracked copy.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.

## Revision 209 — exact non-disclosing liveness check for existing pins

This clarifies the existing R156/R157 volatile physical port only. A typed adapter can derive a missing-object result or an empty range without reading physical member bytes; absence of a member traversal MUST NOT bypass current physical pin validation. The implementation seam is `validate_read_pin(&OperationPermit, &ReadPin) -> Result<()>`. It borrows the original counted read pin (or exact writer-owned base pin), applies the existing provider-private instance, owner, child, phase, scope revision, root identity and fresh monotonic deadline checks, and returns no contents, root metadata, policy decision, data permission or durable evidence. It does not open a new pin, allocate, add a borrow, select another snapshot, inspect any member or introduce another authoritative release gate. The transaction owner still validates authorization, input and actual result; the Core current operation and cleanup boundaries still apply. Providers MUST refuse a foreign/closed/revoked/expired original pin, even when the logical result would be empty. No new package, dependency or external wire ABI is activated.

**REQ-9165EB6D26EDC7365BB3-R209-01.** Existing provider-owned liveness proof MUST precede an otherwise authorized successful no-content result; neither metadata-derived absence nor equal bounds establish a current pin.

**TEST-9165EB6D26EDC7365BB3-R209-01.** The local synthetic fixture must observe healthy empty results, exact expiry and foreign/revoked refusals, no new physical view, and the original pin's exact cleanup. Result release and production provider qualification remain separate evidence. Refer to the matching verified-file register for executed subsets; no hosted, durable or production claim.


## Revision 214 — original writer LV5 cancellation and synthetic observation

### Exact original writer cancel port
The approved LV5-only refinement adds `VolatileStorePort::cancel_writer(&CancelPermit, &Instance) -> Result<CancellationObservation>`, forwarding the original Core-issued permit. Its exact instance, scope and child sequence/generation identify the original counted writer, not a raw writer ID, a replacement attempt or an independent cleanup authorization. The actual provider publication gate arbitrates the observation `AppliedBeforePublication` versus `PublicationAlreadyWon`; the latter is an inert statement that the original physical publication won, never a logical receipt, durability, historical resolver or undo right. A same live writer already marked cancelled or published may yield the same physical observation if the original Core right is still valid; no stale or foreign child gains access. A caller must not infer a successful cancellation from merely asking or from an unsupported adapter.

**REQ-9165EB6D26EDC7365BB3-R214-01.** The port MUST forward exact original writer cancellation into the same actual provider gate as publication and MUST NOT create a new instance, grant, root selection, cleanup right or logical outcome.

**TEST-9165EB6D26EDC7365BB3-R214-01.** Execute actual LV5 before/after gate controls over the original writer, exact prior/new cut, pre-check cancellation refusal and post-install known success, and reject stale/foreign controls; runtime evidence is retained in the corresponding verified-file register, not inferred from this declaration.


## Revision 216 — Exact Q0 provider observation

**REQ-9165EB6D26EDC7365BB3-R216-01.** The VolatileStorePort MUST default-refuse the optional original-pin clock binding and provide no unproved failed-borrow drain. A qualified provider returns its actual borrowed SyntheticClock, original checked pin lifetime and operation deadline, and sampled monotonic floor while holding only its physical gate, with no independent disclosure grant. A subsequent floor observation cannot extend the initial deadline. Failed admission may be treated as drained only by positive owner observation of exact original pin and absence of retained member borrows.

**TEST-9165EB6D26EDC7365BB3-R216-01 (NotRun for complete production contract).** Observe actual Memory pin binding in the registered native Q0 host; expiry or unavailable/regressing clock refuses and does not renew the original deadline. Try another provider without qualified Q0 methods; it refuses before query staging. Do not count this as durable clock/provider qualification.


## Rev223 — exact D1C physical interface prerequisite

**REQ-9165EB6D26EDC7365BB3-R223-01.** DurableStorePort owns opaque instance/object/fence/observation types; non-overridable checked entry verifies original attempt, exact retained grant and actual provider check_binding before submit/barrier. inspect_observation verifies provider origin separately; recheck current physical binding for positive evidence. Possible submission errors never establish pre-submission refusal; native adapter qualification remains held.

**TEST-9165EB6D26EDC7365BB3-R223-01 (NotRun in documentary design; verifies REQ-9165EB6D26EDC7365BB3-R223-01).** Actual external synthetic Core owner fixture uses submit_checked, partial [64,80) plus unknown, exact file barrier, stale fence loses positive proof, and refuses new dispatch; selected build uses no added dev edge.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.


## Rev224 — exact physical file-pair owner check

**REQ-9165EB6D26EDC7365BB3-R224-01.** Generic provider check_object_coordinate independently checks exact writer16/object-number coordinate against the actual bound reachable file and original attempt/current fence; no WAL tags parsed and no conversion from opaque physical ID. Unknown provider coordinate support refuses. WAL calls before possible submission and around separate barrier; stale current proof cannot promote old confirmed prefix.

**TEST-9165EB6D26EDC7365BB3-R224-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R224-01).** Actual selected native synthetic fixture wrong writer and object-number both refuse before any append, followed by correct original bound append and exact independent readback. No effect or production proof from raw identity.


### Rev225 — independent actual-prefix comparison

**REQ-9165EB6D26EDC7365BB3-R225-01.** Before a complete WAL batch or segment seal can reach possible submission, the provider MUST compare every byte in the original prefix `[0, binding.extent().offset())` against that exact reachable file under the same current instance, original binding, object and fence; the observed file extent MUST be exactly the binding offset. Prefix comparison cannot promote a caller's candidate scan or equal digest to physical evidence. The provider MUST charge read and verification work to the originating grant, refuse an unsupported role before submission, and recheck live identity and current append position. No proof may be transferred to another extent, scope, object or operation. Storage API specifies this boundary, not WAL semantics, native identity policy or logical commit.

**TEST-9165EB6D26EDC7365BB3-R225-01.** A provider without independent prefix support refuses; qualified private fixture tests compare exact prefix and reject changed content, offset, stale fence and foreign object before possible submission. A later unknown submission remains unknown rather than retrying from caller evidence. Verify existing volatile and durable profiles independently.


## Rev227 — original durable host identity and post-barrier reinspection

**REQ-9165EB6D26EDC7365BB3-R227-01.** Exact written prefix comparison is a distinct default-refusing provider method requiring current original dispatch, sole original successful file barrier and exact full current reachable byte extent ending at binding.extent().end(). A caller digest, prefix length alone, successful submission without barrier or prior/later dispatch MUST NOT qualify. No logical authorization or receipt follows.

**TEST-9165EB6D26EDC7365BB3-R227-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R227-01).** Actual Native fixture checks pre-barrier refusal, exact positive after separate file barrier, same-size changed byte/short prefix/wrong original sequence refusal. Prior exact prefix-before-append behavior unchanged. Actual execution evidence is recorded separately.


## Rev228 — actual genesis anchor and first physical reserve

**REQ-9165EB6D26EDC7365BB3-R228-01.** check_clean_genesis default refuses. Positive provider observation requires same current original Reserve attempt, exact initial empty prefix extent 64, no prior append authority consumed, actual originally published clean manifest and current slot, exact original Store.meta, current file/parent evidence and active WAL header. This qualifies only the private physical first-reserve prerequisite, not recovered logical Ready or receipt; subsequent actual operations need independent live bindings and owner checks.

**TEST-9165EB6D26EDC7365BB3-R228-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R228-01).** Actual original Reserve fixture before first append checks positive, tampered same-size Store.meta and unexpected CURRENT.B refusal; post-append clean qualification must refuse. Original exact written-prefix controls still pass. Actual execution evidence is separate.


## Rev229 — exact original uncertainty fencing

**REQ-9165EB6D26EDC7365BB3-R229-01.** When original append may have submitted and separate barrier, complete written-prefix reinspection, cancellation or original cleanup cannot conclude, a selected provider must accept only exact original possible-submission disposal via fence_original_uncertain. Default refuses unsupported. This hook MUST NOT imply terminal result, safe retry, rollback or authority to fence any successor; caller must preserve Unknown even if provider refuses. Current live attempt admission is not required for disposal, but exact original provider/instance/object/fence and scope/dispatch/sequence/grant evidence are mandatory.

**TEST-9165EB6D26EDC7365BB3-R229-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R229-01).** Actual Native cross-linked fixture verifies loss of original genesis anchor before barrier and failed written-prefix check after actual barrier; exact original poison idempotent, another operation sequence refuses, retained original bytes not erased, no recovery admission. Actual execution evidence is separate.


## Rev231 — exact live read-side confirmed prefix

**REQ-9165EB6D26EDC7365BB3-R231-01.** A distinct check_confirmed_read_prefix provider seam defaults to Unsupported. A selected owner MUST verify the fresh live Read permit with no original write operation, exact instance/scope/current retained native root/media/object pair, previous actual successful write sequence and complete previously confirmed prefix, rechecking resource attempt provenance and liveness both before and after actual full-byte observation. Caller bytes, expected length, remembered permission and barrier fact alone MUST NOT qualify; this observation is only a physical source recheck, not read authorization or logical release.

**TEST-9165EB6D26EDC7365BB3-R231-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R231-01).** Cross-dispatch actual native fixture: exact previous confirmed bytes qualify, wrong sequence/pair/grant, tampered same-length bytes, extra suffix and absent genesis parity refuse. No logical completion is inferred. Actual execution evidence is recorded separately.


## Revision 241 — Exact local typed historical point fixture comparison

**REQ-9165EB6D26EDC7365BB3-R241-01.** A caller supplies inert independent source/base/extent/cut labels and original immutable object identity plus canonical key and actual descriptor observation. begin MUST require exact fixture labels, after-base commit scope, valid non-bootstrap object, nonzero descriptor creation no later than selected F, descriptor epoch not above selected E or creation, actual complete canonical relation (not KV), and canonical primary key through existing Encoding. Retain borrowed descriptor bytes and creation coordinate, original key and exact opaque resource attempt lineage. observe consumes original descriptor/key fixture, verifies same source/cut/object/descriptor creation, complete exact descriptor and key bytes, aggregate input extent, and exact historical version greater than creation and no later than F. Actual live row validates complete canonical field order/domain and primary key equality. ReportedAbsent remains a report, distinct from Tombstone and Live; Unavailable refuses, never absence. Every checked access and comparison, including cancel/mismatch and chunk loops, is metered to the exact original lineage. No allocation by the fixture state; underlying Encoding checked temporary value allocations settle explicitly. Fact exposes inert original bytes to its fixture consumer; check_original revalidates original lineage and cancellation before materializing any consumer candidate. finish consumes the fact, rechecks lineage and cancellation and returns only private local typestate completion, no provider callback, no real drain witness, source lease, auth or release. Directly borrowed fact views cannot be used after consumption; callers independently retaining original raw fixture bytes are not claimed drained. Neither equal raw labels nor local completion proves source origin or complete retained verified history. Actual typed source adapter and shared Core release/policy/pin gate remain separate owner approval.

**TEST-9165EB6D26EDC7365BB3-R241-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R241-01).** Actual selected wide Integer key 9007199254740993 and Decimal row, exact reported absence/tombstone/live distinctions, changed extent/descriptor/key/creation, future or precreation row, malformed/trailing/primary mismatch, unavailable, sibling grant, cancellation, checked cleanup. Private constructors and stale borrowed fact compile-refuse. Detached actual typed source fixture tests remain separately recorded, without source enrollment/drain/auth/public transfer.

Actual selected local evidence is maintained separately; production historical qualification and CI admission remain held.


## Revision 243 — Original detached completion association

**REQ-9165EB6D26EDC7365BB3-R243-HISTORY-01.** An optional noncopyable nonzero-sized borrowed marker can attach to one historical fixture fact only once under exact original attempt lineage. The private concrete owner retains its own marker and requires exact pointer identity in returned completion; same-valued foreign marker, raw unbound neutral fact, rebind and wrong lineage refuse. No caller label alone qualifies original source, no real Core/Security witness, no provider drain or production permission. Fact and completion borrow marker through their own lifetime; origin check is metered and cancellation-aware; no additional owned allocation or resource custody.

**TEST-9165EB6D26EDC7365BB3-R243-HISTORY-01 (NotRun as full design evidence; verifies REQ-9165EB6D26EDC7365BB3-R243-HISTORY-01).** Selected unit exercises exact original marker, same-valued foreign marker, unbound completion, refused rebind and known settlement; existing three fixture tests and compile-negative tests remain. Clippy and prior graph.

Actual selected diagnostic evidence is separate; production source, policy and release qualification remain held.


## Revision 244 — single original neutral fixture marker

**REQ-9165EB6D26EDC7365BB3-R244-ORIGIN-01.** The original nonzero-sized borrowed marker is not reusable: exactly one association and at most one exact matching completion observation. Internally atomic Fresh → Bound → CompletionObserved using checked compare-exchange, never reset even if original fact abandoned. Fact rebind and a second fact attempting same original marker refuse, including an independent nonempty base/cut and independent attempt lineage. Successful completion observation must compare original borrowed marker pointer and exact original grant lineage, then consume the marker's Bound state atomically. Failed foreign identity, wrong lineage or cancellation checks before compare-exchange do not consume genuine original marker. A successful marker observation is local diagnostic completion only, not synchronization of actual revocation/cancellation against a provider or Core final transfer. No allocations, external callback, new dependencies, new public methods, or real source/permission/physical-drain authority. The concrete owner holds marker private and must still verify original slot, current policy, actual retained source and known local completion separately. Preserve old unbound diagnostic facts; unchanged pre-base row versions remain valid at an after-base selected cut when actual owner supplies them.

**TEST-9165EB6D26EDC7365BB3-R244-ORIGIN-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R244-ORIGIN-01).** Reproduce same marker duplicate association across exact independently admitted nonempty fixture attempts on preceding code. After correction, accept exact immutable pre-base row version F4 at base F6/selected F9 and original marker; reject another source/base/cut under same marker, foreign original and cancelled completion, later valid original completion succeeds once, retry/rebind refuses. Use actual simultaneous scoped-thread attach requests and same-original independent descendant grants competing for exact completion, observe one winner each, zero retained grant custody afterwards. Existing selected fixture and profile tests independently preserved. Actual scoped local evidence is recorded separately, not production assurance.


## Revision 252 — Explicit B1 checkpoint-only historical fixture shape

**REQ-9165EB6D26EDC7365BB3-R252-01.** Existing history-point-fixture H1 begin requires independently expected nonzero source/extent identity and commit strictly later than base. Separate begin_b1 requires nonzero source B1 footer, no H1 extent marker, exact positive base==commit and valid exact catalog epoch. Never infer earlier historical range or permit B1 through H1 constructor. Both accept only exact same observed descriptor/binding/object/typed key and existing checked row observation grammar. Result remains inert borrowed diagnostic evidence, no actual source or policy proof.

**TEST-9165EB6D26EDC7365BB3-R252-01 (NotRun in design; verifies REQ-9165EB6D26EDC7365BB3-R252-01).** Exact selected B1 point with canonical descriptor and live row at checkpoint, wrong/nonzero extent, mismatching base cut, zero footer, invalid catalog epoch and H1 constructor reject ambiguous/substituted shapes. Existing H1 suite remains unchanged. Scoped evidence separate.
