---
document_id: "SDB-DOC-0FF73291A1B531DA820A"
title: "Contract: crates/samueldb-storage-native/src/protected_frame.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 198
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
requirement_ids: ["REQ-0FF73291A1B531DA820A-R151-01","REQ-0FF73291A1B531DA820A-R151-02","REQ-0FF73291A1B531DA820A-R163-01","REQ-0FF73291A1B531DA820A-R193-01","REQ-0FF73291A1B531DA820A-R196-01","REQ-0FF73291A1B531DA820A-R197-01","REQ-0FF73291A1B531DA820A-R197-02","REQ-0FF73291A1B531DA820A-R198-01"]
test_ids: ["TEST-0FF73291A1B531DA820A-C94C908085","TEST-0FF73291A1B531DA820A-ABF6A0061D","TEST-0FF73291A1B531DA820A-R151-01","TEST-0FF73291A1B531DA820A-R151-02","TEST-0FF73291A1B531DA820A-R163-01","TEST-0FF73291A1B531DA820A-R193-01","TEST-0FF73291A1B531DA820A-R196-01","TEST-0FF73291A1B531DA820A-R197-01","TEST-0FF73291A1B531DA820A-R197-02","TEST-0FF73291A1B531DA820A-R198-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "2d6957a3e7eeba2ab7244d2ab000d442c81c4ac943e4bd6793d259af7455a2ed"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b1f06ed84d5cfe0f4734328a59a0578624f08a71aac014fad7834aff8f27da33"
paired_requirement_tests: [{"requirement":"REQ-0FF73291A1B531DA820A-R151-01","test":"TEST-0FF73291A1B531DA820A-R151-01","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R151-02","test":"TEST-0FF73291A1B531DA820A-R151-02","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R163-01","test":"TEST-0FF73291A1B531DA820A-R163-01","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R193-01","test":"TEST-0FF73291A1B531DA820A-R193-01","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R196-01","test":"TEST-0FF73291A1B531DA820A-R196-01","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R197-01","test":"TEST-0FF73291A1B531DA820A-R197-01","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R197-02","test":"TEST-0FF73291A1B531DA820A-R197-02","status":"NotRun"},{"requirement":"REQ-0FF73291A1B531DA820A-R198-01","test":"TEST-0FF73291A1B531DA820A-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Protected provider, selected contextual authority and qualified custody remain unselected; no new crypto or suite decisions."}
r196_review: {"disposition":"Held — concrete adapter contract refined; no scoped D4 credit","remaining_gate":"Held: actual P1R1 safe crypto provider selection/edge/closure, external freshness and key-slot custody unavailable. No positive authenticated payload scope can honestly close from synthetic evidence alone."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"JOINT owner approval of P1R1-FRAME0 isolated structural owner scope and this exact private test attachment. Actual protected AEAD/tag authentication, key custody, freshness/root, manifest barrier, protected writer/repair and real provider selection remain held. Rust NotRun."}
approved_design_scopes: ["P1R1-FRAME0: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Protected frame handoff carries only completed qualified decode evidence tied to selected frame identity and independent authority. Structural validation is not authorization; missing provider or mismatched context refuses before protected payload handoff. Cleanup of private staging remains independent from validation and cannot grant unprotected fallback.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-0FF73291A1B531DA820A-R193-01.** Protected frame caller MUST NOT substitute matching structural metadata or previous authenticated evidence for the independently qualified current invocation/context.

**TEST-0FF73291A1B531DA820A-R193-01 (NotRun; verifies REQ-0FF73291A1B531DA820A-R193-01).** Offer a previously successful frame observation for a different admitted context while current context is unavailable. No payload to decoder, no writer/restore token, no fallback to mode3. Account for each actual private buffer cleanup separately.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Protected provider, selected contextual authority and qualified custody remain unselected; no new crypto or suite decisions..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

### Exact next P1R1 adapter design gate
Preserve existing normative Doc168 P1R1 header/required bits/frame prefix, nonce/AAD/tag rules and qualified suite unchanged; do not register new crypto format or import native-page-v1 fixture. Separate inputs: original immutable 100-header and exact bounded F1 prefix/stored ciphertext/tag view plus independently authenticated current root-bound Security provider/context and expected file scope/role/ordinal. Structural frame validation must complete before calling qualified provider; provider operation is an opaque Security authority interface under separately selected dependency and P-SAFE/custody policy. Candidate adapter state: Unadmitted → ContextBound → StructureVerified → ProviderSubmitted → AuthenticatedPrivatePlaintext or Refused/Unknown. Only actual qualified provider authenticated completion plus same exact original context commits private plaintext handoff; retain preheld plaintext buffer charge through actual borrower and confirmed disposal. Failed/unknown provider disposition cannot expose prefix, use unprotected fallback or retry same ordinal/key writer context. Cancellation fences downstream handoff, cleanup separate. Exact provider implementation/dependency/safety, protected key-slot/freshness issuance and independent known-answer/retention evidence remain to select; synthetic metadata parity cannot establish authenticated payload result. No new activation or technical changes to suite.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-0FF73291A1B531DA820A-R196-01.** Protected-frame next adapter MUST separate structural/context proof, qualified provider submission, authenticated private payload and cleanup without claiming positive authentication from fixture label or changing P1R1 bytes.

**TEST-0FF73291A1B531DA820A-R196-01 (NotRun; verifies REQ-0FF73291A1B531DA820A-R196-01).** PF-196: exact synthetically shaped P1R1 frame with absent qualified provider remains blocked before protected payload access; future qualified provider control required for positive authenticated result, no alternate mode. Actual protected runtime NotRun.

**Design handoff disposition:** Held — concrete adapter contract refined; no scoped D4 credit.

**Remaining gate:** Held: actual P1R1 safe crypto provider selection/edge/closure, external freshness and key-slot custody unavailable. No positive authenticated payload scope can honestly close from synthetic evidence alone..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

### P1R1-FRAME0 positive exact structural preparation cell (private public-data fixtures only)
Propose separate default-off P1R1-FRAME0 design target to implement the actual existing P1R1 F1 structural header/frame validation and exact AAD/nonce construction **before** any qualified cryptographic provider dispatch. It does not implement or authorize seal/open/authentication, decrypted payload, key access, nonce allocation, RNG, current root, durable ordering/visibility or P1R1+mode3. All prior protected-frame admission and no-unqualified-positive-result rules remain controlling for operational P1R1; this distinct synthetic precrypto cell returns structural metadata only, not an authenticated/operational verdict. No real path/source/provider, no new wire field/format assignment. Existing Doc168 bytes unchanged. Source captures are finite immutable public synthetic header and isolated frame byte spans, and caller independently supplies explicit selected shape, expected store incarnation/object ID/scope/DEK-slot/role/ordinal and expected complete original extent. These expected identifiers are fixture binding, not trusted live context/authentication. One private operation cannot treat matching embedded identifiers or CRC as real authority. Missing source closure or expected binding refuses; no alternate mode or key-provider fallback.

### Selected exact protected-segment shape
For first narrow structural cell select existing F1 Segment magic ASCII SDBSEG01, major1 minor0, header length100, exactly existing protected bits 0 and 8 (mask 0x101), optional mask0; no extra required bits or compression. Offsets zero-based:
- 0..7 magic, 8..9 u16 LE major, 10..11 u16 LE minor, 12..15 u32 LE header length100; 16..23 required u64 LE; 24..31 optional u64 LE.
- 32..47 exact expected original store incarnation B16; 48..55 exact expected object ID u64 LE, no issuance.
- 56..59 stored CRC32C u32 LE over complete 100-byte header with only these four octets zeroed; 60..63 reserved zero.
- 64..65 u16 LE suite1, 66..67 u16 LE extension length36, 68..83 nonzero opaque scope B16, 84..99 nonzero opaque slot B16. Compare expected exact identities independently, consume exactly100 header bytes. Do not parse inline-wrap or bit0-only P1; unknown mode/suite/required bits unsupported, malformed length/checksum/reserved fields invalid as observed.
Header CRC fold exact original [0,56), four zero octets, [60,100), no copied/reconstructed header except zero placeholder for CRC. Header SHA-256 raw exact 100 stored octets **including actual stored CRC**, no prefix/domain or zeroing. CRC and hash implementation owned by narrow Encoding checksum subcell, storage-native checksum forwards bounded native spans. No hash over merely base64 bytes or zeroed field.

For isolated expected SegmentEntry kind 0x0002 (existing F1), flags0, first or caller independently expected ordinal u64; no other kind selected, no whole segment/file proof or ordinal issue. Frame prefix 16 bytes little-endian kind u16, flags u16, stored payload length u32, ordinal u64; stored length includes exactly last 16 bytes authentication tag. First positive fixture uses nonempty ciphertext, so stored length>16; zero-length logical-body admissibility still object-kind controlled outside this limited shape, not globally revised. Check actual original isolated frame exactly 16+stored_len+4 using checked widening/addition/remaining bounds and checked host conversion; no missing/trailing bytes, no implicit frame discovery. Require exact expected original role and ordinal and independently supplied scope/header relation, never infer from same-sized input. CRC32C over exact prefix16 plus stored complete ciphertext||tag, trailer u32 LE excluded from CRC. CRC successful does not verify tag, ciphertext integrity/authenticity beyond accidental check, or a valid SegmentEntry payload; no ciphertext or decoded bytes exposed to downstream.

### Exact positive metadata computation
After complete header/frame structural checks derive the actual Doc168 AAD as fixed 76 octets: ASCII SDB-F1-P1R1 (11 bytes), zero octet, raw SHA-256(exact original100 header including CRC) (32), expected/verified header scope raw16, original stored prefix raw16. Derive fixed nonce12 as four zero octets then exact expected and verified ordinal u64 big-endian (different from LE prefix on purpose). This composes deterministic input metadata only, **not allocation or issuance of a nonce**, no actual encryption attempt. Return private copied StructuralFrameMetadata (exact admitted shape/ordinal, stored length and computed ciphertext length, checked header and frame CRC status, 32-byte header hash, fixed AAD76 and nonce12) only to same-source private test scope. No borrowed ciphertext/tag/source handle and no public raw live scope output; fixed fixture status StructuralFramingVerified or reached Refused/Invalid/Unsupported/Indeterminate. Successful result necessarily represents full admitted exact structural frame/header closure and expected metadata, not just refusal: it can verify framing and derive deterministic AAD/nonce for known-answer fixtures independently. It cannot be converted into AuthenticatedPlaintext, signature/authority, typed decode, freshness, membership, recovery or actual operational provider capability. No general public wire registration, no cross-profile D1C/ID1 fallback.

### Fixed resource and error boundary
Caller provides single private sealed original header/frame Vec byte backing with prospectively preheld Resource capacities. Checked actual measured capacities and fixed records (including unused allocation and one context ownership, checksum/hash state, AAD76/nonce12/result; no duplicate charging, no hidden copy or dynamic raw diagnostics), refuse over-return capacity/unknown backing before inspection; safely dispose candidate backing and release original tickets exactly once outside guard only after last view drained. No variable metadata table, plaintext allocation, scratch spill, host file, new grant or allocator/RSS proof. Charge actual checked bounded field/byte observations, CRC folds, SHA updates/finalization and output assembly before each reached operation; no unchecked host conversions. Reject stale context and failed structure before AAD result; unknown grant/closure yields incomplete rather than claiming unseen defect. Cancel winner suppresses private archive-derived result; no output selection before original/scratch drain; no provider call, callback, allocation or effectful drop inside one terminal move. Delivery and release independent, retained unknown cleanup remains charged. Actual source/lock/host/P-SAFE/compiled extent and Rust tests NotRun.

### Authenticated operational gate retained
P1R1 full protected frame seal/open remains held: no vetted complete Rust P-SAFE dependency graph for established ChaCha20-Poly1305 suite. Orion 0.18.1 source screening does not close cmov/fiat-crypto/subtle closure; do not select unchecked dependency or write bespoke crypto, relax unsafe prohibition, choose fallback suite or borrow fixture host library. An actual Security-owned scoped admitted provider must independently authenticate complete tag under exact same expected context before any private plaintext handoff, and actual live custody/freshness/writer proof remains independently required. Doc168 one encryption attempt per ordinal/key, already-sealed-byte retry rules, fresh objects/keys after uncertainty unchanged. Known-answer below is independent documentary host calculation, not actual selected provider or Rust fixture result.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [checksum.contract.md](checksum.contract.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [checksum.contract.md](../../samueldb-encoding/src/checksum.contract.md).

**REQ-0FF73291A1B531DA820A-R197-01.** P1R1-FRAME0 MUST positively validate full exact admitted protected F1 header and frame structure, CRCs and deterministic Doc168 AAD/nonce metadata without claiming tag/authenticated plaintext, operational custody, nonce authority or provider readiness.

**TEST-0FF73291A1B531DA820A-R197-01 (NotRun; verifies REQ-0FF73291A1B531DA820A-R197-01).** PF-197-01: exact 100-octet fixture header and 41-octet frame in Doc168 fragment, expected header/frame CRC values 0x33425bc9 and 0x6a6d2aee, digest 0e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd1, 76-byte AAD and 12-byte nonce all zero for ordinal0, positive StructuralFramingVerified only. PF-197-02: alter required mask, stored length, role/ordinal, scope/slot or header CRC, refuse/reject appropriate reached mismatch; truncate last CRC or payload, no metadata. PF-197-03: alter ciphertext/tag and recompute valid CRC: may pass structural but no AuthenticatedPlaintext; actual provider auth still held. PF-197-04: deny last SHA update, scratch/output capacity, or cancel before terminal selection: no complete result, exact ownership drain tracked. PF-197-05: use nonzero independently matched ordinal1 and valid rederived fixture prefix/CRC; nonce last octet01, AAD prefix ordinal LE at [68:76], no nonce issuance or encryption. All actual Rust/provider/runtime cases NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-storage-native/src/protected_frame.rs under exact default-off p1r1-frame0 selected native library/unit invocation, relative path ../../../tests/fault/protected_storage.rs resolves to original tests/fault/protected_storage.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun. Source-local test obligations: Invoke proposed actual structural parser and exact CRC/header-SHA/AAD/nonce metadata through private child; never AEAD or plaintext.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [protected_storage.contract.md](../../../tests/fault/protected_storage.contract.md) · [protected_frame.contract.md](protected_frame.contract.md).

**REQ-0FF73291A1B531DA820A-R197-02.** P1R1-FRAME0 source leaf MUST bind its private child to the exact scoped semantic operation and expose no live effect.

**TEST-0FF73291A1B531DA820A-R197-02 (NotRun; verifies REQ-0FF73291A1B531DA820A-R197-02).** PF-SOURCE01: Invoke proposed actual structural parser and exact CRC/header-SHA/AAD/nonce metadata through private child; never AEAD or plaintext. Actual source-local Rust invocation NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** JOINT owner approval of P1R1-FRAME0 isolated structural owner scope and this exact private test attachment. Actual protected AEAD/tag authentication, key custody, freshness/root, manifest barrier, protected writer/repair and real provider selection remain held. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion crates/samueldb-storage-native/src/protected_frame.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): P1R1-FRAME0. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0FF73291A1B531DA820A-R198-01.** Preserve exact approved role crates/samueldb-storage-native/src/protected_frame.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0FF73291A1B531DA820A-R198-01 (NotRun; verifies REQ-0FF73291A1B531DA820A-R198-01).** RV198-APPROVAL: compare exact crates/samueldb-storage-native/src/protected_frame.contract.md membership and scope P1R1-FRAME0 with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Isolated P1R1 structural fixture implementation

Actual private public-data synthetic StructuralFrameMetadata computed only after expected exact store/object/scope/slot/ordinal and complete input shape, header and frame checksums and exact raw header SHA. AAD76 and ordinal nonce12 are inert deterministic metadata, not issuance. Charged original capture and fixed record holds drained, final cancel checked before result. Known-answer original and changed opaque tag/CRC both structurally accepted; no auth interpretation. Foreign context, malformed extent, CRC mutations, denied fixed backing/work, cancellation refuse. All live provider/key/AEAD, protected root/data handoff and full fault/host qualification remain held.
