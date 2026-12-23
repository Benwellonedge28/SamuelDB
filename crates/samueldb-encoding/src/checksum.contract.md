---
document_id: "SDB-DOC-5B44FECCE02303534CEE"
title: "Rust contract: crates/samueldb-encoding/src/checksum.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/checksum.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/checksum.contract.md"
implementation_path: "crates/samueldb-encoding/src/checksum.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5B44FECCE02303534CEE-813FFB0E44","REQ-5B44FECCE02303534CEE-6D2BA34116","REQ-5B44FECCE02303534CEE-R148-01","REQ-5B44FECCE02303534CEE-R148-02","REQ-5B44FECCE02303534CEE-R159-01","REQ-5B44FECCE02303534CEE-R160-01","REQ-5B44FECCE02303534CEE-R160-02","REQ-5B44FECCE02303534CEE-R161-01","REQ-5B44FECCE02303534CEE-R161-02","REQ-5B44FECCE02303534CEE-R162-01","REQ-5B44FECCE02303534CEE-R177-01","REQ-5B44FECCE02303534CEE-R178-01","REQ-5B44FECCE02303534CEE-R179-01","REQ-5B44FECCE02303534CEE-R196-01","REQ-5B44FECCE02303534CEE-R197-01","REQ-5B44FECCE02303534CEE-R223-ENC-01","REQ-5B44FECCE02303534CEE-R238-01"]
test_ids: ["TEST-5B44FECCE02303534CEE-A2E94225D0","TEST-5B44FECCE02303534CEE-FEAEA5B23F","TEST-5B44FECCE02303534CEE-765BC025D7","TEST-5B44FECCE02303534CEE-R148-01","TEST-5B44FECCE02303534CEE-R148-02","TEST-5B44FECCE02303534CEE-R159-01","TEST-5B44FECCE02303534CEE-R160-01","TEST-5B44FECCE02303534CEE-R160-02","TEST-5B44FECCE02303534CEE-R161-01","TEST-5B44FECCE02303534CEE-R161-02","TEST-5B44FECCE02303534CEE-R162-01","TEST-5B44FECCE02303534CEE-R177-01","TEST-5B44FECCE02303534CEE-R178-01","TEST-5B44FECCE02303534CEE-R179-01","TEST-5B44FECCE02303534CEE-R196-01","TEST-5B44FECCE02303534CEE-R197-01","TEST-5B44FECCE02303534CEE-R223-ENC-01","TEST-5B44FECCE02303534CEE-R238-01"]
referenced_requirement_ids: ["F08","F09","F61","F64"]
prior_document_sha256: "5fe26df1d014cb744432104b8a9590fb89626adc8db3a64704a9d07a25ea1ba7"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a1a5ab3006594d3c1c9c294e1385540f274002f4385a866561dde41bc79fd738"
paired_requirement_tests: [{"requirement":"REQ-5B44FECCE02303534CEE-R148-01","test":"TEST-5B44FECCE02303534CEE-R148-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R148-02","test":"TEST-5B44FECCE02303534CEE-R148-02","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R159-01","test":"TEST-5B44FECCE02303534CEE-R159-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R160-01","test":"TEST-5B44FECCE02303534CEE-R160-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R160-02","test":"TEST-5B44FECCE02303534CEE-R160-02","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R161-01","test":"TEST-5B44FECCE02303534CEE-R161-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R161-02","test":"TEST-5B44FECCE02303534CEE-R161-02","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R162-01","test":"TEST-5B44FECCE02303534CEE-R162-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R177-01","test":"TEST-5B44FECCE02303534CEE-R177-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R178-01","test":"TEST-5B44FECCE02303534CEE-R178-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R179-01","test":"TEST-5B44FECCE02303534CEE-R179-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R196-01","test":"TEST-5B44FECCE02303534CEE-R196-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R197-01","test":"TEST-5B44FECCE02303534CEE-R197-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R223-ENC-01","test":"TEST-5B44FECCE02303534CEE-R223-ENC-01","status":"NotRun"},{"requirement":"REQ-5B44FECCE02303534CEE-R238-01","test":"TEST-5B44FECCE02303534CEE-R238-01","status":"NotRun"}]
r196_review: {"disposition":"Separate AP1-S1 digest subcell proposal; no combined selector","remaining_gate":"Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified."}
r197_review: {"disposition":"Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun","remaining_gate":"P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed."}
---

