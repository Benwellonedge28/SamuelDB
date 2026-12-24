---
document_id: "SDB-DOC-A04BFFB13C740138EE7C"
title: "Rust contract: crates/samueldb-storage-native/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/lib.contract.md"
implementation_path: "crates/samueldb-storage-native/src/lib.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A04BFFB13C740138EE7C-813FFB0E44","REQ-A04BFFB13C740138EE7C-6D2BA34116","REQ-A04BFFB13C740138EE7C-R151-01","REQ-A04BFFB13C740138EE7C-R151-02","REQ-A04BFFB13C740138EE7C-R195-01","REQ-A04BFFB13C740138EE7C-R196-01","REQ-A04BFFB13C740138EE7C-R197-01","REQ-A04BFFB13C740138EE7C-R222-01","REQ-A04BFFB13C740138EE7C-R224-01","REQ-A04BFFB13C740138EE7C-R225-01","REQ-A04BFFB13C740138EE7C-R226-01","REQ-A04BFFB13C740138EE7C-R245-01","REQ-A04BFFB13C740138EE7C-R246-01","REQ-A04BFFB13C740138EE7C-R249-01","REQ-A04BFFB13C740138EE7C-R250-01"]
test_ids: ["TEST-A04BFFB13C740138EE7C-A2E94225D0","TEST-A04BFFB13C740138EE7C-1559B87472","TEST-A04BFFB13C740138EE7C-988B5DEC8E","TEST-A04BFFB13C740138EE7C-R151-01","TEST-A04BFFB13C740138EE7C-R151-02","TEST-A04BFFB13C740138EE7C-R195-01","TEST-A04BFFB13C740138EE7C-R196-01","TEST-A04BFFB13C740138EE7C-R197-01","TEST-A04BFFB13C740138EE7C-R222-01","TEST-A04BFFB13C740138EE7C-R224-01","TEST-A04BFFB13C740138EE7C-R225-01","TEST-A04BFFB13C740138EE7C-R226-01","TEST-A04BFFB13C740138EE7C-R245-01","TEST-A04BFFB13C740138EE7C-R246-01","TEST-A04BFFB13C740138EE7C-R249-01","TEST-A04BFFB13C740138EE7C-R250-01"]
referenced_requirement_ids: ["F09","F10","F22","P099"]
prior_document_sha256: "0db3911eb77b492a32e0a4cd6b4482d9c64a626e3415b57eec025a322abfeabb"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "14a332181ca72f43963ec715845574e823f93270781639637b0bae108ad5062f"
paired_requirement_tests: [{"requirement":"REQ-A04BFFB13C740138EE7C-R151-01","test":"TEST-A04BFFB13C740138EE7C-R151-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R151-02","test":"TEST-A04BFFB13C740138EE7C-R151-02","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R195-01","test":"TEST-A04BFFB13C740138EE7C-R195-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R196-01","test":"TEST-A04BFFB13C740138EE7C-R196-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R197-01","test":"TEST-A04BFFB13C740138EE7C-R197-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R222-01","test":"TEST-A04BFFB13C740138EE7C-R222-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R224-01","test":"TEST-A04BFFB13C740138EE7C-R224-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R225-01","test":"TEST-A04BFFB13C740138EE7C-R225-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R226-01","test":"TEST-A04BFFB13C740138EE7C-R226-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R245-01","test":"TEST-A04BFFB13C740138EE7C-R245-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R246-01","test":"TEST-A04BFFB13C740138EE7C-R246-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R249-01","test":"TEST-A04BFFB13C740138EE7C-R249-01","status":"NotRun"},{"requirement":"REQ-A04BFFB13C740138EE7C-R250-01","test":"TEST-A04BFFB13C740138EE7C-R250-01","status":"NotRun"}]
r195_review: {"disposition":"Scoped pure interface candidate; previous approved scope unchanged","remaining_gate":"Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure opaque native page view fixture pending scope approval; actual native page registry/checksum/host/provider/protected frame format remained held, prior native extent/D1C unchanged."}
r197_review: {"disposition":"Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun","remaining_gate":"P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed."}
---

