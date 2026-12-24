---
document_id: "SDB-DOC-8359099BF0DB3E9A2016"
title: "Rust contract: crates/samueldb-encoding/src/decoder.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 14
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/decoder.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/decoder.contract.md"
implementation_path: "crates/samueldb-encoding/src/decoder.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8359099BF0DB3E9A2016-813FFB0E44","REQ-8359099BF0DB3E9A2016-6D2BA34116","REQ-8359099BF0DB3E9A2016-R148-01","REQ-8359099BF0DB3E9A2016-R148-02","REQ-8359099BF0DB3E9A2016-R155-01","REQ-8359099BF0DB3E9A2016-R156-01","REQ-8359099BF0DB3E9A2016-R157-01","REQ-8359099BF0DB3E9A2016-R159-01","REQ-8359099BF0DB3E9A2016-R160-01","REQ-8359099BF0DB3E9A2016-R161-01","REQ-8359099BF0DB3E9A2016-R162-01","REQ-8359099BF0DB3E9A2016-R163-01","REQ-8359099BF0DB3E9A2016-R196-01","REQ-8359099BF0DB3E9A2016-R197-01","REQ-8359099BF0DB3E9A2016-R226-01","REQ-8359099BF0DB3E9A2016-R235-01"]
test_ids: ["TEST-8359099BF0DB3E9A2016-A2E94225D0","TEST-8359099BF0DB3E9A2016-53324E2052","TEST-8359099BF0DB3E9A2016-F6E841C861","TEST-8359099BF0DB3E9A2016-R148-01","TEST-8359099BF0DB3E9A2016-R148-02","TEST-8359099BF0DB3E9A2016-R155-01","TEST-8359099BF0DB3E9A2016-R156-01","TEST-8359099BF0DB3E9A2016-R157-01","TEST-8359099BF0DB3E9A2016-R159-01","TEST-8359099BF0DB3E9A2016-R160-01","TEST-8359099BF0DB3E9A2016-R161-01","TEST-8359099BF0DB3E9A2016-R162-01","TEST-8359099BF0DB3E9A2016-R163-01","TEST-8359099BF0DB3E9A2016-R196-01","TEST-8359099BF0DB3E9A2016-R197-01","TEST-8359099BF0DB3E9A2016-R226-01","TEST-8359099BF0DB3E9A2016-R235-01"]
referenced_requirement_ids: ["F08","F09","F61","F64"]
prior_document_sha256: "2acadad846e018f339a64a85d69440f5bac1830c805595e4e4bdacd0603c7672"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "35a704bcb8bb07f6676a8642f466fcea75237b8e9abf579e5ed85068e7c56645"
paired_requirement_tests: [{"requirement":"REQ-8359099BF0DB3E9A2016-R148-01","test":"TEST-8359099BF0DB3E9A2016-R148-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R148-02","test":"TEST-8359099BF0DB3E9A2016-R148-02","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R155-01","test":"TEST-8359099BF0DB3E9A2016-R155-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R156-01","test":"TEST-8359099BF0DB3E9A2016-R156-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R157-01","test":"TEST-8359099BF0DB3E9A2016-R157-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R159-01","test":"TEST-8359099BF0DB3E9A2016-R159-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R160-01","test":"TEST-8359099BF0DB3E9A2016-R160-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R161-01","test":"TEST-8359099BF0DB3E9A2016-R161-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R162-01","test":"TEST-8359099BF0DB3E9A2016-R162-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R163-01","test":"TEST-8359099BF0DB3E9A2016-R163-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R196-01","test":"TEST-8359099BF0DB3E9A2016-R196-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R197-01","test":"TEST-8359099BF0DB3E9A2016-R197-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R226-01","test":"TEST-8359099BF0DB3E9A2016-R226-01","status":"NotRun"},{"requirement":"REQ-8359099BF0DB3E9A2016-R235-01","test":"TEST-8359099BF0DB3E9A2016-R235-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Generic raw schema grammar parser, schema DDL and SCHEMA-DRAFT1 migration authority remain distinct; typed descriptor validation beyond selected codec belongs to owner."}
---

# Rust contract: crates/samueldb-encoding/src/decoder.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/decoder.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A bounded byte span, named codec and depth/work limits yield an exact typed frame result with checked consumption.

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate tag and canonical shortest length before allocation, then consume exactly the admitted nested payload boundaries.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Truncated or overlong frame, extra top-level bytes or unknown mandatory tag rejects rather than accepting a prefix.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Decode 00 00 successfully, then reject 00 00 00 as a single top-level value with trailing data.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V one exact value or descriptor-bound row (R060)

Decode proves authorized scope before protected data inspection; then validates reachable envelope, lengths and grant before any materialization. For bounded scalar or row input return exactly one owned typed result or terminal typed refusal after full consumption; no trailing frame, unknown required tag, nonminimal length or alternate numeric identity. Check every row child in declared descriptor order and require exact slot types/count; bounded output before release. A valid extent too large for grant is ResourceExhausted, not malformed by size. Fixture row [True, Null] at suitable descriptor is `08 04 02 00 00 00`; overlong integer length `03 82 00 01 01` and appended byte after any complete frame refuse without publication.

## Canonical codec admission and publication (R081)

Use checked enclosing span ends as hard bounds for all nested lengths, including decimal/rational nested Integer frames. A declared child extent cannot borrow following records or any bytes outside its parent; exact parent consumption is required after the final child. Fixture: a decimal's second integer length crossing the parent end rejects even when the backing buffer has those bytes; do not return a valid first integer as typed output.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DecodeOne takes pinned CV1 mode, authoritative bounded input span and resource context, returning one owned validated value or complete refusal. Check tag and stop/minimality of length, check parent end using subtraction rather than unchecked offset+length, then dispatch child validation; consume exactly the authorized span. Fixture 06 02 61 62 gives Text(ab), truncated 06 02 61 and appended 00 each refuse with no previously published scalar.

## Paired interface R091 · G03

[Integration rule G03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g03) · [Counterpart](../../../crates/samueldb-encoding/src/encoder.contract.md).

G03 ← crates/samueldb-encoding/src/encoder.contract.md. ReadCompleteCV1(bytes,qualifiedRole,grant) binds expected role, verifies exact envelope consumption and semantic domain, then returns one typed value or refusal with no streamed prefix. Fixture 06 02 61 62 returns Text(ab); 06 02 61 or canonical frame plus arbitrary byte rejects, regardless of whether an upstream sink declared completion.

## Implementation acceptance R094-MODEL-16

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Decode exactly the authorized complete Null frame 00 00, with no content allocation beyond admitted result representation; 00 01 00 refuses a nonempty Null body, and 00 00 00 refuses extra input. A top-level validator must not expose Null before reaching exact EOF; incomplete/framing error drops all staged result ownership.

## End-to-end schedule R099-N03-3

[Implementation schedule N03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n03) · [Step 1](../../../crates/samueldb-encoding/src/format_version.contract.md#end-to-end-schedule-r099-n03-1) · [Step 2](../../../crates/samueldb-encoding/src/checksum.contract.md#end-to-end-schedule-r099-n03-2). Documentary acceptance only; not executed.

N03 role 3/3 · Only owner-admitted verified inner CV1 spans reach qualified exact-value decoding after any required independent protected auth. Test a declared complete Text inner frame 06 02 6F 6B yielding "ok", then inject failed auth or trailing inner 00; no early typed output. The inner frame alone is not a whole F1 record, and no fallback from failed protection to plaintext is permitted.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Capture exact input span and typed payload for R099-N03's admitted inner frame 06 02 6F 6B→Text("ok") under the selected role; independently check prefix length/EOF. Add trailing 00 and require no typed value or retained content; separately where qualified protected envelope auth fails, any decoder-visible plaintext/result is a blocker. Inner scalar decoding evidence never claims F1 record authentication.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

After the caller supplies explicit admitted codec/role and resource context, verify frame shape, budget and exact consumed span before dependent semantic parsing. Delegate numeric normalization proof and type/descriptor checks to their owning dependencies, then transfer value only after all boundaries agree. Protected context is supplied by the authority, not derived from checksum or a valid CV1 prefix. Unqualified mandatory tag/version or unavailable proof blocks decode without a prefix value.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For qualified CV1-STREAM1, admitted EOF inside a length/body is TruncatedFrame, complete nonminimal length is NonCanonical, and bytes after the one complete frame before envelope end are TrailingBytes. Empty fragment alone proves none of them. No pre-EOF result or canonical identity is delivered; discard private buffers on failure and a fresh authorized complete envelope must be used rather than resuming after rejected closure.

## Master clause reconciliation R117 M11-009

[Pinned master clause M11-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L587-L587) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m11-009). Reviewed-partial; design only, runtime NotRun.

For qualified CV1-STREAM1, distinguish an incomplete length sequence such as tag 06 then 81 at final EOF (TruncatedFrame) from complete nonminimal length 81 00 (NonCanonical). A temporary empty fragment is neither EOF nor decoded Empty; do not allocate a claimed payload until stop bit, width, shortest encoding and reserved enclosing span qualify. Successful fragment partitioning cannot alter the canonical bytes or prematurely transfer an owned Text prefix.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required at its narrow harness: accept exactly one admitted CV1 scalar or checked descriptor-bound row, refusing nonminimal length, trailing bytes and unavailable inner evidence without early output. Full composite/stream modes are not prerequisites and remain gated. Exit after exact golden decode/round-trip and typed/size/refusal evidence under [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md), not a successful parser import.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Encoding may consume types, numeric, resource, platform and error evidence. Framing/carrier checks are codec-owned; exact typed semantics are shared dependencies and protected authentication/permission arrives from governing caller. No direct storage, transaction or catalog lookup makes a parsed prefix authoritative. Without expected role/descriptor, complete span, budget or required protection proof, withhold typed output instead of opening another codec mode.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-DEC-BYTES: exact authorized frame 07 02 00 FF returns typed Bytes 00 FF, whereas same bytes under tag 06 fail strict UTF-8 and extra 00 after the byte frame fails exact top-level consumption. Independently record real consumed span and final transfer boundary, zero earlier typed output and closed reservations on every refusal. This is the scalar harness, not F1, bulk archive or arbitrary CV1 composite proof.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-003

**Leb length boundary.**

- **Input and exact expected result:** For admitted Integer 2^1000 use 126 magnitude bytes plus sign, payload 127 and shortest length 7F. For Integer 2^1008 use 127 magnitude bytes plus sign, payload 128 and shortest length 80 01. The tag is 03 for both, and prefix order reflects length not numeric comparison.
- **Scope, failure and reviewer evidence:** Run bounded decode with valid frames and redundant BER-like length bytes FF 00 for 127; non-shortest form rejects. Preserve independent expected byte counts, grant, consumed offset and absence of complete value on short frame.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R112 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/decoder.rs | Review section |
| Compatibility | L83: Release qualification relevance R122 | Review section |
| Observability | L59: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8359099BF0DB3E9A2016-813FFB0E44 | 12 | requirement_group |
| REQ-8359099BF0DB3E9A2016-6D2BA34116 | 17 | requirement_group |
| TEST-8359099BF0DB3E9A2016-A2E94225D0 | 22 | evidence_group |
| TEST-8359099BF0DB3E9A2016-53324E2052 | 59 | evidence_group |
| TEST-8359099BF0DB3E9A2016-F6E841C861 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Exact caller-approved span, role, declared CV1 version, optional pinned row descriptor and live reservation → one owned validated typed scalar or bound row. Nested child parsing is internal and never an independently handed-off prefix value.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [372-r055-data-interchange-contract.md](../../../docs/implementation/372-r055-data-interchange-contract.md) · [resource.md](../../../docs/implementation/crates/resource.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired verification

**REQ-8359099BF0DB3E9A2016-R148-01.** MUST check observable tag/length under admitted profile, bounded shortest unsigned LEB128 stop/minimality and checked end arithmetic before allocation/materialization. Every nested child must fit its parent extent and consume exactly its declared length; backing bytes cannot extend the parent.

**TEST-8359099BF0DB3E9A2016-R148-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R148-01).** Decode 06 02 61 62 as Text(ab); refuse nonminimal 06 81 00 61, unterminated 06 80, truncated 06 02 61, and trailing 06 02 61 62 00 on exact single-envelope entry. For 04 07 03 01 00 03 03 01 02 03, declared decimal payload ends before final 03; reject crossing child even though backing contains octet. No prefix typed result or outstanding scratch.

**REQ-8359099BF0DB3E9A2016-R148-02.** MUST not consume protected body absent scope/profile proof; observable header and grant admission precede body checks. Valid oversized input stays ResourceExhausted, and cancellation releases partial allocations with no typed output. For separately admitted CV1-STREAM1, exact framing is independent of fragmentation, EOF required before release.

**TEST-8359099BF0DB3E9A2016-R148-02 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R148-02).** Give authorized text with minimal declared 128-byte length but only 127 bytes of input and adequate grant: truncate/refuse. Valid 128-byte input with insufficient grant refuses resources, no semantic verdict. STREAM1 input fragments [06], empty, [02 61], [62], EOF produce ab only at EOF; missing 62 or appended 00 rejects without earlier value.