# Rust contract: crates/samueldb-encoding/src/checksum.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/checksum.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact F1 frame prefix and stored payload bytes yield the registry-defined CRC32C result for integrity checking.

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Calculate CRC in declared byte order over exactly the protected frame bytes and keep it distinct from authentication or domain hashing.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Mismatch yields corruption before body interpretation; checksum success alone cannot confer protected-store trust.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** CRC32C of ASCII 123456789 is E3069283, and a flipped stored byte fails verification before typed reading.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Separate transport corruption check, typed logical identity and access evidence. Valid transport checksum does not prove descriptor, privacy or semantic compatibility. Do not attach hidden payload bytes to a failure.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

VerifyF1StoredCRC takes checked exact 16-byte frame prefix, bounded stored payload with length from that prefix and four-byte little-endian trailer. Update one CRC32C state over prefix then payload, read trailer after exact consumption, and return structural proof only after comparison. For protected payload include the authentication tag in stored payload, never replace auth with CRC. Fixture registry string 123456789 yields e3069283 (stored 83 92 06 e3); flipping one payload bit or verifying over decrypted bytes is not the frame's proof.

## Paired interface R089 · N06

[Integration rule N06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n06) · [Counterpart](../../../crates/samueldb-encoding/src/format_version.contract.md).

N06 → crates/samueldb-encoding/src/format_version.contract.md. CheckStoredFrame(prefix,storedPayload,crcTrailer,grant) verifies bounded exact span and CRC32C first-class as structural evidence only, never authentication or permission. On P1 candidate stored bytes include ciphertext and AEAD tag. Fixture changing a protected stored byte invalidates CRC unless recomputed; recomputation alone cannot establish authentic protected bytes.

## Implementation acceptance R095-MODEL-08

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Within F1, a CRC fixture compare over 16 exact prefix octets and exact stored payload must fail if only the ordinal changes and trailer is unchanged. Independent check ASCII 123456789 gives e3069283 and stored little-endian 83 92 06 e3; frame trailer byte reversal rejects and retains no proof. Recomputed CRC after modification provides no authentication claim; protected profile still needs independent authorized verification.

## End-to-end schedule R099-N03-2

[Implementation schedule N03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n03) · [Step 1](../../../crates/samueldb-encoding/src/format_version.contract.md#end-to-end-schedule-r099-n03-1) · [Step 3](../../../crates/samueldb-encoding/src/decoder.contract.md#end-to-end-schedule-r099-n03-3). Documentary acceptance only; not executed.

N03 role 2/3 · Over that admitted record's checked prefix and exact stored payload verify CRC32C over the on-disk span, using reference check 123456789 → e3069283 as primitive fixture. For protected profile stored payload includes tag and an altered covered byte with recomputed CRC still does not provide authentication. Reject truncated trailer, drop private proof and emit no successful typed validation.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N03 keep exact checked prefix and stored payload extent, actual trailer bytes and independently computed CRC32C evidence; primitive 123456789 must yield e3069283 with LE 83 92 06 e3. Demonstrate ordinal bit flip fails old checksum and new checksum still cannot authenticate protected bytes. Any trusted plaintext on CRC alone, retained proof after shortened trailer, or CRC over a decrypted payload when stored extent is required blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require declared format and checked stored span (prefix plus stored payload as applicable) before CRC calculation, accounting for exact selected byte extent. Return structural verification to frame/owner code only; authenticated/protected status needs independently qualified platform/security evidence delivered by the owning layer. Missing auth proof or private key capability is not fixed by a valid CRC; don't reach into those owners from the structural helper.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

CRC mismatch is structural corruption and yields no valid frame proof; matching CRC is only structural success and cannot replace independently required protected authentication. Keep exact stored-span boundary, discard staged trusted/plaintext output on missing/failed auth, and retain only owner-authorized recovery evidence. Retrying with recomputed CRC does not repair authorization/authentication or make altered stored bytes trustworthy.

## Master clause reconciliation R118 M11-011

[Pinned master clause M11-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L589-L589) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m11-011). Reviewed-partial; design only, runtime NotRun.