# Rust contract: crates/samueldb-storage-native/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/lib.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for storage-native; bind declared sibling modules (allocator, checksum, file, free_space, io, manifest, page, page_id, recovery, segment), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Provider façades preserve proof and format boundaries (R082)

Expose native physical open and declared layout descriptors separately from logical replay and service readiness. A native handle reports facts about the qualified root and immutable members; do not re-export raw mutable file handles, key material or unchecked publication helpers. A build selecting native storage must neither promote protected writable mode nor provide a path around explicit recovery verification by importing the façade.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-004](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-004), [M06-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-010), [M56-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-012), [M56-020](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-020), [M57-021](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-021).

Arrange durable native storage, manifest authority and recovery as independent evidence producers cooperating within a named profile. A read of the last valid object without evidence of the qualified barrier and winning manifest cannot claim durable success. Test process restart from stable previously committed media and compare both exact rows and original scoped receipts to a separate oracle.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Expose native physical open separately from logical replay; mutable file paths, raw trust or unsigned descriptors cannot configure a new ordinary writer. Apply profile gate before returning native handles and unwind optimistic private opens on failure. Fixture verified native layout with unqualified logical replay/profile still has no writable Ready. Import does not create a store or activate P1R1.

## Paired interface R092 · P05

[Integration rule P05](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p05) · [Counterpart](../../../crates/samueldb-storage-native/src/allocator.contract.md).

P05 consumer/encapsulation counterpart for storage-native/src/allocator: expose native operations and qualified descriptor references while keeping mutable allocation leases internal to owned staging. Check authority and exact state before transfer; cleanup only after isolation/no-surviving-owner evidence, never from a feasible capacity estimate. Fixture publicly supplied matching offsets/length do not recreate an allocator lease or expose writer readiness; unresolved publication remains charged.

## Implementation acceptance R097-STORAGE-20

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PHYSICAL-OPEN-NO-LOGICAL-BOOTSTRAP: open valid qualified native root, retain exact structural member observations, then inject missing recovery-required authority outside physical façade. Physical handle may describe exact scope but cannot produce ordinary Ready. Preserve required pins for owning recovery while draining failed caller inspection resources. Valid owner-driven acceptance follows separately; importing façade or receiving native file capability cannot enable protected writable mode.

## End-to-end schedule R101-S05-1

[Implementation schedule S05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s05) · [Step 2](../../../crates/samueldb-storage-native/src/page.contract.md#end-to-end-schedule-r101-s05-2) · [Step 3](../../../crates/samueldb-recovery/src/scrub.contract.md#end-to-end-schedule-r101-s05-3). Documentary acceptance only; not executed.

S05 physical qualification, phase 1: open existing native qualified scope with independent manifest/physical route, obtaining narrow structural observations and no logical readiness. Inject loss of physical source continuity while trying to reopen; retain exact selected identity and report failed physical observation, not fallback to another root. Close refused handles while preserving specific member proof dependencies held by owner.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: for synthetic D1C native physical façade, trace exact root/open, verified structural objects and subsequent recovery-owner handoff separately. Independent fault leaves all layout bytes readable but omits qualified replay authority; physical inspection can report facts, not ordinary writable Ready. Library import, raw file exposure or fallback to prior readable authority is no-go. Dispose only private refused handles after drain.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: build native physical port against storage-api, encoding, qualified platform/security evidence and scoped resources; expose descriptors and owner-qualified native handles after bootstrap and immutable-member checks, not logical recovery or provider replacement. Qualified D1C open facts cross into composing/recovery scope later, never through a dependency on recovery. Unsupported required protected profile or incomplete authority leaves native inspection isolated.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Use exact scoped provider capability and current opened store evidence before returning the native storage port. A missing parent barrier, wrong store identity or unresolved native recovery does not qualify Ready, and must not silently select memory or a replacement store. Release request-local candidate resources; keep owner evidence and restore eligibility only by separately verifying the same intended profile and store.

## Master clause reconciliation R119 M12-002

[Pinned master clause M12-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L609-L609) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-002). Reviewed-partial; design only, runtime NotRun.