### Applicability and open decisions

No arbitrary decoded map/extension in G1-V, schema discovery, implicit type conversion, storage write or durable receipt; STREAM1 is separate gate. Access owner supplies scope, numeric/types semantic validators, resource grant owner.

**Open before D4:** Run bounded allocation/work and fragmented input corpus including overflow at selected host span width, exact error precedence and cleanup; no new length maxima other than declared policy.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### Complete-span bounds pending length-policy freeze
Bounded G1-V single-frame decode never wraps length/offset, allocates from unqualified length, reads beyond the authorized enclosing span, or treats failed host index conversion as proof of invalid arbitrary-width logical numeric meaning. Check admitted scope and observable framing, compare declared extent against approved bounds, use checked subtraction before converting to index or allocating. No partial output or inner-byte verdict after refused grant. Exact length prefix representation ceiling or extent-based recognition rule, and the deterministic precedence when declared length exceeds both available bytes and grant, remain explicit D4 design selections. No new fixed semantic cap, STREAM1 activation or error code allocated.

Controlling design references: [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [validation.contract.md](validation.contract.md).

**REQ-8359099BF0DB3E9A2016-R155-01.** MUST prevent wrap, partial transfer and ungranted inner inspection for length declarations outside available or charged span.

**TEST-8359099BF0DB3E9A2016-R155-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R155-01).** Adequate grant with 07 80 01 and only 127 bytes refuses incomplete; complete 128-byte input undergrant refuses resources. Minimal ULEB128 2^64 (nine 80 octets then 02), no body: no wrap, allocation, prefix transfer on either selected 32/64-bit host; exact simultaneous extent/grant error class pending approved rule (NotRun).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Approved bounded CV1 length representation and refusal ties
Supersede the unresolved length representation and simultaneous undergrant/truncation clauses of R155 complete-span bounds pending length-policy freeze. Preserve REQ-8359099BF0DB3E9A2016-R155-01 and its test ID, and earlier requirements, now with an exact observed-error classification. G1-V accepts exactly one complete authorized immutable frame (or declared nested child inside its parent's authorized span), never a partial stream. No fixed wire width or max number of length octets is introduced; a valid payload necessarily fits its actual admitted enclosing finite byte extent. Work and all bytes that are inspected are charged to the selected scope, parent/child grant and deadline. Do not presume actual availability from a claimed length.

Reference shortest unsigned LEB128 recognition with extent cap (not semantic truncation):
1. After prior handle/scope/profile and cancel admission, establish the actual enclosing span supplied by the authorized caller and check/charge the tag/length prefix bytes before each inspection. Use the actual finite enclosing extent after tag as bound B; maintain consumed-prefix position, an exact accumulator A while A<=B, current radix weight W while W<=B and explicit exceeds-bound states for either. No allocation proportional to the claimed length or prefix length. Initialize A=0, W=1 (if B=0 then weight exceeds bound).
2. For each inspected prefix octet, use low seven bits d and continuation bit. If d>0 and weight exceeds bound, mark A exceeds B. Otherwise, while A and W are in-bound, compare d to floor((B-A)/W) before addition; if greater, mark A exceeds B; else add d*W exactly. Advance W by comparing against floor(B/128) before multiplying by 128; if exceeded mark weight-high. A zero d contributes nothing even when weight is high. Never wrap, narrow an out-of-bound accumulated value, or convert it to a host index.
3. If an inspected stop bit is absent before the confirmed enclosing span ends, return InvalidValue (truncated length); no grant to inspect the remaining bytes means ResourceExhausted, rather than claiming missing stop. If a stop bit is present and there was more than one length octet but the final d=0, return InvalidValue (nonminimal). Continue charged prefix recognition even if A already exceeds B so actual stop/minimality can be determined. Prefix syntax failure takes precedence over claimed body extent. No arbitrary octet ceiling beyond actual authorized span and grant.
4. On canonical stop, actual remaining body extent R is enclosing-span remainder after tag+prefix. If A exceeds B or exact A>R: InvalidValue (proved truncated/malformed body), even if subsequent payload-materialization grant would also be insufficient. If A is within R, that exact bounded value can safely become a host span length. For the exact one-frame outer admission, A<R proves trailing bytes and returns InvalidValue before body allocation; a nested child may occupy a proper prefix of its parent's remaining span only when its enclosing format permits the next child, and still may never cross the parent. Exact parent/body consumption remains mandatory.
5. When the body is structurally available and admitted, reserve needed payload/materialization/semantic validation work. Insufficient grant: ResourceExhausted; do not inspect inner content or classify unexamined UTF-8, numeric canonicality, denominator or type validity. When grant and exact span permit inspection, proved inner invalidity is InvalidValue or the already declared narrower semantic failure. If outer extent is actually unavailable (not a qualified complete G1-V span), only the established upstream refusal is returned; no fabricated truncation. Scope/cancel refusals retain their existing controlling priority. No STREAM1 activation or new wire ErrorCode/number; the explanatory malformed/truncated/nonminimal/trailing distinctions are local diagnostic reasons subject to the error owner's policy.

The reference uses only constant-size state relative to the supplied finite enclosing extent, and O(number of inspected prefix octets) bounded charged work. Larger legitimate mathematical values and longer physically available frames remain eligible under appropriately admitted resources. Release all temporary and candidate ownership on refusal; transfer only one complete validated value, never a prefix or claimed-length-derived allocation.

Controlling design references: [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [validation.contract.md](validation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md).

**REQ-8359099BF0DB3E9A2016-R156-01.** MUST recognize complete shortest unsigned LEB128 in a charged enclosing-span-bounded scan without host narrowing; proved nonminimal, unterminated or beyond-extent lengths are InvalidValue while an uninspected prefix undergrant refuses ResourceExhausted.

**TEST-8359099BF0DB3E9A2016-R156-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R156-01).** NotRun: supply complete authorized bytes 07 followed by minimal ULEB128 for 2^64 (nine 80 octets, then 02), no body; with enough prefix inspection grant result InvalidValue (proved truncated, not host overflow), even when body budget is zero. Charge fewer prefix bytes so the stop is not inspected: ResourceExhausted without malformed finding. Supply 07 81 00 61 with adequate prefix grant: InvalidValue nonminimal; 07 80 at confirmed end: InvalidValue unterminated. Repeat on independently qualified hosts without requiring a fixed semantic width. Prior R155 length fixture is now fully classified.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

G1-V bounded frame header base cases and tag tie. Use Error-owner R156 scope/profile, current injected-clock/cancellation/lifetime/deadline precedence and checked header-inspection allowance before accessing any protected input. The supplied actual authorized enclosing span is the concrete finite host-addressable extent, not a descriptor's claimed length; charge checked framing work through the owning resource grant. Once the enclosing extent is independently established under that grant, missing mandatory tag at extent zero or tag with no available length octet is an observed InvalidValue (incomplete frame). Never subtract a tag/prefix octet that is absent, synthesize a zero length, or access beyond extent. If framing work/authorized span evidence is unavailable, return the already established resource or scope refusal instead of claiming missing bytes. Inspect and charge the tag before reading the subsequent length; an observed unknown/reserved tag or a tag prohibited by the already admitted exact scalar/descriptor-bound row role is InvalidValue for that frame, not negotiation into another profile or skipping it. A truly unsupported required profile requested explicitly remains Unsupported before any tag access. When the admitted tag is valid, apply the existing R156 charged shortest-length recognition against the actual remaining span; continued-prefix inspection undergrant cannot classify an unobserved stop/minimality. The accumulator may be converted only after exact A<=actual host-addressable R and checked host conversion; inability to furnish qualified host-addressable span or reservation is resource/admission refusal, not arbitrary-width logical integer invalidity. Semantic payload/type/domain validation remains with its owner and under acquired body budget. No new wire number, streaming route, semantic cap or production capability.

Controlling design references: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [validation.contract.md](validation.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md).

**REQ-8359099BF0DB3E9A2016-R157-01.** After authorized scope and granted observable framing work, an actually empty frame or present valid tag without a length octet MUST refuse InvalidValue without underflow, synthetic zero payload or candidate allocation; an inspected disallowed tag MUST NOT trigger fallback.

**TEST-8359099BF0DB3E9A2016-R157-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R157-01).** NotRun: Admit G1-V exact scalar frame and sufficient bounded framing work. Test empty extent, 07 only, and 07 80 at confirmed end: InvalidValue in each, zero body allocation and owned values. Test FF with valid tag-read grant but no permitted body/length budget, assert InvalidValue after observed reserved/unknown tag and no next byte access. Test explicit unsupported wider CV1 request paired with FF under scope: Unsupported with zero tag reads. Test authorized 07 80 01 but grant stops before 01, assert ResourceExhausted without inferred malformed frame. No new result, header index remains checked and no retained capacity from refusal.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Keep R155–157 typed decoder expectations while making unbound detached bytes explicitly non-authoritative.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-8359099BF0DB3E9A2016-R159-01.** The durable typed decoder MUST require the selected verified bootstrap context; plausibly shaped CV1 bytes cannot promote structural validity to mode-2 admission.