Frame CRC verifies exact prefix and stored payload span at its structural layer; in the protected candidate this means ciphertext plus tag, not decoded bytes or just plaintext. A wrong ordinal under original trailer is corruption, and a recomputed trailer still does not satisfy independently required source authenticity/protection. Any unauthenticated frame must remain private/untrusted regardless of checksum match.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C structural gate: CRC32C covers exact declared stored F1 prefix/payload and never serves as decryption or authenticity evidence. Byte extent/trailer mismatch blocks trusted typed durable reading; refuse corrupted frames without searching for apparent later validity. Exit via independent endian/byte/CRC vectors plus qualified object/chain authority in [wal payload and chain encoding](../../../docs/implementation/65-wal-payload-and-chain-encoding.md); CRC success by itself enables no protected scope.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The documented encoding edges allow platform/resource/error for checked byte-span and integrity work; protected key custody, verified owner and authorization proof arrive from their owning boundary, not a new direct encoding dependency on security or storage. CRC32C over the exact stored extent is structural evidence. If the stored extent or trailer proof fails, refuse structure; a matching CRC cannot substitute for unavailable protected evidence.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-F1-STORED-CRC: match independent Castagnoli check e3069283 stored as 83 92 06 e3 for ASCII 123456789 primitive vector, then on a separately qualified F1 frame alter a covered ordinal octet while keeping original trailer; structural verify must refuse. Save original/mutated exact stored spans and observed status. Success under recomputed CRC in an outer protected case cannot bypass required authentication; no protected/plaintext runtime is qualified by primitive parity.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-009

**Crc versus value proof.**

- **Input and exact expected result:** Take independently derived canonical integer +2^128 and change sign byte to 02 in an enclosing existing qualified F1 frame with recomputed local CRC. Both are valid distinct CV1 values; matching frame CRC to altered payload does not match original frozen content/identity proof.
- **Scope, failure and reviewer evidence:** Reviewer compares structural CRC domain and independently expected original data digest and semantic value, separately. No authority, durability, receipt or lexical key-order inference from checksum success.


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
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L105: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/checksum.rs | Review section |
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
| REQ-5B44FECCE02303534CEE-813FFB0E44 | 12 | requirement_group |
| REQ-5B44FECCE02303534CEE-6D2BA34116 | 17 | requirement_group |
| TEST-5B44FECCE02303534CEE-A2E94225D0 | 22 | evidence_group |
| TEST-5B44FECCE02303534CEE-FEAEA5B23F | 55 | evidence_group |
| TEST-5B44FECCE02303534CEE-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

A fully checked F1 stored-span extent (16-byte prefix, declared stored payload, 4-byte little-endian trailer) yields CRC32C structural pass/refusal. Header CRC uses complete declared header with bytes 56–59 zeroed under F1 header rule. No authenticated or durable outcome returned.

Controlling and related design paths: [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md) · [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [format_version.contract.md](format_version.contract.md).

### Normative behaviour and paired verification

**REQ-5B44FECCE02303534CEE-R148-01.** MUST compute reflected Castagnoli CRC32C exactly over permitted prefix and stored payload, initial and final XOR 0xffffffff, with trailer verification unsigned little-endian. Before reads, validate lengths/checked total extent, charge work and consume no neighboring frame. CRC mismatch rejects before body interpretation.

**TEST-5B44FECCE02303534CEE-R148-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R148-01).** Independent vector ASCII 123456789 = E3069283, stored trailer octets 83 92 06 E3 when applied to CRC output. Compute a qualified synthetic F1 frame checksum via independent reference; flip a stored payload byte, retaining its old trailer: mismatch; instrument zero typed payload dispatch. Truncate trailer by one byte: reject without neighboring-frame reads.