A pluggable media adapter may provide authorized byte storage and its qualified primitive facts, but may not decide SamuelDB's manifest winner, identify authoritative logical outcomes or overwrite expected custody. When comparing provider answers, selected object identity and ancestry stay rooted in SamuelDB's owner evidence. An adapter's own row-store transaction outcome is not substitutable as a scoped native-store authority decision.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic local D1C native façade admits physical open only after trusted scope, counterparty provider qualifications and exact selected-root requirements, without logical READY or protected writable grant. Missing required current member or unsupported guarantees keeps ordinary use disabled. Requalify same selected authority through verified structural handoff and separate owning replay/admission; importing native library never creates store.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: public native façade uses only approved storage-api, encoding, platform, security, resource and error interfaces for scoped physical open and publication facts. Do not export recovery-ready or active transaction handles or add dependencies on recovery, backup or concrete product runtime. Unsupported protected/native mode or member damage leaves ordinary use isolated pending owner qualification.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PHYSICAL-FACADE-NOT-RECOVERY, NotRun: qualified local synthetic D1C physical open succeeds in exact structural scope while required logical recovery authority is withheld. Independent owner trace allows physical observations, never ordinary writer admission or old-root fallback. Reviewer checks public handle/proof separation, no raw mutable access and scoped cleanup. Fully qualified control still has separate logical replay/owner activation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L27: Provider façades preserve proof and format boundaries (R082) | Review section |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A04BFFB13C740138EE7C-813FFB0E44 | 12 | requirement_group |
| REQ-A04BFFB13C740138EE7C-6D2BA34116 | 17 | requirement_group |
| TEST-A04BFFB13C740138EE7C-A2E94225D0 | 22 | evidence_group |
| TEST-A04BFFB13C740138EE7C-1559B87472 | 61 | evidence_group |
| TEST-A04BFFB13C740138EE7C-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Narrow native facade exposing only declared physical store/member/open/verification surfaces via reviewed storage-api, encoding, platform, security, resource and error interfaces; no logical replay or writable Ready authority.

Controlling and related design paths: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md).

### Normative behaviour and paired verification

**REQ-A04BFFB13C740138EE7C-R151-01.** MUST gate native capabilities and verified injected provider/root/fence before any mutable handle or ordinary open; never activate storage merely by facade import, raw path, layout proof or unsupported durable/protected request.

**TEST-A04BFFB13C740138EE7C-R151-01 (NotRun; verifies REQ-A04BFFB13C740138EE7C-R151-01).** Import facade under minimal G1-V, observe no native file opens; require durable native with stale provider tuple and assert no Ready or writer; no memory/plaintext fallback (NotRun).

**REQ-A04BFFB13C740138EE7C-R151-02.** MUST preserve private provider/member validation and explicit qualified outcomes; expose physical closure/barriers only to owning coordinator. Do not re-export transaction/recovery authority or silently activate P1R1 reads/writes from a native feature.

**TEST-A04BFFB13C740138EE7C-R151-02 (NotRun; verifies REQ-A04BFFB13C740138EE7C-R151-02).** Compile-check selected public surfaces once source exists; attempt direct recovery-ready mutation via native facade fails. Native physical open with verified members but missing logical recovery proof remains ordinary-service unavailable; private candidate buffers release (NotRun).

### Applicability and open decisions

Native only; separate memory baseline, no SQL/catalog/policy/transaction ownership; no protected write activation.

