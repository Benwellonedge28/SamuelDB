---
document_id: "SDB-DOC-74AF4292F2586DC13E6D"
title: "Rust contract: crates/samueldb-storage-native/src/checksum.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/checksum.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/checksum.contract.md"
implementation_path: "crates/samueldb-storage-native/src/checksum.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-74AF4292F2586DC13E6D-813FFB0E44","REQ-74AF4292F2586DC13E6D-6D2BA34116","REQ-74AF4292F2586DC13E6D-R151-01","REQ-74AF4292F2586DC13E6D-R151-02","REQ-74AF4292F2586DC13E6D-R197-01","REQ-74AF4292F2586DC13E6D-R224-01"]
test_ids: ["TEST-74AF4292F2586DC13E6D-A2E94225D0","TEST-74AF4292F2586DC13E6D-8B424E012D","TEST-74AF4292F2586DC13E6D-FCECD3959D","TEST-74AF4292F2586DC13E6D-R151-01","TEST-74AF4292F2586DC13E6D-R151-02","TEST-74AF4292F2586DC13E6D-R197-01","TEST-74AF4292F2586DC13E6D-R224-01"]
referenced_requirement_ids: ["F09","F10","F22","P099"]
prior_document_sha256: "40ee40aa5747e95acd10f86dd2e0a68771f41ae3c5ef14bce0c1058c4b07aa63"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "89bd27ee096120e9c2b7898bc86261c974419f5c34e1a1309d9f275f74ce6849"
paired_requirement_tests: [{"requirement":"REQ-74AF4292F2586DC13E6D-R151-01","test":"TEST-74AF4292F2586DC13E6D-R151-01","status":"NotRun"},{"requirement":"REQ-74AF4292F2586DC13E6D-R151-02","test":"TEST-74AF4292F2586DC13E6D-R151-02","status":"NotRun"},{"requirement":"REQ-74AF4292F2586DC13E6D-R197-01","test":"TEST-74AF4292F2586DC13E6D-R197-01","status":"NotRun"},{"requirement":"REQ-74AF4292F2586DC13E6D-R224-01","test":"TEST-74AF4292F2586DC13E6D-R224-01","status":"NotRun"}]
r197_review: {"disposition":"Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun","remaining_gate":"P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed."}
---

# Rust contract: crates/samueldb-storage-native/src/checksum.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/checksum.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact stored bytes and registry profile produce or verify CRC32C evidence.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep corruption detection separate from authenticated storage evidence.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
IntegrityMismatch reports a failed checksum without exposing original row bytes.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Flip a payload bit and verify CRC rejection without treating valid CRC as authentication.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Compute CRC32C on each format's exact documented raw-byte domain and require equal result across streaming partitions. CRC match alone does not prove identity or authenticity; copied bytes still require expected object verification.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M13-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-010), [M39-079](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-079).

Use format-defined checksum algorithm and exact covered bytes, with profile-specific exclusion of checksum fields only when the governing layout says so. Check independently known fixture vectors and a segmented read of the same byte stream; partial reads cannot establish whole-object success. A checksum recomputed for modified data still cannot satisfy independently anchored object identity or protected authentication.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input format-selected covered exact slices and stored CRC32C; output structural integrity result only. Feed slices in the prescribed order under the read grant without concatenating unchecked lengths; do not include bytes excluded by that specific frame contract. Release each temporary slice after hashing. F1 prefix/payload split at any read boundary gives the same result; adding the stored CRC to its own preimage does not.

## Paired interface R091 · H03

[Integration rule H03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h03) · [Counterpart](../../../crates/samueldb-storage-native/src/page.contract.md).

H03 producer to storage-native/src/page: compute existing format checksum over exact specified byte domain, returning structural CRC evidence bound to the measured slice/object position. Use actual covered byte split and discard temporary read slices after folding; a short range cannot report a complete proof. Fixture prefix/payload split returns same checksum as a contiguous read, but structural validity does not authenticate or identify the object.