**REQ-5B44FECCE02303534CEE-R148-02.** MUST keep CRC strictly structural: protected P1R1 stored length includes ciphertext and authentication tag, CRC includes both; matching CRC cannot prove current protected scope, authentication, durable publication, manifest membership or key custody. Independently required tag or authority failure stays refusal.

**TEST-5B44FECCE02303534CEE-R148-02 (NotRun; verifies REQ-5B44FECCE02303534CEE-R148-02).** For separately qualified P1R1 fixture, mutate ciphertext/tag and recompute correct CRC over exact altered bytes. Structural CRC matches, but missing/unverified auth or tag failure yields no plaintext/typed result. A valid CRC on detached F1 object must not advance durable frontier.

### Applicability and open decisions

F1 checks only after selected G2/qualified format; G1-V owns no persisted object. P1R1 remains independently gated by security/storage; no key fetch, encryption, decrypt or commit in checksum.

**Open before D4:** Independent CRC implementation parity, safe platform bytes, and caller-side protected authentication integration evidence remain NotRun.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Distinguish documented checksum/digest roles from authority or protected-profile qualification, without changing a primitive or dependency.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [67-g2-durable-golden-vectors.md](../../../docs/implementation/67-g2-durable-golden-vectors.md).

**REQ-5B44FECCE02303534CEE-R159-01.** Checksum verification MUST use the correct documented record’s named bytes and result type; success cannot assert an authenticated, authorized or durable operation.

**TEST-5B44FECCE02303534CEE-R159-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R159-01).** NotRun: pass the known fixture’s raw object digest into a manifest-payload digest field. Role mismatch must not be treated as success even with syntactically valid D32 widths.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

No primitive changes. Use existing F1 header and frame checks over exact documented ranges including all new bytes present, not reconstructed base-only bytes.