**TEST-8359099BF0DB3E9A2016-R159-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R159-01).** NotRun: apply both valid and malformed detached fixture rows. Valid detached bytes remain structural-only; malformed bytes fail limits/canonical validity without partial values.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Only selected candidate dispatcher admits the proof frame and outcome suffix. Checked widths, unambiguous record end and scope qualify bytes; codec never validates provider authority.

Controlling design references: [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-8359099BF0DB3E9A2016-R160-01.** Decoder MUST reject a trailing octet, truncated count, or impossible LP extent before claiming a complete allocation entry.

**TEST-8359099BF0DB3E9A2016-R160-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R160-01).** NotRun: Construct candidate 0x0007 record with full body but 31 of 32 coordinate bytes, then with one trailing extra octet. Neither qualifies an allocation entry.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Decode a bounded borrowed frame slice after typed profile/family selection; returned structural evidence does not certify an admitted record. Candidate ownership or transferred semantic value remains withheld until exact end and all required reservations.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [checksum.contract.md](checksum.contract.md).

**REQ-8359099BF0DB3E9A2016-R161-01.** Decoder MUST prove each LP extent and final candidate coordinate extent inside the original granted outer slice, retaining checked offsets rather than allocating a staging clone merely to parse. Reject physical truncation separately from current resource refusal.