## Implementation acceptance R096-STORAGE-24

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CHECKSUM-CHUNKING-ORACLE: use established CRC32C reference vector and split inputs at every byte boundary under checked extent. Confirm result and exact byte-domain equivalence across cuts; a different sealed object may reproduce a local checksum but cannot match lineage identity proof. Partial provider read stops before full-member success and releases temporary read accounting without changing pinned candidate scope.

## End-to-end schedule R100-S03-3

[Implementation schedule S03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s03) · [Step 1](../../../crates/samueldb-storage-native/src/page_id.contract.md#end-to-end-schedule-r100-s03-1) · [Step 2](../../../crates/samueldb-storage-native/src/file.contract.md#end-to-end-schedule-r100-s03-2). Documentary acceptance only; not executed.

S03 read evidence, phase 3: read control's exact authorized member with bounded source splits; compare established registered checksum independent of split. A fault file can pass that local checksum yet remain wrong identity under phase-2 expected reference; do not use checksum as workaround or authority. Missing bytes refuse full-object result. Release private digest/read buffers, preserving externally owned source pin until normal caller drain.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: build named F1 native integrity fixture, compare incremental checksum with independent CRC32C vectors and exact selected preimage across each byte split. Include wrong-authority member with recomputed CRC; structural integrity must not satisfy scope-bound descriptor proof. Accepting truncated prefix as full object or allowing checksum-only promotion stops signoff, with read scratch drained while authoritative pin remains protected.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: take exact byte-domain selection from caller's existing F1/native layout and bounded positioned input from qualified handle. Fold CRC as structural evidence before page/segment owner compares expected immutable object and any required authentication. Never combine CRC with freshness or role qualification, invent replacement formatting, or return complete while bytes remain missing. Damaged scoped reads stop before structural acceptance.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: valid registered checksum over exact covered bytes supplies structural integrity only; incomplete input or mismatch stops typed decode and releases checksum scratch. Wrong identity still fails independent authority even if attacker or control recomputes CRC. Read retry must identify same expected object via qualified handle; never patch bytes, force old root, or reuse checksum as protected authenticity.

## Master clause reconciliation R117 M12-009

[Pinned master clause M12-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L619-L619) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-009). Reviewed-partial; design only, runtime NotRun.

On chunked checksum work include bytes once in format-defined stream order, and advance the fold only after exact verified transfer progress from the same immutable input. If a callback may have been counted twice, restart bounded verification from a proven fold checkpoint or complete authorized re-read, not from an unproved counter. Unqualified or partial coverage produces no checksum-success assertion even when a coincidental partial value equals expected value.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C/F1 checksum verification provides scoped exact-byte corruption evidence after bounded complete reads of registered preimage, not identity, authority or AEAD. Wrong/missing bytes or scope leaves affected candidate unavailable while source dependencies stay protected. Requalify actual full member and independent expected digest/context before any owner selection; no match based solely on recomputed CRC.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: compute approved encoding checksum over qualified StoragePort/platform input slices subject to resource bounds. Keep verifier limited to exact structural byte evidence; security supplies separate contextual authentication where admitted and authority owners select roots. No recovery/transaction import may turn local checksum into current root or commit proof. Incomplete/gapped read yields no verified member.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-CRC-AND-ROOT, NotRun: independently use CRC32C reference ASCII 123456789, numeric e3069283 and little-endian 839206e3, then split exact read stream at several offsets. For correct F1 member bytes split reads agree; forged payload with recomputed local CRC still fails independently expected full-object integrity. Reviewer records preimage/extent and authority checks separately; structural CRC cannot establish selected root/authenticity.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-74AF4292F2586DC13E6D-813FFB0E44 | 12 | requirement_group |
| REQ-74AF4292F2586DC13E6D-6D2BA34116 | 17 | requirement_group |
| TEST-74AF4292F2586DC13E6D-A2E94225D0 | 22 | evidence_group |
| TEST-74AF4292F2586DC13E6D-8B424E012D | 61 | evidence_group |
| TEST-74AF4292F2586DC13E6D-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Fold exact covered F1/native-layout slices into structural CRC32C evidence; selected role, expected full member identity and security proof are separate supplied context.