### SHA-256 structural integrity implementation candidate
The exact internal dependency graph does not prove a compliant external checksum provider. Candidate for review: compute-sha256 =0.0.4, defaults disabled, only the existing encoding-owned structural SHA-256 stream role. The package [API](https://docs.rs/compute-sha256/latest/compute_sha256/) and [published source](https://docs.rs/compute-sha256/latest/src/compute_sha256/lib.rs.html) describe dependency-free no_std code and show forbid(unsafe_code); that is preliminary evidence, not independent locked artifact/complete-source/feature/license/MSRV or provider review. The observed source accumulates length with wrapping arithmetic, so the encoding-owned wrapper MUST independently check accumulated total bytes including domain prefix ≤ floor((2^64−1)/8) for FIPS message-bit representation before each update; refuse unrepresentable stream without digest or partial successful output. Charge actual input before inspection, keep hash state private, verify exact independent vectors. This is unkeyed structural integrity only, not authentication, confidentiality or new cryptographic primitive. No new package activated, vendor, fetch or approval asserted; do not implement bespoke cryptography or use an unsafe fallback if candidate fails P-SAFE.

Controlling design references: [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [67-g2-durable-golden-vectors.md](../../../docs/implementation/67-g2-durable-golden-vectors.md).

**REQ-5B44FECCE02303534CEE-R160-01.** Checksum verification MUST use the correct record’s represented payload length and exact on-disk prefix plus payload; structural success never proves authority.

**TEST-5B44FECCE02303534CEE-R160-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R160-01).** NotRun: Keep an archived-looking outcome frame checksum over base bytes while adding an otherwise valid candidate suffix. Frame-level check fails; candidate checksum success alone would still not qualify writer.

**REQ-5B44FECCE02303534CEE-R160-02.** The structural checksum wrapper MUST enforce the standard message-bit representability and exact domain scope before calling a selected independently reviewed SHA-256 stream implementation; any unreviewed dependency blocks selected mode3.

**TEST-5B44FECCE02303534CEE-R160-02 (NotRun; verifies REQ-5B44FECCE02303534CEE-R160-02).** NotRun: exact known abc digest and all recorded mode1/ID1 domains; inject synthetic cumulative length one byte above floor((2^64−1)/8) excluding no domain bytes and prove rejection before wrap/update. Resolve actual audited external package and forbid any unsafe code or unexpected dependency/source.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

R160 length checks alone do not define the input ownership or what becomes visible on refusal. The existing checksum facade accepts role-bound read-only already-covered source ranges; typed CRC32C remainder is not D32. Provider qualification is independent and remains pending. No new cryptography or dependency.

### Exact reviewed structural SHA-256 source candidate
For d1c-id1 only, select the published package compute-sha256 version =0.0.4, default features disabled, no extra activated feature, exactly one external normal edge from encoding, not from host, composition, WAL or storage-native. No external edge for G1-V. Source is pinned by the [registry sparse index](https://index.crates.io/co/mp/compute-sha256) and [exact crate archive](https://static.crates.io/crates/compute-sha256/compute-sha256-0.0.4.crate): SHA-256 b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; matches registry record, unyanked when checked. Registry metadata lists no dependencies, rust-version 1.97. Full downloaded archive inspected as inert data: seven regular files only, single 344-line Rust library source, no build.rs or generated/macro/native link inputs, Cargo normalized manifest disables autodiscovery/build and has no dependency sections, source root forbids unsafe code; no unsafe blocks, external C functions or native links located. Exact source hash 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a; normalized package manifest hash 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2; VCS provenance label baab4d82c432a5179ff78b427d65111e989d6d70 (package metadata, not independently verified upstream commit). Declared license Unlicense/public-domain notice in manifest and source; separate LICENSE file is not present in this package. Keep notices and exact provenance with any future approved vendored copy; no actual license/compliance certification. This is selected static design input only, not an installed dependency or resolved compiler graph. Actual independent P-SAFE and locked build/target proof remain NotRun.

Keep the SHA-256 library state opaque inside the encoding owner. The source's wrapping message length is deliberately guarded: before each caller-supplied update, checked total bytes including all exact domain bytes must be at most 2^61−1 for FIPS input bit-length representation. No wrapping, unqualified one-shot helper, unchecked cloned state or exposed digest from a refused scope. Its own internal SHA padding follows the fixed primitive, not new caller input. Use borrowed admitted chunks and bounded stack state/actual work grants; release private state on cancel/expiry/extent failure. The 64-round u32 modular algorithm is the standardized primitive, not a bespoke protection scheme; CRC32C remains separate F1 structural checksum. Actual library execution and published digest comparisons remain separate from archive static inspection.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [67-g2-durable-golden-vectors.md](../../../docs/implementation/67-g2-durable-golden-vectors.md) · [decoder.contract.md](decoder.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md).

**REQ-5B44FECCE02303534CEE-R161-01.** The verifier MUST check range against already reserved and available input and separately charge each actual update before inspection, including the fixed recorded domain prefix where applicable. Any resource/cancellation failure exposes no digest/prefix or reusable successful state and drops only candidate hash work, never the borrowed source.

**TEST-5B44FECCE02303534CEE-R161-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R161-01).** NotRun: A declared 128-byte frame backed by 96 authorized bytes must not call update even if the claimed hash domain is valid. Independently deny the final chunk grant after an allowed earlier chunk; no digest and no usable continuation from rejected verification.

**REQ-5B44FECCE02303534CEE-R161-02.** The encoding owner MUST pin the exact selected package archive and enforce checked FIPS message extent/actual grant before each update without exposing package state or successful partial digest.

**TEST-5B44FECCE02303534CEE-R161-02 (NotRun; verifies REQ-5B44FECCE02303534CEE-R161-02).** NotRun: compare independent empty, abc, multi-block and 16 ID1 golden hashes against the exact locked package. Inject domain+input over 2^61−1, mid-stream cancel and source checksum change; observe refusal without update/digest and reject unreviewed crate before build.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Role-bound candidate B1 ID1 state/allocation domains use already verified original byte extents and bounded length checking; existing primitive/provider status retained. No cryptographic authenticity claim.
For archive-id1 the encoding owner supplies qualified bounded primitive field/CV1/F1/digest roles only through the existing storage-api dependency/forwarded role. Backup owns B1/H1 header/member enumeration, coverage/cardinality, preimage composition and external-cut reconciliation; these rules are not a duplicate full archive implementation in encoding and do not create a backup→encoding direct edge. Any structural result is inert.

Controlling design references: [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [67-g2-durable-golden-vectors.md](../../../docs/implementation/67-g2-durable-golden-vectors.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [lib.contract.md](../../samueldb-storage-api/src/lib.contract.md).

**REQ-5B44FECCE02303534CEE-R162-01.** Checksum wrapper MUST independently bound full exact preimage including applicable domain prefix and reject insufficient input/budget without producing partial digest; role mismatch and absent external expected state are not successful qualification.

**TEST-5B44FECCE02303534CEE-R162-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R162-01).** NotRun: Existing allocation digest input of count1 and one verified LP record becomes invalid when that record’s original locator is omitted. Deny final LP slice grant before inspection: no output digest; prior borrowed bytes remain.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 177 — Offline U1-F build qualification and digest evidence

The existing encoding checksum design supplies cross-reference to the digest role only. It does not authorize a direct edge from verifier to this crate or its other production decoder code. A future approved established digest-only provider must expose functional bytes-to-digest behavior under its exact qualified target tuple. Known answers, context lifecycle and exact original stored-byte binding are separate from SHA algorithm selection or trust evidence.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [member.contract.md](../../samueldb-archive-format/src/ap1/member.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5B44FECCE02303534CEE-R177-01.** Encoding checksum evidence MUST NOT implicitly qualify archive verifier dependencies or broaden API reachability.

**TEST-5B44FECCE02303534CEE-R177-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R177-01).** Given matching known answers via an unapproved encoding-to-production-parser graph, keep U1-F activation blocked; functional agreement does not approve that build.


## Revision 178 — Published SHA-256 provider source screening

Re-check confirms U1-F’s recommended source archive matches prior D1C-ID1 candidate source hashes. That fact concerns artifact identity only. U1-F must not compile Encoding or the production CV1 decoder just to access the existing role. Any proposed direct normal edge remains a separate approval and current D1C-ID1/physical cells stay unchanged. The U1-F stored-member digest omits domain bytes, whereas other owners must apply their own exact approved input rules.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [member.contract.md](../../samueldb-archive-format/src/ap1/member.contract.md) · [Cargo.lock.contract.md](../../../Cargo.lock.contract.md).

**REQ-5B44FECCE02303534CEE-R178-01.** Encoding MUST NOT interpret a shared SHA-256 source pin as shared graph authority or permission to substitute digest-input domains.

**TEST-5B44FECCE02303534CEE-R178-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R178-01).** Assume U1-F verified identical static source, but ask its verifier to import active production Encoding as digest adapter. Reject the unapproved reachability regardless of identical digest function.


## Revision 179 — Approved design-only U1-F SHA-256 dependency

D1C-ID1 historical encoding-only edge stays unchanged. The new design decision concerns a direct dependency only for the standalone fixture verifier. Shared published source bytes do not transfer another module’s allowed call graph, input domain, dependency activation, or verification status. Do not link production Encoding into U1-F to implement the approved direct edge.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [member.contract.md](../../samueldb-archive-format/src/ap1/member.contract.md) · [Cargo.lock.contract.md](../../../Cargo.lock.contract.md).

**REQ-5B44FECCE02303534CEE-R179-01.** Encoding MUST preserve distinct native and fixture design edges and MUST NOT apply its native digest input rules to the U1-F stored-byte role.

**TEST-5B44FECCE02303534CEE-R179-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R179-01).** Present the same registry SHA-256 under a proposed verifier-to-Encoding edge. Refuse substitution: the fixture design permits its own direct narrow role, not the production dependency.


