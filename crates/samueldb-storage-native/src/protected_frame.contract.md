---
document_id: "SDB-DOC-0FF73291A1B531DA820A"
title: "Contract: crates/samueldb-storage-native/src/protected_frame.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/protected_frame.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/protected_frame.contract.md"
implementation_path: "crates/samueldb-storage-native/src/protected_frame.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0FF73291A1B531DA820A-R151-01","REQ-0FF73291A1B531DA820A-R151-02","REQ-0FF73291A1B531DA820A-R163-01"]
test_ids: ["TEST-0FF73291A1B531DA820A-C94C908085","TEST-0FF73291A1B531DA820A-ABF6A0061D","TEST-0FF73291A1B531DA820A-R151-01","TEST-0FF73291A1B531DA820A-R151-02","TEST-0FF73291A1B531DA820A-R163-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "2d6957a3e7eeba2ab7244d2ab000d442c81c4ac943e4bd6793d259af7455a2ed"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fe10df6e4b76e28c23ba559e8a0adfcbd8d8d5a404c1ec01f6ea5ec64c4b0a0f"
paired_requirement_tests: [{"requirement":"REQ-0FF73291A1B531DA820A-R151-01","test":"TEST-0FF73291A1B531DA820A-R151-01","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R151-02","test":"TEST-0FF73291A1B531DA820A-R151-02","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R163-01","test":"TEST-0FF73291A1B531DA820A-R163-01","status":"NotRun"}]
---

# Contract: crates/samueldb-storage-native/src/protected_frame.rs

**Proposed Safe Rust source, not implemented.** Owner: storage-native. [Profile](../../../docs/implementation/168-p1r1-protected-object-format.md) · [Authority and restore](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Bind protected header/prefix, nonce, tag and independent authority; release no plaintext before AEAD acceptance.

## Required acceptance
P01–P03/P11; never reuse an ordinal or downgrade.

## Repair against the authoritative root (R077)

Exact physical restoration requires unchanged verified ciphertext, authenticated framing, length and descriptor digest; it does not encrypt anew under prior object/nonce/key. Different encoding needs fresh physical/custody/DEK identity and separately authorized successor covering exact same logical/receipt state. No in-place re-encryption.

## Exact physical projection and retirement (R080)

Verify expected descriptor, role and ordinal before releasing authenticated frame content to its permitted consumer. Successful frame authentication is not whole-object completion. Missing last frame prevents completion or protected publication and does not qualify writable P1R1.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-032](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-032), [M13-014](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-014), [M39-180](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-180).

P1R1 decrypts with the exact admitted context and independently bound identity; checksum success, a different object wrapper, or possession of older custody is not permission to emit plaintext. Do not infer secure erasure from local frame removal or rewrap: require separately qualified custody evidence covering all applicable key holders and retained copies, and report residual exposure if any gap remains. No new algorithm or writable qualification.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Protected decode receives independently authorized expected object context, frame extent and qualified unwrap grant. Verify framing and exact ordinal, authenticate in its proper role, and expose only accepted frame data within owning object verification; do not equate one accepted frame with completed object publication. Clear/drop private buffers on failures under existing policy. Fixture valid ciphertext for another ordinal or role cannot verify under the expected descriptor even if stored length matches.

## Paired interface R089 · S09

[Integration rule S09](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s09) · [Counterpart](../../../crates/samueldb-recovery/src/protected_authority.contract.md).

S09 producer to recovery/src/protected_authority (after trusted root establishes expected descriptor): return authenticated frame and exact role/object/ordinal facts only for expected contextual grant. Keep file/frame completion and AEAD success separate from external freshness and scoped authorized publication. Drain privately on mismatch; no output from failed frame. Fixture stale but fully authentic protected object supplies authenticated bytes but cannot establish latest authority.

## Implementation acceptance R095-STORAGE-18

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate FRAME-MISBIND: replay identical authenticated stored bytes under correct expected object but wrong requested ordinal or role. Must fail applicable context/descriptor before any plaintext from that mismatching frame, while matching scoped complete frame can verify. Truncate tag separately and refuse without releasing current frame. Privately dispose of failed decoded buffers and scoped grant; positive frame proof does not qualify current root or protected writes.

## End-to-end schedule R098-S06-2

[Implementation schedule S06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s06) · [Step 1](../../../crates/samueldb-recovery/src/protected_authority.contract.md#end-to-end-schedule-r098-s06-1) · [Step 3](../../../crates/samueldb-backup/src/protected_cut.contract.md#end-to-end-schedule-r098-s06-3). Documentary acceptance only; not executed.

S06 frame verification, phase 2: with valid control root/member descriptor, verify encrypted frame bound to exact object/context/ordinal using separately qualified unwrap. Flip role while preserving the physically identical ciphertext/tag and CRC; do not release plaintext for wrong role or treat valid local bytes as freshness. Clean failed frame buffers; even matching frame success does not prove whole-object completion or promotion.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: for named P1R1 protected verification only, instrument context/role/ordinal selection and plaintext release counters without logging plaintext/keys. Independently provide matching authenticated control and role-swapped identical ciphertext/tag input. Fault releases zero plaintext for mismatching frame and no whole-object proof; cleanup drains private scoped grant and buffers. Passed protected read fixture neither activates writer nor supplies freshness authority.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: for restricted P1R1 verification require externally selected qualified root evidence via owner-controlled storage scope and security-owned context-bound unwrap grant, then parse/authenticate exact admitted object/role/ordinal before release to owning verifier. Successful AEAD neither selects freshness nor publishes object. No imports from recovery into native; missing authority/custody or current expected descriptor is refusal, not historic-key fallback or writer activation.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: matching qualified context and authenticated frame may release only that frame's authorized data within object verification; wrong role, ordinal or tag refuses and drops failed buffer without plaintext. Even complete frame authentication does not prove object/set completion or current root. Retry requires same exact context and allowed read grants; no AEAD nonce reuse for new staged writes or weaker format fallback.

## Master clause reconciliation R118 M13-014

[Pinned master clause M13-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L687-L687) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m13-014). Reviewed-partial; design only, runtime NotRun.

Frame authentication and approved physical deletion are neither custody inventory nor secure-erasure verification. When exact protected object retrieval is no longer authorized, owner may refuse read while an authorized archive copy still has independent custody. Report applicable removal and outstanding copy/custody evidence separately; do not infer complete secure erasure from denied unwrap, retired live wrapper or one absent object, and no writer activation follows.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later restricted P1R1 verification requires current authorized protected context and expected exact scoped object role, ordinal and authentication before exposing a frame. Bad/mismatched proof keeps plaintext unavailable from that frame and drains failed work. Requalify exact trusted descriptor and custody, then verify whole member separately; no writable enablement, object freshness or release from a single good frame.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: approved security owns scoped unwrap/context proof while encoding and StoragePort facts supply framing/object scope. Native frame module authenticates matching admitted bytes; recovery-owned external freshness/selection arrives as checked context, never by importing recovery or owner-ready state. Valid bytes without exact object/ordinal or custody proof cannot release plaintext, republish a root or activate protected writes.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later-profile exclusion P1R1-NOT-D1C, NotRun: D1C rejection fixture declares a required protected format and compares access trace to independent mode-2 admitted capability set. No protected frame decode, unwrap or reduced plain fallback. Separate approved P1R1 verifier fixture reuses authenticated ciphertext under wrong role/ordinal and yields no plaintext; positive restricted proof remains independently qualified and grants neither D1C promotion nor protected writer enablement.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L53: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L79: Dependency and authority boundary R127 | Review section |
| Requirements | L19: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L55: Build prerequisites and handoff R109 | Review section |
| Data model | L13: literal candidate | Review context |
| Interfaces | L25: Implementation handoff R087 | Review section |
| Behaviour | L23: literal candidate | Review context |
| Integration | L25: Implementation handoff R087 | Review section |
| Concurrency | L53: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L61: Failure decisions R113 | Review section |
| Recovery | L61: Failure decisions R113 | Review section |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L73: Release qualification relevance R124 | Review section |
| Observability | L49: Implementation sign-off evidence R103 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L19: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-0FF73291A1B531DA820A-C94C908085 | 49 | evidence_group |
| TEST-0FF73291A1B531DA820A-ABF6A0061D | 85 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

P1R1 restricted verification takes independently authorized selected root/context, immutable exact 100-byte header and stored frame/ordinal, security-owned scoped unwrap grant and budget; outputs authenticated frame data privately into owning complete-object verifier, not publication.

Controlling and related design paths: [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

### Normative behaviour and paired verification

**REQ-0FF73291A1B531DA820A-R151-01.** MUST reject protected format before data access unless independently admitted P1R1 capability, exact required bits, extent/role/ordinal and security context match. Under P1R1 use existing AAD/nonce and qualified suite unchanged, verify full tag before any plaintext; frame CRC screens structure only and valid tag does not select freshness.

**TEST-0FF73291A1B531DA820A-R151-01 (NotRun; verifies REQ-0FF73291A1B531DA820A-R151-01).** Use authorized valid frame then replay ciphertext with different ordinal or scope/role under same stored length; context/tag failure yields zero plaintext. D1C request requiring protected bit refuses before unwrap/decode and no plaintext downgrade. Valid positive frame requires complete-object verification separately (NotRun).

**REQ-0FF73291A1B531DA820A-R151-02.** MUST preserve one encryption attempt per ordinal/key only within separately qualified writer profile; uncertain seal cannot retry encryption or allocate replacement nonce on same object. No write activation from P1R1 reader/verify, and restart/clone or fence uncertainty requires fresh object/key under proper owner custody.

**TEST-0FF73291A1B531DA820A-R151-02 (NotRun; verifies REQ-0FF73291A1B531DA820A-R151-02).** Synthetic optional protected writer qualification schedule (not admission): consume ordinal 5 then uncertain seal, rehearse repeat same key/ordinal and verify refusal before crypto call; only unchanged already sealed bytes under independently qualified same-offset retry may transfer. P1R1 restricted verify alone returns no writer handle (NotRun).

### Applicability and open decisions

Only existing protected immutable P1R1 format/qualified context, never G1-V or D1C; custody/crypto qualification security-owned and external freshness recovery-owned. No new cipher implementation, format ID or protected write enablement.

**Open before D4:** Independent AEAD vectors, qualified safety/anti-clone, custody and zero-plaintext exposure evidence and explicit protected-write qualification remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Keep bounded admitted protected-frame metadata and independently qualified protection evidence separate from plaintext decode and durable allocation authority. Only the previously selected current profile can nominate an owning reader; there is no implicit mode3 bypass.

Controlling design references: [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-0FF73291A1B531DA820A-R163-01.** A protected frame leaf MUST release no partially decoded payload, allocation proof, result classification or downstream writer authority when profile/provider/scope qualification is missing.

**TEST-0FF73291A1B531DA820A-R163-01 (NotRun; verifies REQ-0FF73291A1B531DA820A-R163-01).** NotRun: Give complete structural metadata and otherwise eligible budget but no approved provider/context. No payload is delivered to the decoder and no best-effort mode3 reader runs.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
