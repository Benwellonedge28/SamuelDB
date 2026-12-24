---
document_id: "SDB-DOC-BC76419B808E32A0E342"
title: "Rust contract: crates/samueldb-encoding/src/encoder.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/encoder.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/encoder.contract.md"
implementation_path: "crates/samueldb-encoding/src/encoder.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BC76419B808E32A0E342-813FFB0E44","REQ-BC76419B808E32A0E342-6D2BA34116","REQ-BC76419B808E32A0E342-R148-01","REQ-BC76419B808E32A0E342-R148-02","REQ-BC76419B808E32A0E342-R159-01","REQ-BC76419B808E32A0E342-R160-01","REQ-BC76419B808E32A0E342-R161-01","REQ-BC76419B808E32A0E342-R162-01","REQ-BC76419B808E32A0E342-R196-01","REQ-BC76419B808E32A0E342-R235-01"]
test_ids: ["TEST-BC76419B808E32A0E342-A2E94225D0","TEST-BC76419B808E32A0E342-4F0E64211D","TEST-BC76419B808E32A0E342-3C46EDE415","TEST-BC76419B808E32A0E342-R148-01","TEST-BC76419B808E32A0E342-R148-02","TEST-BC76419B808E32A0E342-R159-01","TEST-BC76419B808E32A0E342-R160-01","TEST-BC76419B808E32A0E342-R161-01","TEST-BC76419B808E32A0E342-R162-01","TEST-BC76419B808E32A0E342-R196-01","TEST-BC76419B808E32A0E342-R235-01"]
referenced_requirement_ids: ["F08","F09","F61","F64"]
prior_document_sha256: "957a95cba2e29253e72c397ea41f11d5859a023c48cdda5d81db852d9c873e9b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7cfb23195838751099d768bab88170e66b3f62ea7ab0376bdd21c74bc12d9129"
paired_requirement_tests: [{"requirement":"REQ-BC76419B808E32A0E342-R148-01","test":"TEST-BC76419B808E32A0E342-R148-01","status":"NotRun"},{"requirement":"REQ-BC76419B808E32A0E342-R148-02","test":"TEST-BC76419B808E32A0E342-R148-02","status":"NotRun"},{"requirement":"REQ-BC76419B808E32A0E342-R159-01","test":"TEST-BC76419B808E32A0E342-R159-01","status":"NotRun"},{"requirement":"REQ-BC76419B808E32A0E342-R160-01","test":"TEST-BC76419B808E32A0E342-R160-01","status":"NotRun"},{"requirement":"REQ-BC76419B808E32A0E342-R161-01","test":"TEST-BC76419B808E32A0E342-R161-01","status":"NotRun"},{"requirement":"REQ-BC76419B808E32A0E342-R162-01","test":"TEST-BC76419B808E32A0E342-R162-01","status":"NotRun"},{"requirement":"REQ-BC76419B808E32A0E342-R196-01","test":"TEST-BC76419B808E32A0E342-R196-01","status":"NotRun"},{"requirement":"REQ-BC76419B808E32A0E342-R235-01","test":"TEST-BC76419B808E32A0E342-R235-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-encoding/src/encoder.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/encoder.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A validated typed value, codec revision and authorized output grant yield one exact canonical frame.

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Select declared tag, validate payload size with checked arithmetic, then emit shortest length framing and exact payload bytes.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported type or insufficient output grant produces no successful partial frame.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** One Null frame is exactly 00 00; a disallowed unknown semantic tag cannot be emitted by ordinary typed encoding.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Canonical codec admission and publication (R081)

Before encoding, determine or safely bound complete frame extent (tag, shortest length and nested payload), reserve output and work, and stage exact validated bytes within the approved sink contract. Bytes retained by the sink transfer ownership/accounting only on success; partial streaming transport effects, where separately qualified, remain an incomplete envelope rather than a successful encoded value. Fixture: boundary payload sizes 127 and 128 require different length-prefix widths; a final-byte shortage never yields a complete-frame receipt.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

EncodeOne takes immutable value snapshot, requested exact codec and output reservation. Calculate canonical payload size and shortest LEB128 width from that same snapshot, then compose frame and transfer only completed output ownership. Fixture a valid 128-byte Text body uses length 80 01; a grant sized as for a one-byte length refuses without emission of a complete frame.

## Paired interface R091 · G03

[Integration rule G03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g03) · [Counterpart](../../../crates/samueldb-encoding/src/decoder.contract.md).

G03 → crates/samueldb-encoding/src/decoder.contract.md. CompleteCV1Output(immutableValue,qualifiedRole,reservation) emits tag, shortest length and exact reserved body, marking completion only after writing the last byte. Frame role stays out-of-band at this seam. Fixture Text(ab) is 06 02 61 62 and one-byte-short sink cannot present a complete output with valid prefix.

## Implementation acceptance R094-MODEL-15

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Admit immutable exact Text é followed by NUL as valid CV1 Text outside lexical-SQL restrictions: canonical frame 06 03 C3 A9 00. Staged output reservation below five bytes cannot emit success or typed partial output. Close only temporary workspace; move fully completed buffer to its retained output owner after success.

## End-to-end schedule R099-N01-3

[Implementation schedule N01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n01) · [Step 1](../../../crates/samueldb-numeric/src/limb.contract.md#end-to-end-schedule-r099-n01-1) · [Step 2](../../../crates/samueldb-numeric/src/arithmetic.contract.md#end-to-end-schedule-r099-n01-2). Documentary acceptance only; not executed.

N01 role 3/3 · Only after the original dual result is complete, its selected remainder can enter an explicitly requested scalar CV1 encode as 03 02 02 01. No new tuple frame or result-kind tag. A sink accepting only three bytes yields no complete remainder frame; earlier quotient scratch cannot supply a released output or a committed result.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Measure full CV1 output bytes and ownership transfer for R099-N01's authorized remainder −1, independently expected 03 02 02 01. Force a three-byte output grant and verify no complete frame/result registration and no retained output charge. A sink reporting success for a valid-looking prefix, any version/profile fallback, or a matching digest without exact bytes blocks this encoder's qualification.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Input is already checked immutable typed value/row with complete descriptor and exact codec edition; obtain resource reservation before canonical extent and complete sink transfer. Encoding owns deterministic bytes and framing; caller/storage owns format admission and any effect decision. Unknown format, unsupported type or missing reservation gives no successful frame; do not add a storage, catalog or caller-stack dependency to obtain write proof.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A complete accepted frame transfers owned output only after declared bytes and EOF/extent agree with the qualified sink contract. Insufficient reservation or optional unsupported role yields no success and cannot publish a prefix as the whole value. Release private encode result or mark transport incomplete according to admitted outer protocol; retry requires a fresh complete qualified envelope and does not itself repeat a stored effect.

## Master clause reconciliation R120 M11-016

[Pinned master clause M11-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L596-L596) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m11-016). Reviewed-partial; design only, runtime NotRun.

Canonical write uses explicit tag, shortest declared length and field/ordinal rules, never Rust memory image, padding or enum discriminant layout. Independent host/build golden for Text "ab" is 06 02 61 62, and descriptor-bound row construction emits cells in descriptor order from typed input. A size match to native struct is not byte proof; if exact staging extent cannot be reserved, refuse instead of serializing a partial native buffer.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required at the canonical scalar/row boundary: qualify exact typed bytes, correctly scoped descriptor slots and complete owned output transfer. An incorrect declared frame length, native layout serialization, or truncated output treated as success blocks the first harness. Do not enable wider CV1 or emit a prefix as success. Exit via exact byte vectors and insufficient-output/grant refusals under [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume checked typed values through the types/numeric dependency and bounded resource/platform output support; encoding writes canonical bytes, not a table, backup manifest authority or writer decision. Caller selects qualified profile and receives only complete staged frame, so no storage/transaction edge needed for validation. Unavailable complete output or incompatible type blocks transfer, never issues commit despite successful framing.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-ENC-TEXT: exact Text "é!" is independently encoded CV1 as 06 03 C3 A9 21. Grant four output bytes against required five, and observe no complete frame, no retained output token and released temporary buffers. Record complete positive bytes and gated negative result separately on same qualified codec role; no fallback shorter Text or truncated transport credit.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-002

**Large power encode roundtrip.**

- **Input and exact expected result:** Candidate CV1 Integer 10^10000 has 10001 decimal digits and a 4153-byte magnitude; positive sign makes payload 4154 bytes, canonical tag/length prefix 03 BA 20. With adequate scoped span grant, decoding returns exactly 10^10000, including its independently expected digits, never an approximate host float.
- **Scope, failure and reviewer evidence:** Reviewer retains target admission, independent integer bit-length and shortest-length fixture, actual total prefixed extent and canonical digest. Insufficient grant explicitly refuses before returning any complete frame; these are test sizes, not semantic caps.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/encoder.rs | Review section |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BC76419B808E32A0E342-813FFB0E44 | 12 | requirement_group |
| REQ-BC76419B808E32A0E342-6D2BA34116 | 17 | requirement_group |
| TEST-BC76419B808E32A0E342-A2E94225D0 | 22 | evidence_group |
| TEST-BC76419B808E32A0E342-4F0E64211D | 55 | evidence_group |
| TEST-BC76419B808E32A0E342-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Immutable supported typed value snapshot or descriptor-bound row, explicit qualified CV1 role/version and live output/work grant → one complete canonical frame, or no successful output. Sink ownership transfer only after full frame accepted.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [resource.md](../../../docs/implementation/crates/resource.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md).

### Normative behaviour and paired verification

**REQ-BC76419B808E32A0E342-R148-01.** MUST select tag by owning type/role; derive canonical extent and minimum LEB128 length, precheck arithmetic and obtain all required capacity from same immutable snapshot. No host struct memory dump, hidden float conversion or semantic digit ceiling.

**TEST-BC76419B808E32A0E342-R148-01 (NotRun; verifies REQ-BC76419B808E32A0E342-R148-01).** Text of 127 ASCII a octets has prefix 06 7F and total 129 octets; 128 a has prefix 06 80 01 and total 131. Grant 130 bytes for latter refuses before successful complete-frame output; grant 131 subject to separate work/memory budget yields exact bytes. Compare source typed value and independent byte count.

**REQ-BC76419B808E32A0E342-R148-02.** MUST stage complete validated bytes before successful ownership transfer. Cancellation or sink failure before completion retires only encoder-owned bytes/holds; no complete frame receipt, unseen storage effect or implicit retry. Separately qualified transport can report incomplete delivery but not completed value.

**TEST-BC76419B808E32A0E342-R148-02 (NotRun; verifies REQ-BC76419B808E32A0E342-R148-02).** Encode empty Text 06 00 and empty Bytes 07 00, distinct tags. Inject sink failure at final octet of positive Integer(256) = 03 03 01 01 00; check no successful frame receipt, scratch cleanup and unchanged caller-owned input; retry only fresh authorized grant.

### Applicability and open decisions

No transaction effect, physical storage publication or type registry. Actual output role and receiver authority supplied upstream; G1-V scalar/row only; wider codecs separately admitted.

**Open before D4:** Need independent shortest-length boundaries and exact grant/ownership transfer evidence with Safe Rust allocation path; no particular sink ABI frozen.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Encoder counterpart to approved G1-V length representation
The canonical shortest unsigned LEB128 prefix remains exact mathematical unsigned length of the same immutable payload. First obtain complete checked payload extent plus tag/prefix overhead under the actual authorized output reservation. Repeatedly emit remaining length modulo 128 with continuation while quotient is nonzero, then final quotient octet (including one zero octet for empty payload). No fixed host-width wire ceiling or artificial digit limit: the selected complete finite buffer/extent grant constrains actual representable output. Checked overhead/capacity and grant insufficiency refuse ResourceExhausted before returning any successful output; no encoded prefix or truncation escapes. This agrees with decoder R156 extent-bound recognition and retains existing R148-01/02 shortest 127/128, short-grant, empty and sink-failure fixtures unchanged. No wider streaming output or extra format qualification granted.

Controlling design references: [decoder.contract.md](decoder.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Preserve canonical emission and leave provider writes to the durable owner.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-BC76419B808E32A0E342-R159-01.** Encoder MUST emit bytes only for explicitly selected and admitted profile semantics, without converting a G1 result into a durable record or receipt.

**TEST-BC76419B808E32A0E342-R159-01 (NotRun; verifies REQ-BC76419B808E32A0E342-R159-01).** NotRun: request checkpoint serialization of one G1-V value without a verified durable context. No durable object or receipt may result; existing volatile canonical result is unchanged.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Emit existing CV1 and D1C.1 values unchanged. Only explicitly selected candidate serializers emit proof bytes; bytes do not authorize issuance.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md).

**REQ-BC76419B808E32A0E342-R160-01.** The encoder MUST validate mode, canonical nested lengths and complete scope inputs before candidate reservation bytes leave the codec.

**TEST-BC76419B808E32A0E342-R160-01 (NotRun; verifies REQ-BC76419B808E32A0E342-R160-01).** NotRun: Encode a synthetic body with ObjectID 02 and retry epoch 1; inspect BE ID and LE epoch, and attempt epoch 2. Valid byte result is not durable receipt; epoch 2 refuses.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

A known canonical borrowed request and typed mode/family determine exact proposed output extent. Validate without copying request into unmanaged scratch, retaining identical D1C.1 bytes. Codec returns complete charged bytes or refusal, not evidence of authority to append.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md).

**REQ-BC76419B808E32A0E342-R161-01.** Encoder MUST check nested sizes and obtain output ownership before writing any result; refuse/cancel without leaking prefix or candidate buffer and preserve original request/digest inputs.

**TEST-BC76419B808E32A0E342-R161-01 (NotRun; verifies REQ-BC76419B808E32A0E342-R161-01).** NotRun: Deny the final byte of size grant for an otherwise valid reservation request: no output/prefix and supplied request retained. Under adequate grant, complete candidate frame ends exactly at assigned boundary; no WAL call.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Scope-qualified variant metadata accepts existing immutable B1/H1 member bytes; codec cannot mint missing expected evidence or call providers. Private staging/publish owned by B/H orchestration.
For archive-id1 the encoding owner supplies qualified bounded primitive field/CV1/F1/digest roles only through the existing storage-api dependency/forwarded role. Backup owns B1/H1 header/member enumeration, coverage/cardinality, preimage composition and external-cut reconciliation; these rules are not a duplicate full archive implementation in encoding and do not create a backup→encoding direct edge. Any structural result is inert.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [lib.contract.md](../../samueldb-storage-api/src/lib.contract.md).

**REQ-BC76419B808E32A0E342-R162-01.** Encoder MUST size checked member and group extents under budgets, preserving exact archived member bytes. Any absent required allocation or coverage result refuses before complete output transfer; no repair or fall back.

**TEST-BC76419B808E32A0E342-R162-01 (NotRun; verifies REQ-BC76419B808E32A0E342-R162-01).** NotRun: Deny one byte of total staging grant for a valid B1-ID1 archive and compare source bytes untouched, no qualified publication. Later sufficient grant still requires trusted expected H/cut and staging barrier evidence.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Metadata map writer accepts canonical ordered primitive/sequence field descriptors from consumer, no field meaning. Calculate exact shortest-varint lengths via checked u64 sizes, nested enclosing size and u32 frame policy bound; preflight complete destination span and conservative charged write/traversal work, immutable descriptors retained across sizing/fill. No writes until all validation/capacity/grant checks pass; fill in original ordered keys, emit tag03 metadata Integer canonical zero or minimal positive magnitude, tag06 Text, tag08 concatenated frames, tag09 concatenated key/value pairs. Fill fixed caller buffer exact prechecked span using checked positions, no allocation/callback/grant acquisition after fill starts. Return written extent only once exact; no bytes beyond destination prefix touched; refused preflight leaves canary intact. No actual W1 header or operation encoding in Encoding.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

**REQ-BC76419B808E32A0E342-R196-01.** Metadata encoder MUST preserve canonical shape and complete private write semantics, no partial caller-visible result on preflight failure.

**TEST-BC76419B808E32A0E342-R196-01 (NotRun; verifies REQ-BC76419B808E32A0E342-R196-01).** HC0-01/04: map fixture payload exact bytes; undersized buffer or invalid descriptor/insufficient grant leaves canary unchanged, no arbitrary field codec.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Selected prepared metadata map accepts immutable ordered Text-key field descriptors with UInt/Text or homogeneous UInt/Text sequences, sizes exact complete envelope before fill. Recheck input descriptor work and destination length/output grant and precharge complete write before mutation; fill has no allocation, callback or fallible resource operation after start. Exact immutable prechecked frame extents and bytes only, no protocol registry. HC0 independent byte fixture, repeat read, malformed/duplicate/trailing/overlong/mixed/UInt-width controls, unchanged destination on refused capacity or work; default typed encoders remain separately gated.

REQ-BC76419B808E32A0E342-R235-01 / TEST-BC76419B808E32A0E342-R235-01 — runtime observation remains separate from this contract.