## Revision 196 — Candidate design closure

### AP1-S1 distinct stored-byte SHA-256 wrapper
Exact separately proposed approved-source artifact compute-sha256 0.0.4, no extra features. Context owns fixed pre-admitted measured private provider state, independent allowed exact source extent u64 and consumed count 0. Each externally authorized immutable original consecutive nonempty byte/span update first checks current permit, remaining declared extent subtraction and total <=2^61−1; checked grant work for every actual update and byte before provider call, no wrapping provider counter reachable. No domain, prefix, re-encoding or CV1 decode here (member verifies frames separately). Finish consumes context once only after consumed equals admitted extent AND independently confirmed same-original EOF and final work permit; compare exact 32-byte result at caller. No prefix snapshots, reset/reuse/state escape, alternate provider or signed/auth claim. Denied/incomplete observation yields scoped unavailable/Indeterminate to archive owner, not wrong digest. Actual stack/allocator and selected compiled closure separate, no physical memory guarantee. Prior D1C-ID1 and U1-F byte domains/graphs unchanged.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [member.contract.md](../../samueldb-archive-format/src/ap1/member.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md).

**REQ-5B44FECCE02303534CEE-R196-01.** AP1-S1 digest wrapper MUST produce one raw stored-byte SHA-256 result only for complete same-original qualified span, checked extent and grant with no transferred scope authority.