Controlling and related design paths: [checksum.contract.md](../../samueldb-encoding/src/checksum.contract.md) · [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md).

### Normative behaviour and paired verification

**REQ-74AF4292F2586DC13E6D-R151-01.** MUST compute registered CRC32C over exactly the prescribed prefix and stored payload in order, not its stored checksum trailer; check full covered extent and work grant before reporting success, keeping chunking independent of value identity.

**TEST-74AF4292F2586DC13E6D-R151-01 (NotRun; verifies REQ-74AF4292F2586DC13E6D-R151-01).** ASCII 123456789 yields CRC32C 0xe3069283, little endian 839206e3. Split after bytes 1,4,8; all folds equal whole input. Drop final byte or append stored CRC to preimage; no complete expected-extent result (NotRun).

**REQ-74AF4292F2586DC13E6D-R151-02.** MUST reject failed structural checksum without exposing protected row bytes; valid/recomputed local CRC never supplies cryptographic authenticity, authorized membership, durable barrier or current-generation proof.

**TEST-74AF4292F2586DC13E6D-R151-02 (NotRun; verifies REQ-74AF4292F2586DC13E6D-R151-02).** Flip a byte in a selected F1 member, first retain stored CRC then recompute it. First fails CRC, second may pass structure but independently mismatched manifest digest/object proof rejects the member; no accepted typed payload or Ready (NotRun).

### Applicability and open decisions

Encoding owns canonical CRC definition; native fold consumes scoped I/O only. Protected context/authentication stays with security; no implicit P1R1.

**Open before D4:** Actual target reference parity, streamed boundary and budget tests remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 197 — Candidate design closure

P1R1-FRAME0 narrow native checksum fold consumes already bounded original immutable exact 100-octet header and isolated scope-bound 16-byte prefix plus stored ciphertext/tag extent; forward precise slices to Encoding p1r1-frame-digest0. Header CRC32C fold [0,56), four explicit zero octets, [60,100); header raw SHA-256 exactly all100 actual header bytes including stored CRC. Frame CRC32C prefix16 plus complete stored ciphertext/tag, no trailer input. Verify stored LE CRC independently. Native layer never implements duplicate SHA or AEAD. Checked extent/byte count first, work grant per fold/update/finalize; one admitted fixed private state per check, no neighbor or prefix digest result, no authority or plaintext. Caller obtains structural metadata only, tag authentication remains separate unavailable. Existing native checksum roles unchanged outside selected pure cell.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [protected_frame.contract.md](protected_frame.contract.md) · [checksum.contract.md](../../samueldb-encoding/src/checksum.contract.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md).

**REQ-74AF4292F2586DC13E6D-R197-01.** Native checksum scope MUST forward exact independently bounded P1R1 header/frame structural preimages including specified CRC field treatment, not authenticate or select provider.

**TEST-74AF4292F2586DC13E6D-R197-01 (NotRun; verifies REQ-74AF4292F2586DC13E6D-R197-01).** PF-197-NC: Doc168 fixture CRC header 0x33425bc9 over zeroed field, actual-header SHA exact; same header hash with CRC zeroed differs and must not qualify. Frame CRC excludes trailer. NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-74AF4292F2586DC13E6D-R224-01.** Native exact bootstrap descriptor CRC and manifest/member structural digests delegate to approved Encoding CRC32C/F1/SHA-256 domain owners with measured grants. No crypto/authentication or semantic record validity follows.

**TEST-74AF4292F2586DC13E6D-R224-01 (verifies REQ-74AF4292F2586DC13E6D-R224-01).** Alter exact bootstrap CRC and original digest, require refusal; structural frame scope remains distinct. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 236 — Isolated P1R1 structural fixture implementation

Local mutually exclusive p1r1-frame0 forwards exact original header/frame CRC and raw original header SHA to Encoding isolated checksum owner. No domain rewrite, ciphertext inspection beyond structural checksum, tag authentication or provider capability.
