---
document_id: "SDB-DOC-B021F52B0B885C5EC9E4"
title: "Rust contract: crates/samueldb-encoding/src/canonical.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/canonical.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/canonical.contract.md"
implementation_path: "crates/samueldb-encoding/src/canonical.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B021F52B0B885C5EC9E4-813FFB0E44","REQ-B021F52B0B885C5EC9E4-6D2BA34116","REQ-B021F52B0B885C5EC9E4-R148-01","REQ-B021F52B0B885C5EC9E4-R148-02","REQ-B021F52B0B885C5EC9E4-R158-01","REQ-B021F52B0B885C5EC9E4-R161-01","REQ-B021F52B0B885C5EC9E4-R196-01","REQ-B021F52B0B885C5EC9E4-R224-01","REQ-B021F52B0B885C5EC9E4-R226-01","REQ-B021F52B0B885C5EC9E4-R227-01","REQ-B021F52B0B885C5EC9E4-R228-01","REQ-B021F52B0B885C5EC9E4-R229-01","REQ-B021F52B0B885C5EC9E4-R230-01","REQ-B021F52B0B885C5EC9E4-R231-01","REQ-B021F52B0B885C5EC9E4-R235-01"]
test_ids: ["TEST-B021F52B0B885C5EC9E4-A2E94225D0","TEST-B021F52B0B885C5EC9E4-054E306228","TEST-B021F52B0B885C5EC9E4-FCECD3959D","TEST-B021F52B0B885C5EC9E4-R148-01","TEST-B021F52B0B885C5EC9E4-R148-02","TEST-B021F52B0B885C5EC9E4-R158-01","TEST-B021F52B0B885C5EC9E4-R161-01","TEST-B021F52B0B885C5EC9E4-R196-01","TEST-B021F52B0B885C5EC9E4-R224-01","TEST-B021F52B0B885C5EC9E4-R226-01","TEST-B021F52B0B885C5EC9E4-R227-01","TEST-B021F52B0B885C5EC9E4-R228-01","TEST-B021F52B0B885C5EC9E4-R229-01","TEST-B021F52B0B885C5EC9E4-R230-01","TEST-B021F52B0B885C5EC9E4-R231-01","TEST-B021F52B0B885C5EC9E4-R235-01"]
referenced_requirement_ids: ["F08","F09","F61","F64","P099"]
prior_document_sha256: "8cf046ae7a1d8504ce7f0b03c8cf1e2a6656aa822418999674049ca624d02a24"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d745ad338e9af990464e89f383b1e7e36e2d74bbeebbcbd1c42b6ed581bcbc78"
paired_requirement_tests: [{"requirement":"REQ-B021F52B0B885C5EC9E4-R148-01","test":"TEST-B021F52B0B885C5EC9E4-R148-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R148-02","test":"TEST-B021F52B0B885C5EC9E4-R148-02","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R158-01","test":"TEST-B021F52B0B885C5EC9E4-R158-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R161-01","test":"TEST-B021F52B0B885C5EC9E4-R161-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R196-01","test":"TEST-B021F52B0B885C5EC9E4-R196-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R224-01","test":"TEST-B021F52B0B885C5EC9E4-R224-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R226-01","test":"TEST-B021F52B0B885C5EC9E4-R226-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R227-01","test":"TEST-B021F52B0B885C5EC9E4-R227-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R228-01","test":"TEST-B021F52B0B885C5EC9E4-R228-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R229-01","test":"TEST-B021F52B0B885C5EC9E4-R229-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R230-01","test":"TEST-B021F52B0B885C5EC9E4-R230-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R231-01","test":"TEST-B021F52B0B885C5EC9E4-R231-01","status":"NotRun"},{"requirement":"REQ-B021F52B0B885C5EC9E4-R235-01","test":"TEST-B021F52B0B885C5EC9E4-R235-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-encoding/src/canonical.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/canonical.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed candidate values or exact bytes under an admitted profile yield a canonical validation result suitable for digesting.

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Require unique numeric forms and canonical map order without using locale normalization or treating canonical bytes as comparator order.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflicting representations fail canonical validation instead of quietly changing identity in a committed reader.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject alternate encoded integer zero and a map whose repeated raw UTF-8 key would make hashing ambiguous.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Canonical codec admission and publication (R081)

Strict canonical validation is a predicate on received bytes under a named codec; do not normalize an accepted stored value to repair a bad encoding. Within CV1 exact tag identity is part of canonical identity; any authenticated semantic digest outside the codec must additionally bind its own domain and required descriptor context. Fixture: canonical Integer(1) and Decimal(1) differ, and a nonminimal Integer frame does not get the digest of normalized Integer(1).

## P099 · Contract-level requirement audit (R083)

Master clauses: [M11-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-001), [M11-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-002), [M11-015](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-015), [M11-016](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-016), [M11-018](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-018), [M11-019](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-019), [M11-020](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-020), [M11-021](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-021).

Compare proposed canonical frames against independently generated byte fixtures across qualified targets and compiler versions; emit declared tag, shortest unsigned LEB128 and exact payload, never memory image or internal limb order. Fixture value −256 yields identical explicit integer bytes on different qualified host architectures; any native-layout shortcut that differs is excluded from qualification, not translated in committed decode.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ConfirmCanonicalIdentity takes two exact frames in the same authorized type domain plus claimed comparison role. Use verified canonical bytes for identity; route ordering to the type comparator and never hash authority metadata away when a higher envelope requires it. Fixture CV1 length prefix would order z before aa but D1C Text keys order aa before z; equal numeric values in Integer and Decimal are not equal canonical identities.

## Paired interface R090 · A02

[Integration rule A02](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a02) · [Counterpart](../../../crates/samueldb-numeric/src/bigdecimal.contract.md).

A02 ← crates/samueldb-numeric/src/bigdecimal.contract.md. VerifyCanonicalDecimalValue(receivedFrame,typedProfile,grant) checks exact canonical exponent/coefficient invariants on the original bytes before accepting identity, with separate comparators for query order. Fixture the qualified pair (123,−1) encodes one identity; incoming pair (1230,−2) rejects in strict decode even though an explicit constructor can make them mathematically equal.

## Implementation acceptance R095-MODEL-07

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified wider CV1 text-key map, keys 'aa' then 'b' are strict byte order irrespective of unequal length prefixes. Canonical map with values false and true is 09 0B 06 02 61 61 01 00 06 01 62 02 00. Reversing complete pairs preserves length but refuses strict canonical admission; temporary entries are dropped, and qualified G1-V scalar harness does not gain generic map decode.

## End-to-end schedule R099-N02-3

[Implementation schedule N02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n02) · [Step 1](../../../crates/samueldb-numeric/src/bigdecimal.contract.md#end-to-end-schedule-r099-n02-1) · [Step 2](../../../crates/samueldb-numeric/src/comparison.contract.md#end-to-end-schedule-r099-n02-2). Documentary acceptance only; not executed.

N02 role 3/3 · Evidence from canonical round-trip preserves original normalized pairs A and B and typed operation inputs; bytewise lexical order is not a substitute for N02 semantic Greater. Alternative unfolded coefficient representation of A rejects strict decoding even if mathematically equal; failed or interrupted comparison does not get a success digest by independently hashing valid operands.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use R099-N02 pair A=(−125,7), independently listed minimal CV1 children and frame 04 08 03 02 02 7D 03 02 01 07. Establish exact byte equality and complete consumption against both canonical encode and strict receive paths. An alternative coefficient/exponent (−1250,6) must refuse even when it represents A mathematically; accepting normalized decoded output or treating byte order as numeric order blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Accept only declared canonical profile, exact span and independent typed/numeric evidence appropriate to strict validation. Verify unique normalized payload and framing as received before returning bytes or digest inputs to their scoped consumer; do not normalize untrusted persisted frames to manufacture canonicality. Missing format proof or inexact normalization work blocks canonical identity, and matching bytes alone do not establish comparator or mutation authority.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A canonical frame may support exact typed identity within its qualified domain; a well-formed but noncanonical representation cannot be silently repaired in strict receive or committed-reader paths. Reject both alternate identity and unauthorized type before transferring canonical evidence, releasing temporary buffers. An explicit tolerant import remains a separate operation and its normalized output never validates the original stored representation.

## Master clause reconciliation R119 M11-022

[Pinned master clause M11-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L603-L603) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m11-022). Reviewed-partial; design only, runtime NotRun.

Canonical round-trip identity requires complete successful decode followed by re-encoding under the same typed edition, not byte digest comparison alone. For integer −256 verify exact CV1 03 03 02 01 00 and refusal of a redundant magnitude octet; a normalizer that rewrites invalid input into these bytes has not proven its original integrity. Bind higher-layer integrity/authorization proofs independently and do not use canonical bytes as numerical or collation order.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C persisted identity gate: strict accepted row/key frames must round-trip byte-for-byte within the exact mode and descriptor, without using bytes as numeric order or normalizing malformed persisted inputs. Do not admit candidate frame to replay or checkpoints when canonical proof is unavailable. Exit with synthetic cross-target canonical vectors and authorized durable identity/load controls under [d1c typed embedded profile](../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [d1c rows keys and reads](../../../docs/implementation/73-d1c-rows-keys-and-reads.md); scalar G1-V evidence alone is not durable.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Encoding may use types/numeric to validate canonical meaning and resource/platform/error for bounded framing, but cannot pull schema or catalog into a canonical validator to locate an alternate descriptor. Receive the named authorized profile and exact immutable span from caller, then return canonical byte evidence only. Unknown mandatory semantics or failure to prove exact consumption stops handoff with no typed-value or ordered-key authority.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-INT-CANON: Integer zero is 03 01 00, native mathematical zero; 03 02 00 00 must refuse strict input even if permissive constructor maps both to zero. Record independent fixture bytes, exact consumed extent and absence of retained value on alternate encoding. Canonical evidence cannot be repurposed as ordered key proof for all numeric/scalar tags or as durable provenance.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-001

**Integer canonical sign.**

- **Input and exact expected result:** G1-V candidate CV1 exact Integer 2^128 and -2^128 have 17-byte minimal big-endian magnitude (01 then 16 zero octets), framed as 03 12 then sign 01 or 02 followed by that magnitude. Leading additional magnitude zero is noncanonical, not same accepted value.
- **Scope, failure and reviewer evidence:** Use separately constructed component bytes and exact Integer value oracle; reject sign/magnitude mismatch under scope and retain charged extent. Type identity is independent of sorting, D1C persistence or AP1 coverage.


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
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L95: literal candidate | Review context |
| Determinism | L4: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/canonical.rs | Review section |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B021F52B0B885C5EC9E4-813FFB0E44 | 12 | requirement_group |
| REQ-B021F52B0B885C5EC9E4-6D2BA34116 | 17 | requirement_group |
| TEST-B021F52B0B885C5EC9E4-A2E94225D0 | 22 | evidence_group |
| TEST-B021F52B0B885C5EC9E4-054E306228 | 61 | evidence_group |
| TEST-B021F52B0B885C5EC9E4-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Strict canonical predicate over one authorized immutable byte extent and exact admitted codec/type role; returns validated canonical evidence, not normalized replacement or ordering. Domain-specific preimages and equality authority remain outside this module.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [types.md](../../../docs/implementation/crates/types.md) · [numeric.md](../../../docs/implementation/crates/numeric.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired verification

**REQ-B021F52B0B885C5EC9E4-R148-01.** MUST validate bytes as received, using owning numeric/type semantic predicates and exact span consumption. A noncanonical but mathematically equivalent encoding has no valid strict identity or hash-input proof; explicit conversion/import is separate. Canonical typed identity includes its tag.

**TEST-B021F52B0B885C5EC9E4-R148-01 (NotRun; verifies REQ-B021F52B0B885C5EC9E4-R148-01).** Validate integer 1 = 03 02 01 01 and decimal 1 = 04 07 03 02 01 01 03 01 00, distinct typed bytes even if an authorized numeric comparison equates values. Reject alternate integer zero 03 02 00 00 and do not return canonical zero digest, bytes or partial proof.

**REQ-B021F52B0B885C5EC9E4-R148-02.** MUST preserve bytewise identity and raw UTF-8 distinctions without treating whole framed bytes as type comparator keys. Only the named wider map codec checks strictly increasing unique raw UTF-8 key bytes; G1-V scalar entry rejects map independent of well-formed shape.

**TEST-B021F52B0B885C5EC9E4-R148-02 (NotRun; verifies REQ-B021F52B0B885C5EC9E4-R148-02).** Strict Text(é) = 06 02 C3 A9 and Text(e+combining acute) = 06 03 65 CC 81 remain distinct; ordering semantics delegated to types. Qualified wider map accepts 09 0B 06 01 61 02 00 06 02 62 62 00 00 but rejects reversed pair order; same canonical map still unsupported by G1-V.

### Applicability and open decisions

No persistence, commit, authorization decision or collation implementation. Hash owner binds named domain and descriptor/scope evidence; actual hash proof and semantic import distinct. Bounds and cancellation inherit current grant.

**Open before D4:** Independent typed comparator and canonical golden corpus qualification remain required; no wider map/extension activation or new wire IDs.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For R148-02 acceptance distinguish request from delivered bytes: explicit wider-map required profile request is Unsupported before inspecting a frame; if exact G1-V scalar entry was correctly admitted and input then presents tag 09, it is InvalidValue after charged tag observation, no next byte read or canonical digest. Prior map example still separately qualified, unchanged bytes and raw comparator. This supersedes the word unsupported in the R148 scalar-frame fixture only.

Controlling design references: [decoder.contract.md](decoder.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-B021F52B0B885C5EC9E4-R158-01.** Canonical validator MUST retain the exact role-selected error distinction, never turn a prohibited frame tag into a request negotiation or digest.

**TEST-B021F52B0B885C5EC9E4-R158-01 (NotRun; verifies REQ-B021F52B0B885C5EC9E4-R158-01).** NotRun — Supply canonical wider-map golden bytes to an admitted G1-V scalar validator: InvalidValue after tag 09, no digest or length read. Request explicit unsupported wider profile with same bytes: Unsupported before tag read.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Retain existing G1-V leaf role statuses. Candidate F1 outer kind and CV1 nested tag have separate places to reject. Canonical returns a borrowed checked value occurrence/range or owned charged result only through its bound role, never a durable record.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [format_version.contract.md](format_version.contract.md).

**REQ-B021F52B0B885C5EC9E4-R161-01.** Unknown or unavailable durable profile/family MUST be refused before CV1. Within an admitted role, a prohibited CV1 tag MUST retain the leaf role’s documented invalid outcome, not trigger another profile or be relabeled successful structural frame verification.

**TEST-B021F52B0B885C5EC9E4-R161-01 (NotRun; verifies REQ-B021F52B0B885C5EC9E4-R161-01).** NotRun: Send unknown outer kind with numeric-looking payload; verify no CV1 dispatch. Separately use valid outer candidate frame with invalid nested CV1 value: invalid nested encoding, not Unsupported profile and not a durable record.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Existing canonical byte helper supplies shortest unsigned LEB128 length reader/writer, strict original span boundaries and raw UTF8 key comparison for selected metadata map profile only, not duplicate CV1 implementation. Length decoding uses stop/minimality and actual enclosing remaining extent; no skipping extended unknown tags. Encoding map writer uses same shortest length procedure. All comparisons checked and metered before read. Existing G1-V admission rules and bytes remain intact.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

**REQ-B021F52B0B885C5EC9E4-R196-01.** Canonical helper MUST preserve CV1 shortest lengths and raw-key ordering in selected borrowed map path.

**TEST-B021F52B0B885C5EC9E4-R196-01 (NotRun; verifies REQ-B021F52B0B885C5EC9E4-R196-01).** HC0-03: key order is raw UTF8 not encoded length; nonminimal 81 00 rejected; exact complete fixture bytes unchanged.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev224 — shared durable owner handoff

**REQ-B021F52B0B885C5EC9E4-R224-01.** D1C borrowed structural CV1 envelope verifier reuses the exact canonical unsigned LEB frame grammar. Explicit expected tag, exact complete extent, Text validation delegated to Types and Bytes literal. Numeric/Row/Map body semantics remain independently owner-validated; structural tag9 does not certify a canonical map. Text/Bytes encode single complete charged canonical atom via the same header writer and cancellation, no duplicate WAL codec.

**TEST-B021F52B0B885C5EC9E4-R224-01 (NotRun in design; verifies REQ-B021F52B0B885C5EC9E4-R224-01).** Golden 127/128 frame lengths, text exact UTF8, overlong length, trailing/wrong tag, malformed Text, unsupported encoder tag, cancellation and exact charge settlement. Actual independent local verification in separate register. No production storage qualification.


## Rev226 — canonical durable create bytes

**REQ-B021F52B0B885C5EC9E4-R226-01.** Exact selected mode3 creation descriptor and D1C.1 frozen request are encoded from independently validated owner projections. Use full minimal canonical unsigned CV1 Integer for explicitly bounded u64 slots only, distinct zero-length Boolean and Null, and complete nested Sequence extent with no coercion. The selected create shape fixes FieldID 1..n in declaration order as big-endian opaque bytes, requires a nonnullable admitted primary with exact type and unique exact UTF8 names, or a KV admitted key/value pair. Enclosing descriptor is five slots, with logical ObjectID in the separate catalog key; the request encloses its reserved target1 Put, complete encoded proposed ObjectID as nested Bytes key, absent old version, value kind1 and exact descriptor Bytes. The prior epoch successor and StoreID-derived tenant match; complete nested verification precedes request construction, no fabricated digest, reservation or logical root authority. No arbitrary row/map or schema-evolution grammar. All work/length/copy allocations are checked under the original grant with cancellation and release on failure.

**TEST-B021F52B0B885C5EC9E4-R226-01 (NotRun in design; verifies REQ-B021F52B0B885C5EC9E4-R226-01).** Reproduce Doc67 ID1-B and ID1-C bytes and domain digest ID1-D exactly; reject malformed nested field, wrong epoch or scope, target1 as user object, nonminimal unsigned integer, negative/zero-padding, nullable primary, zero/gapped/reordered fields, wrong key code, truncation and cancellation. Verify full original grant settlement. Actual selected local evidence in separate register. No production qualification.


## Rev227 — exact borrowed durable descriptor and typed record verification

**REQ-B021F52B0B885C5EC9E4-R227-01.** Selected mode3 descriptor bytes decode to inert immutable borrowed name, resulting epoch and exact selected shape through the same verifier, with private field cursor conserving its position on refusal. Each field is checked for exact ID, type code and nullability; no Catalog adoption or live descriptor. Exact typed key and KV value or complete relation row verification uses the original selected descriptor, existing Types dictionary and shared canonical scalar decoder; primary field complete bytes must match separate key and no missing/surplus fields, null coercion, signed-number normalization, or cross-domain alias. Charge exact work, nested depth of scalar and enclosing row, and explicitly release materialized validation-only values before returning no logical value. Original D1C.1 one-create request decoder requires exact five-slot document and one seven-slot reserved-target mutation only, correct StoreID-derived tenant, requested epoch, proposed ObjectID, absent old version, exact descriptor and no surplus. Digest hashes the original verified full preimage through existing Request domain; no new epoch, receipt, grant, or fresh request reconstruction. Wider row-write request grammar and provider authority remain separately held.

**TEST-B021F52B0B885C5EC9E4-R227-01 (NotRun in design; verifies REQ-B021F52B0B885C5EC9E4-R227-01).** Reproduce Doc67 ID1-C projection and existing digest D; complete original re-encode C, every truncated prefix, extra byte, foreign scope and tamper refusal; valid changed bytes generate different digest. Decode exact primary ordered fields and cursor cancellation; exact arbitrary precision >2^53 key, mismatch, noncanonical Integer, wrong key/field type, null/missing/surplus row, short nesting grant, UTF8 and non-reduced Rational controls. Validate resource return to zero. Actual scoped local evidence in separate register. No production qualification.


## Rev228 — exact row-only durable request codec

**REQ-B021F52B0B885C5EC9E4-R228-01.** Implement one nonempty row-only D1C.1 request over exact owner supplied immutable mode3 descriptor projections, with explicit logical StoreID-derived tenant and expected catalog epoch. Each mutation has the exact seven CV1 slots per Doc72: user ObjectID Bytes (reserved target1/zero excluded), minimal Integer Put/Delete kind, Bytes(complete canonical typed key), Boolean old-present and positive Integer old-position or absent Null, Integer value kind, Bytes(complete canonical typed physical value; empty for Delete). Delete requires positive old version; Put permits absent or positive. A supplied coordinate is not visibility/freshness evidence; actual Transaction/MVCC must independently validate. Require exactly one matching descriptor for each used object and its creation epoch no later than the expected cut; Catalog and security separately own binding, authorization and complete inventory. Reuse exact key/row/KV validator; raw ObjectID then complete CV1 key-byte strict order, reject duplicate/reordered or empty/mixed catalog batch; no implicit order/coalescing, no implicit retry or dynamic schema. Preflight full aggregate input key/value bytes, exact checked output and work under original grant, cancellation and exact cleanup. The original checked borrowed decoder returns inert candidate mutations, preserving cursor on failed read; existing Request domain hashes exact original preimage. It does not issue receipts, persist effects, authorize any storage/profile or prove frontier continuity.

**TEST-B021F52B0B885C5EC9E4-R228-01 (NotRun in design; verifies REQ-B021F52B0B885C5EC9E4-R228-01).** Reproduce Doc74 historical V8/V9 request and digest byte-for-byte using equivalent mode3 ID1-B descriptor shape (do not import old mode2 field IDs). Reject truncated/extra/foreign scope, mixed/catalog reserved target, missing/duplicated/wrong epoch descriptor, empty/reordered/duplicate batch, wrong key/value domain, missing/zero Delete coordinate, independently re-encoded duplicate/out-of-order frames. Exact u64 max coordinate, 300-byte key distinction after 200, aggregate input/work/output exhaustion and cancellation; exact resource settlement. Actual scoped local evidence in separate register. No production qualification.


## Rev229 — selected typed durable value bridge

**REQ-B021F52B0B885C5EC9E4-R229-01.** Selected D1C typed Value to exact canonical key, KV scalar and complete relation row bridge must use the same existing scalar writer and strict scalar decoder. The caller supplies independently checked immutable descriptor projection and typed field IDs. Check exact same ledger backing, declared domain, non-null key/KV role, explicit nullable fields, exact field creation order and ID count, depth, measured output and exact canonical primary key frame equality. No missing/default/coercion, no numerical conversion or source normalization. Preserve cancellation and checked private key/row disposal on refusal. Decoding original typed data creates privately charged ordered scalar fields under exact admitted grant; check complete row, key equality and type, release each nested value and outer vector on refusal. Moving those values into Model/Catalog/Transaction requires separate current authorization, pin/cut and actor/lifetime custody; codec grants no logical row or result authority. Existing validate-only path shares exact selector/walker and releases decoded values.

**TEST-B021F52B0B885C5EC9E4-R229-01 (NotRun in design; verifies REQ-B021F52B0B885C5EC9E4-R229-01).** Actual typed Doc74 V5/V6 from assigned mode3 ID1-B equivalent field shape, exact wide integer and decimal roundtrip, explicit null, all strict row prefixes, wrong primary/order/ID/type/missing, foreign backing, late short-output after private key and decode partial-row depth refusal with exact settlement. Exact >machine-width signed integer, reduced Rational, UTF8 exact Text, opaque Bytes, Boolean and noncanonical wire refusal. Actual scoped local evidence in separate register. No production qualification.


## R230 selected typed receive and retained settlement

Selected multi-row D1C.1 receive and typed projection MUST preserve descriptor creation order even when the primary field is last. Distinct complete canonical key bytes and ObjectID form the physical mutation tuple; the same tuple MUST NOT occur twice even with differing kind or old coordinate. A late row mismatch, truncation, malformed numeric child or cancellation MUST NOT publish a partial typed row or batch; retained nested owners and their outer vector settle independently. This does not grant current descriptor identity, authorization, mutation, or retry authority.

Acceptance: exercise two concurrently retained relation rows having a Decimal preceding a Text primary, re-encode each to exact independent byte fixtures, refuse a Put/Delete duplicate tuple and malformed late batch whose lengths remain correct, and verify the isolated grant equals ledger-held quantities immediately after a late row refusal before releasing the grant. Numeric materialization polls cancellation inside limb receive; exact subsequent scalar and row checks still gate the result.

REQ-B021F52B0B885C5EC9E4-R230-01 / TEST-B021F52B0B885C5EC9E4-R230-01 — runtime observation remains separate from this contract.


## R231 selected historical point identity and aggregate admission

Direct D1C point record validation and owning relation row decode MUST check cancellation and the checked sum of actual complete key and row/value input extents before frame/body inspection or any materialization; individual maxima MUST NOT substitute for the single admitted aggregate. The standalone typed key/KV-value decode remains independently scoped; caller Model/Transaction must establish exact authorized descriptor, selected historic record and combined extent when transferring both separately. Refusal settles retained scratch and never asserts point presence or old-cut coverage.

The same canonical key bridge preserves exact Integer, Text and Bytes domain identity and byte re-encoding; neither canonical frame length prefixes nor signed magnitude octets supply semantic order. Types/Numeric own mathematical Integer order and raw-UTF8/Bytes lexicographic order. No new comparator, ordering authority or duplicate codec is created here. Unknown/null key domain, alternate numeric encoding, malformed framing, foreign retained backing or cancellation refuses. No public historical read or scan authority arises from validated packets.

Acceptance: independent canonical keys for −2^64, −1, 0, 1, 2^64 round-trip and preserve Numeric order, which disagrees with wire order. Exact Text and Bytes “aa”/“z” exhibit the inverse frame-prefix order while typed payloads preserve logical order. Verify foreign, null and wrong domain, nonminimal integer, length and trailing frame refusals. A 130-byte Text primary and complete row must refuse one less than aggregate original input before grant consumption and admit the exact extent; one work unit below the measured complete receive must refuse without lingering nested output. Current cut/lineage/policy and complete scan ordering are separately evidenced by their owners.

REQ-B021F52B0B885C5EC9E4-R231-01 / TEST-B021F52B0B885C5EC9E4-R231-01 — runtime observation remains separate from this contract.


## R235 actual selected local owner integration

The existing bounded frame parser admits a separate narrow Hello role (tags 03,06,08,09 only and exact expected tags independently supplied) under approved structural selector; no general CV1 graph or semantic normalization. Reuse shortest length and exact enclosing extent with per-octet and full original span proof. A pure prechecked frame length helper is used only after immutable complete aggregate writer sizing proof; no new unchecked raw-buffer constructor. Existing generic scalar/row/D1C code remains separately cfg-excluded and prior fixtures retain behavior.

REQ-B021F52B0B885C5EC9E4-R235-01 / TEST-B021F52B0B885C5EC9E4-R235-01 — runtime observation remains separate from this contract.