**TEST-5B44FECCE02303534CEE-R196-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R196-01).** AS-DG3: original bytes0703616263 expected b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6; deny final update/finish, no prefix result; wrong domain or repeated finish refused. NotRun.

**Design handoff disposition:** Separate AP1-S1 digest subcell proposal; no combined selector.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

P1R1-FRAME0 existing reflected Castagnoli CRC32C over bounded original header [0,56), zero4, [60,100) and frame prefix16 plus stored ciphertext/tag (not trailer). Existing polynomial/init/final XOR, compare u32 LE; no CRC auth. Exact raw SHA-256 of original immutable 100-byte stored header including actual CRC, no domain/separator or zeroed field. Distinct candidate subcell uses pinned established compute-sha256 0.0.4 with private pre-admitted state and checked exact length, per input work admitted, one completion after same-input original closure. One 100-byte header only, no prefix digest, unqualified callback, real cipher or P1R1 protected payload. Preserve D1C/AP1/U1-F domains and prior exact graphs. Actual Rust selected implementation and standards vector parity NotRun.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [checksum.contract.md](../../samueldb-storage-native/src/checksum.contract.md) · [protected_frame.contract.md](../../samueldb-storage-native/src/protected_frame.contract.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md).

**REQ-5B44FECCE02303534CEE-R197-01.** P1R1-FRAME0 checksum role MUST produce exact bounded structural CRC over prescribed spans and raw actual header100 SHA with separate original-input closure, no auth interpretation.

**TEST-5B44FECCE02303534CEE-R197-01 (NotRun; verifies REQ-5B44FECCE02303534CEE-R197-01).** PF-197-EC: independent fixture header CRC 0x33425bc9 and actual stored header SHA 0e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd1, frame CRC 0x6a6d2aee; flip trailer or hash header with CRC zeroed must mismatch; CRC32C standard 123456789 0xe3069283 remains anchor. NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 223 — D1C-ID1 structural encoding prerequisite