**TEST-8359099BF0DB3E9A2016-R161-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R161-01).** NotRun: Candidate outcome ends halfway through coordinate: invalid truncated when full claimed extent known absent. Repeat with physically complete bytes but insufficient input grant: resource refusal before inspecting suffix; neither returns value or proof.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Archive decoder retains bounded borrowed extents, separates declared count/length and verified source bytes, and never constructs authority or hands out a partial member.
For archive-id1 the encoding owner supplies qualified bounded primitive field/CV1/F1/digest roles only through the existing storage-api dependency/forwarded role. Backup owns B1/H1 header/member enumeration, coverage/cardinality, preimage composition and external-cut reconciliation; these rules are not a duplicate full archive implementation in encoding and do not create a backup→encoding direct edge. Any structural result is inert.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [checksum.contract.md](checksum.contract.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [lib.contract.md](../../samueldb-storage-api/src/lib.contract.md).

**REQ-8359099BF0DB3E9A2016-R162-01.** Before consuming or hashing any archive member or sealed record, decoder MUST prove checked prefix+payload extent lies within selected bounded slice and exact granted range; separate truncation from resource refusal.

**TEST-8359099BF0DB3E9A2016-R162-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R162-01).** NotRun: Declared H1 member length runs one octet past parent. Known truncated slice rejects malformed; physically present but grant one short gives resource refusal before reading that byte; neither publishes partial target.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Only already admitted owning profile and qualified extent may reach semantic decode. Malformed nested bytes are distinct from unsupported profile and missing owner evidence.