**Open before D4:** Exact public Rust surface, build profile activation and reviewed platform/security provider evidence remain open.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `allocator.rs`, `checksum.rs`, `file.rs`, `io.rs`, `lib.rs`, `manifest.rs`, `recovery.rs`, `segment.rs`. Exclude from this cell: `free_space.rs`, `page.rs`, `page_id.rs`, `protected_frame.rs`. Role: Plain native immutable object, checked physical allocation/extent, checksum, same-parent descriptor publication, verified availability, segment and physical recovery diagnostics; no page tree/protected formats, free-space reuse or logical redo. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [allocator.contract.md](allocator.contract.md) · [checksum.contract.md](checksum.contract.md) · [file.contract.md](file.contract.md) · [io.contract.md](io.contract.md) · [manifest.contract.md](manifest.contract.md) · [recovery.contract.md](recovery.contract.md) · [segment.contract.md](segment.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Archive-id1 selects the same eight native source modules and excludes page/page_id/free_space/protected_frame. In shared file/io/manifest/recovery/allocator/segment boundaries, source member descriptors are immutable pinned read extents and destination is separately authorized private archive staging or read-only verification scratch, never a copied writable native root. Native implements the abstract archive physical read/write-staging/namespace/file barrier role via existing storage-api. Verify exact trusted exclusive destination directory custody and absent target under that gate before same-parent rename; if no proof or target exists, refuse without overwrite. No native business H/receipt proof, recovery coordinator import, activation of writer from archive, arbitrary source path or destructive reclaim.

Controlling design references: [file.contract.md](file.contract.md) · [io.contract.md](io.contract.md) · [lib.contract.md](../../samueldb-storage-api/src/lib.contract.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md).

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 195 — Candidate design closure

### Native-extent-v1 private isolated facade
Expose opaque admitted synthetic physical medium inventory and pure locator/retirement/allocation candidate calculation only under separate default-off native-extent-v1; actual native storage/format/page/host authority excluded. Keep exact D1C-ID1/archive-id1 selectors and prior source graphs unchanged. Candidate returns a validated immutable interval ledger; it cannot be turned into actual root/physical I/O/reclaim or durable identity. Selected source set lib/page_id/free_space only; Resource/Error edge, no host effect. Positive private exact source-locator and reusable range model, no generalized native page codec. Same-source tests separately NotRun.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [page_id.contract.md](page_id.contract.md) · [free_space.contract.md](free_space.contract.md).

**REQ-A04BFFB13C740138EE7C-R195-01.** Native facade MUST expose positive scoped pure interval proposal independently of all existing real/provider profiles without unchecked locator/credit construction.

**TEST-A04BFFB13C740138EE7C-R195-01 (NotRun; verifies REQ-A04BFFB13C740138EE7C-R195-01).** NE-02: selected pure fixture resolves exact locator and returns candidate allocation, cannot supply it as host page handle. Import/default selects no provider; previous D1C behavior unchanged. NotRun.

**Design handoff disposition:** Scoped pure interface candidate; previous approved scope unchanged.

**Remaining gate:** Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Separate default-off native-page-v1 only lib/page.rs plus Resource/Error. Positive pure fixture page encode/complete decode and independent expected opaque bytes comparison under exact source context. No real page lookup/allocated extent/provider, F1/BT/columnar/LSM frame assignment, protected decrypt or store write; native-extent-v1 and D1C/archive-id1 exact prior graphs unchanged. No combined feature union. Actual native format/crypto qualification separate.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [03-native-storage-protocol.md](../../../docs/implementation/03-native-storage-protocol.md).

**REQ-A04BFFB13C740138EE7C-R196-01.** Native page facade MUST expose exact positive private opaque fixture view without physical provider or protected-mode fallback.

**TEST-A04BFFB13C740138EE7C-R196-01 (NotRun; verifies REQ-A04BFFB13C740138EE7C-R196-01).** NP-01: explicitly selected synthetic page gives opaque checked payload; no API to install root or access host; default inert. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure opaque native page view fixture pending scope approval; actual native page registry/checksum/host/provider/protected frame format remained held, prior native extent/D1C unchanged..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Separate proposed default-off p1r1-frame0 source selector selects only existing lib.rs, checksum.rs, protected_frame.rs, using Encoding p1r1-frame-digest0, Resource/Error only as direct normal edges. Expose positive private synthetic framing metadata preparation with exact scope/extent and original CRC/header digest/AAD/nonce, no ciphertext view outside private operation, plaintext/key/provider/schema/writer/durable capability. Existing P1R1 operational protected-frame authentication remains unavailable without separately qualified Security provider and context; do not issue actual operational verified-frame type from structural fixture. No combined selector with native-page-v1, native-extent-v1, D1C-ID1/archive-id1 or future protected live profile; prior approved exact graphs unchanged. Same-source private tests only, no actual runtime or code.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [protected_frame.contract.md](protected_frame.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [checksum.contract.md](checksum.contract.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md).

**REQ-A04BFFB13C740138EE7C-R197-01.** Storage-native facade MUST preserve isolated positive P1R1-FRAME0 framing role without granting authentic protected payload or enabling old profiles.

**TEST-A04BFFB13C740138EE7C-R197-01 (NotRun; verifies REQ-A04BFFB13C740138EE7C-R197-01).** PF-197-LIB: explicitly selected private structurally valid fixture returns StructuralFrameMetadata; attempt convert to operational/authenticated frame or plaintext unavailable. Default inert; D1C exact role/graph unchanged. NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — Scoped synthetic native implementation

**REQ-A04BFFB13C740138EE7C-R222-01.** The selected private synthetic facade admits exact immutable native extent proposals or exact opaque page fixtures separately. No provider, raw host root, or production format capability follows.

**TEST-A04BFFB13C740138EE7C-R222-01 (verifies REQ-A04BFFB13C740138EE7C-R222-01).** NE-02 and NP-01 selected smoke fixtures exercise only their respective modules, mixed feature compilation refuses. Local verification evidence is recorded separately; actual host, durable and production qualification remain NotRun.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-A04BFFB13C740138EE7C-R224-01.** Exact eight selected existing D1C-ID1 source roles allocator/checksum/file/io/lib/manifest/recovery/segment. Plain native synthetic fixture mechanics only; incompatible independently selected pure pages/extents refuse; no logical Ready, actual reopen, protected storage, arbitrary recovery/retirement, or a production provider claim.

**TEST-A04BFFB13C740138EE7C-R224-01 (verifies REQ-A04BFFB13C740138EE7C-R224-01).** Actual selected compiler source inventory and fixture tests. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 225 — Original prefix and physical reopen/staging prerequisite

**REQ-A04BFFB13C740138EE7C-R225-01.** Existing exact D1C-ID1 source set now exposes ReopenInspection, retained physical manifest/candidate observations and StagedRotation (immutable staging only); no writable NativeFence conversion or positive rotation publication. Existing prior pure models remain gated; same exact dependency graph.

**TEST-A04BFFB13C740138EE7C-R225-01 (verifies REQ-A04BFFB13C740138EE7C-R225-01).** Native selected actual fixture reopen/rotation staging tests, prior feature controls. Actual scoped local evidence is recorded separately; production/host qualification, positive non-genesis slot publication and writable reopen remain NotRun.


## Rev226 — exact physical retirement and reinspection

**REQ-A04BFFB13C740138EE7C-R226-01.** Export only opaque RetiredNativeWal under existing selected D1C-ID1 cell with no new dependencies or feature unions; distinguish physical retirement from semantic sealing and publication.

**TEST-A04BFFB13C740138EE7C-R226-01 (NotRun in design; verifies REQ-A04BFFB13C740138EE7C-R226-01).** Strict selected and old isolated native profiles, default-off and mixed-feature refusal. Actual execution evidence is held separately.


## Revision 236 — Isolated P1R1 structural fixture implementation

Exact isolated actual p1r1-frame0 graph contains only root, checksum forwarding and protected_frame private module; named private fault child only in selected cfg(test). No public frame payload, key, writer, provider, restore, or operational authority export. Default and preceding cells retained.


## Revision 239 — Fixture-only scoped export

Export ProcessCrashFixtureCut solely under the separately admitted d1c-process-crash-verify adjunct, from existing io owner. Ordinary NativePort API remains source- and authority-compatible; no callback constructor or interruption type in default/normal D1C. The selected fixture type cannot mint physical completion, semantic receipt, recovered writer or production provider qualification.

**REQ-A04BFFB13C740138EE7C-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-A04BFFB13C740138EE7C-R239-01 (NotRun in contract; actual local verification recorded separately).** Compile exact isolated exported fixture call and negative ordinary D1C unselected import; verify original critical owner graph no new sources.


## Revision 240 — Selected read-only genesis observation exports

ReadOnlyGenesisCapture and ReadOnlyGenesisInspection exist only under the selected d1c-process-crash-verify adjunct and in the existing Native recovery role. They have no ordinary provider trait, MediaTuple, writer, rotation/installation or public durable receipt conversion. No changed default selector or direct dependency edge.

**REQ-A04BFFB13C740138EE7C-R240-01.** Preserve the stated exact non-adopting selected read-only fixture boundary, refuse unqualified identity/content changes and confer no production provider or writable authority.

**TEST-A04BFFB13C740138EE7C-R240-01 (NotRun in contract; actual local evidence recorded separately).** Selected process target compiles; normal D1C/default-off does not expose either type; selected compile-negative conversion to ordinary authority refuses.


## Revision 245 — Concrete inert drain evidence export

**REQ-A04BFFB13C740138EE7C-R245-01.** Export private-field NativeReadDrainIdentity and move-only NativeReadDrained for concrete ReopenInspection only. The inert diagnostic identity does not mint a source pin, writer, read permission, current release authority, OS close guarantee or receipt. Marker settlement method is default-off; Core may separately compare local diagnostic accounting result without a new Native edge.

**TEST-A04BFFB13C740138EE7C-R245-01 (NotRun in design; verifies REQ-A04BFFB13C740138EE7C-R245-01).** Compile-negative forged NativeReadDrained; valid concrete source positive after terminal checked cleanup, independently recaptured label refuses pointer match; ordinary prior tests unchanged. Separate scoped actual evidence archived.


## Revision 246 — Move-only concrete retained read façade

**REQ-A04BFFB13C740138EE7C-R246-01.** Export NativeRetainedRead only under existing historical-diagnostic-drain-fixture. It retains concrete exact Platform read lock and independently charged retention marker, with no direct member-read or writer API, and can release positively only after consuming exact Core postterminal release dispatch through the narrow existing StorageAPI reexport.

**TEST-A04BFFB13C740138EE7C-R246-01 (NotRun in design; verifies REQ-A04BFFB13C740138EE7C-R246-01).** Compile-negative private retained owner construction; actual local contender blocked while retained, foreign identity/attempt and mutation refuse. Scoped local actual evidence recorded separately.


## Revision 249 — Local sealed-tail comparison façade

**REQ-A04BFFB13C740138EE7C-R249-01.** Under existing default-off historical-diagnostic-drain-fixture expose only inert NativeSealedTailExpected and private-field borrowed NativeSealedTail. Do not expose a ready root, live writer seal, target reopen or authority; existing direct dependency set and ordinary D1C unchanged.

**TEST-A04BFFB13C740138EE7C-R249-01 (NotRun in design; verifies REQ-A04BFFB13C740138EE7C-R249-01).** Compile-negative fabricated tail, actual selected owner source comparison, ordinary profile regression and strict Clippy. Scoped actual local evidence separately recorded.


## Revision 250 — Selected-only Native read-only layout façade

**REQ-A04BFFB13C740138EE7C-R250-01.** Export NativeReadonlyB1Layout only through existing default-off historical-diagnostic-drain-fixture. Private concrete target owner is never convertible to NativeFence, FixtureRoot, ordinary reopen, writer or publication. Existing package dependency graph unchanged.

**TEST-A04BFFB13C740138EE7C-R250-01 (NotRun in design; verifies REQ-A04BFFB13C740138EE7C-R250-01).** Compile-negative conversion to NativeFence; actual fresh disjoint selected-only target and independent exact member reads, no ordinary writer open; ordinary D1C regression. Scoped actual local evidence recorded separately.


## Revision 251 — Separate detached archive fixture façade

**REQ-A04BFFB13C740138EE7C-R251-01.** Export NativeDetachedB1 and NativeDetachedB1Layout only under existing default-off historical-diagnostic-drain-fixture and through the existing Platform edge. Their exact independently pinned physically retained archive and selected-only target are private concrete read-only owners, not ordinary writable open, historical provenance, authority, or production publication. No new package/manifest edge.

**TEST-A04BFFB13C740138EE7C-R251-01 (NotRun in design; verifies REQ-A04BFFB13C740138EE7C-R251-01).** Compile-negative detached target conversion and ordinary D1C regression; actual local independent detached archive and target role checks, sibling and alternative equal-byte source denied. Scoped local evidence recorded separately.


## Revision 252 — Distinct selected authority writer fixture and retained detached read façade

Export NativeAuthorityFence/NativeAuthorityPort only under relocation-authority-fixture forwarding existing Platform and StorageAPI selectors; no conversion from this concrete guarded owner to ordinary NativeFence. These expose only local source-assigned existing physical effect mediation, not writable restoration or global authority. Under existing historical-diagnostic-drain-fixture also export NativeRetainedDetachedB1, which retains exact original physical detached archive owner through terminal and exact postterminal checked disposition. Transient provider completion is not physical FD closure or authority.

**TEST-NATIVE-LIB-252-01 (NotRun in design).** Separate selectors, ordinary D1C unaffected, compile-negative guarded fence unwrap, actual selected journal-mediated source operation and separate detached archive retention owner tests. Evidence separate.

## Rev255 scoped physical drain result

Expose NativeSourceDrained only as the opaque result of original Native owner checked disposal in the existing D1C fixture scope. It exposes inert comparison fields, not a writable object, platform fence, original cleanup permit or semantic authority. No new dependency or default profile is introduced. The selected journal-mediated method remains separately feature-gated through the existing relocation authority fixture. Direct external construction is compile-fail verified.

## Rev257 selected original-bound read custody

Re-export NativeDrainedRead and NativeDrainedReadView only under the existing process-verification feature. The proof borrows the exact original read owner, prior Native checked drain and independently expected bytes, and enables only rechecked access to actual retained four-member byte slices. The view is inert data and non-authoritative; no additional feature, dependency, writer provider, logical replay or claim-settlement entry point is introduced.

## Rev258 selected physical disposition result

Expose NativePrivateReadDisposed only under the existing selected process-verification profile. Its original exact opaque comparison is inert physical read-owner disposition (not a Core/Registry claim transfer, authorization, private writer, logical receipt or Resource settlement for another owner). No dependency or default feature activation. Exclusive read-only recheck remains independently selected and does not confer any writer capability.

## Rev259 nonserving private successor custody export

Expose opaque NativePrivateSuccessorCustody only under existing selected process-verification profile. It owns a genuine independently observed exclusive original physical lock, all original charged read observations and checked prior physical dispositions, without conversion to NativeFence or public writer. It is not Core/Registry adoption, typed policy or plan authority, actual append or production qualification. No dependency or default feature activation.

## Rev260 selected private physical export

Export inert NativePriorAppendProvenance only under existing process diagnostic scope, and NativePrivateWritableCustody / NativePrivateWalAppend only under the new separately selected private-staging-dispatch-fixture. Neither ordinary D1C nor process-only/relocation/historical observation gains writable adoption. Actual current private Core permit is forwarded solely via existing StorageAPI dependency, and actual selected Platform private provider via existing Platform edge. No general writer, raw descriptor, public effect receipt or production claim.

## Rev261 exact private row retirement export

Export `NativePrivateRowRetired` and distinct unresolved `NativePrivateRowRetirementHeld` only under the selected private row-recovery profile. An actual private stage must successfully pass the exact distinct postoutcome retirement permit, consume its owned checked actual Platform witness and release physical exclusive custody before this move-only inert provenance is returned. Neither its coordinates nor digest grant an ordinary or further private write. Compile-negative construction and exact linked host tests are distinct evidence.

## Rev262 actual retained next-cut read export

Export `NativePrivateNextRead` only within the separately selected plan-disposition fixture. Exact rooted prior retirement with separately precharged retained plan scope, actual independent fresh full bytes and actual exclusive original lock are required. Forward no ordinary Fence or next write API. Raw construction refuses, no proof solely from ordinal, digest or copied byte equality.

## Rev263 selected actual retained nonserving next custody

Export `NativePrivateNextCustody` solely under the new selected next-owner fixture. Construct only by consuming the existing exact actual fresh physical read owner under the distinct current new Core owner permit; retain unchanged original physical pair, same actual exclusive lock, new independent runtime qualification, and exact next operation. Raw construction and conversion to writable owner refuse; no ordinary dispatch or second append.

## Rev264 exact one-use selected second append owner export

Export `NativePrivateNextWalAppend` only under the separately selected next-dispatch fixture. Construct only from actual retained nonserving next custody and exact genuine Prepared permit with separately validated fresh dispatch lineage. Existing same original physical WAL inode and held exclusive lock persists through provider-only adoption, append/barrier/readback. Raw construction or conversion to general Native writable custody refused; no third operation or ordinary writer/public receipt.