**REQ-5B44FECCE02303534CEE-R223-ENC-01.** Opaque local SHA256 wrapper accepts exact declared borrowed chunk inventory, charges full domain-inclusive FIPS extent bound before inspection, checks accumulated bytes <= 2^61−1 before updates, charges and polls cooperative cancel, exposes digest only on full success. Named domains exact request/wal-batch/wal-prefix/wal-object/manifest/segment/chunk/outcome-object/chunk-logical; Raw for separately declared raw vectors, never proof of authentication. CRC32C reflected 0x82f63b78 exact F1 ranges. Fixed 64-byte mode3 header verifies family, version, total length, expected family mask (WAL10 manifest/outcome12 segment/chunk0), optional/reserved zero, nonzero writer/object, CRC field zeroed. Single exact frame uses 16-byte prefix, strict registered family/kind/ordinal, zero flags, u32 LE payload extent and exact stored CRC over prefix+payload, rejects trailing/truncated bytes; only borrowed checked payload view, never complete file witness. Writer emits exact bytes under charged candidate vector; no semantic payload/chain membership or provider authority.

**TEST-5B44FECCE02303534CEE-R223-ENC-01 (verifies REQ-5B44FECCE02303534CEE-R223-ENC-01).** exact_sha_known_answers_and_doc67_vectors (three KAT + 16 independent golden hashes + separate request-domain KAT + CRC e3069283), f1_exact_header_frame_roundtrip (sealed WAL7 and Outcome9, both manifests, malformed mask/corrupt body/wrong ordinal/truncation/foreign kind), refused_digest_and_frame_expose_no_candidate (declared128/96 refusal, FIPS max overflow, final chunk grant refusal, early cancellation, exact settlement). These are structural scoped tests, not actual durable runtime attestation. Actual local selected implementation evidence is recorded separately; D0 metadata preserves runtime NotRun.


## Revision 235 — Isolated AP1-S1 raw stored-byte digest implementation

**REQ-5B44FECCE02303534CEE-R235-AP1-01.** Under the separate ap1-s1-stored-digest selector, the original fixed provider state holds a charged measured reservation and original grant borrow with exact admitted immutable source. Update only exact consecutive nonempty subslices at the original pointer and length under finite work, checked raw extent <=2^61−1; refused update poisons context. Finish consumes exactly once after complete observed extent and original EOF marker, releases the state reservation, no domain prefix, reset, prefix digest or alternate provider. Existing D1C checksum definitions remain separately selected under original feature and retain behavior; no authentication or public archive trust.

**TEST-5B44FECCE02303534CEE-R235-AP1-01 (NotRun in design; verifies REQ-5B44FECCE02303534CEE-R235-AP1-01).** Compare independent 0703616263 digest, reject equal foreign slice, incomplete finish and cancelled finalization; original D1C fixtures remain separate. Actual compiler/runtime evidence archived separately.


## Revision 236 — Isolated P1R1 structural fixture implementation

Exact existing CRC polynomial implementation reused for header [0,56), zero4, [60,100) and frame excluding final CRC trailer, bounded original input and checked work. Raw exact original100 SHA including CRC, one separately held digest state and final checked closure, no domain, prefix digest, provider/key/tag result. Actual independent fixture validated through native caller; D1C/AP1 and other checksum outputs preserved.


## Revision 238 — Exact archive-id1 structural owner

**REQ-5B44FECCE02303534CEE-R238-01.** Under separate archive-id1 only, expose the nine selected closed archive digest purposes B1Member, B1Bundle, B1Catalog, B1Rows, B1Outcomes, B1Id1Allocation, B1Id1State, H1BaseActive, H1Extent using exact Doc77/78/94 SDB1 purpose domain plus NUL and original checked structural_digest engine. No mode2 state digest alias, user domain string or receipt/authentication. Test independent literal SHA-256 known-answer values for same abc across all nine domains, split chunks, extent mismatch, cancellation, unchanged ordinary selected graph.

**TEST-5B44FECCE02303534CEE-R238-01 (NotRun in design; verifies REQ-5B44FECCE02303534CEE-R238-01).** Native selected owner tests and independently computed literal sealed digest/chain fixtures; missing middle reservation member, wrong original header, existing base object reuse, truncation and corrupt later seal, wrong record kind or structural end locator, resource refusal/cancellation and measured grant settlement. Verify actual selected graph and ordinary d1c-id1 regression. Local evidence indexed separately; actual source enrollment/pins, B1/H1 complete semantic replay and publication remain independent.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