Controlling design references: [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md).

**REQ-8359099BF0DB3E9A2016-R163-01.** Protected-decoding handoff MUST accept bounded borrowed input under previously qualified separate authority and not invoke ID1 decode to recover from unsupported protection or rejected scope.

**TEST-8359099BF0DB3E9A2016-R163-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R163-01).** NotRun: Supply malformed nested bytes without qualified protected extent; no byte inspection or semantic failure falsely reported. Once legitimate protection scope exists, malformed nested input remains an error within that profile.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 196 — Candidate design closure

Selected metadata helper reuses canonical primitive span reader for tag, shortest ULEB128 and enclosing extent; charged inspection before each byte, prove exact complete top-level map and all child extents, use strict UTF8 visitor and bounded nonnegative Integer visitor. Return structural original-byte borrow only after full traversal. Check declared length against containing remaining extent without unchecked addition; accumulate bounded value with overflow flag while observing remaining charged prefix until stop/nonminimal/EOF; refuse bad shape on reached proof, grant denial before proof ResourceExhausted. No private decoded scalar or field result escapes prefix. Subsequent MapView/sequence iterators require new charged reads and may only visit previously checked original immutable spans. Existing G1-V scalar rejects tag09 unchanged.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

**REQ-8359099BF0DB3E9A2016-R196-01.** Borrowed metadata decoder MUST prove exact complete child consumption and canonical lengths before returning structural map view.

**TEST-8359099BF0DB3E9A2016-R196-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R196-01).** HC0-03/04: truncate after length continuation, nonminimal length, malformed last child and grant stop before failing child, each appropriate reached disposition and no partial structural view.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

New private verification source proposal: exact fuzz/fuzz_targets/schema_parse.rs relative ../../../fuzz/fuzz_targets/schema_parse.rs to crates/samueldb-encoding/src/decoder.rs as one private cfg(test)-only child under existing native d1c-id1 selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses. Keep previously approved fuzz package matrix unchanged: this is an Encoding-owner private unit child, not another Cargo fuzz feature.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [schema_parse.contract.md](../../../fuzz/fuzz_targets/schema_parse.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-8359099BF0DB3E9A2016-R197-01.** crates/samueldb-encoding/src/decoder.contract.md MUST admit exactly one new private child only under d1c-id1 cfg(test) for the stated named scope.

**TEST-8359099BF0DB3E9A2016-R197-01 (NotRun; verifies REQ-8359099BF0DB3E9A2016-R197-01).** NotRun: inspect crates/samueldb-encoding/src/decoder.contract.md normal/selected test source units, verify fuzz/fuzz_targets/schema_parse.rs only as one private child. Reject duplicate external fuzz/fuzz_targets/schema_parse.rs target or ordinary inclusion.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Generic raw schema grammar parser, schema DDL and SCHEMA-DRAFT1 migration authority remain distinct; typed descriptor validation beyond selected codec belongs to owner..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev226 — canonical durable create bytes

**REQ-8359099BF0DB3E9A2016-R226-01.** The exact approved schema_parse.rs is now a single private cfg(test) child of decoder.rs under d1c-id1. Ordinary module graph unchanged. The decoder fixture uses Encoding owner verify_d1c_descriptor, which verifies complete selected create shape, not authorized catalog recovery.

**TEST-8359099BF0DB3E9A2016-R226-01 (NotRun in design; verifies REQ-8359099BF0DB3E9A2016-R226-01).** Check test target dependency includes only exact registered private path, ordinary dependency excludes it; fixture original Doc67 ID1-B length/hash and every strict prefix, appended byte, overlong outer LEB, invalid tag and cancellation. Actual selected local evidence in separate register. No production qualification.


## R235 actual selected local owner integration

Selected HELLO decode_hello_map delegates exact structural bounded map validation to the owner composite helper and returns an immutable view over original complete payload, no protocol field registry, typed row/value, or unchecked constructor. Ordinary G1-V/D1C decoder and existing private schema corpus remain separately gated.

REQ-8359099BF0DB3E9A2016-R235-01 / TEST-8359099BF0DB3E9A2016-R235-01 — runtime observation remains separate from this contract.
