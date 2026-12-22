---
document_id: "SDB-DOC-A97113AE618657084190"
title: "Implementation contract: samueldb-encoding"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "encoding"
contract_level: 2
design_path: "docs/implementation/crates/encoding.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["types","numeric","resource","platform","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-A97113AE618657084190-R148-01","REQ-A97113AE618657084190-R148-02","REQ-A97113AE618657084190-R196-01","REQ-A97113AE618657084190-R196-02","REQ-A97113AE618657084190-R196-03","REQ-A97113AE618657084190-R197-01"]
test_ids: ["TEST-A97113AE618657084190-EFF5EF978D","TEST-A97113AE618657084190-R148-01","TEST-A97113AE618657084190-R148-02","TEST-A97113AE618657084190-R196-01","TEST-A97113AE618657084190-R196-02","TEST-A97113AE618657084190-R196-03","TEST-A97113AE618657084190-R197-01"]
referenced_requirement_ids: ["F08","F10","F56"]
prior_document_sha256: "473783162d2e70ae18b8e9c76489cded011cefd66c65045c7614372e14a82224"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "78741571e6e2186a29aebd7f93d21a20deffec2d245de3cc60a3860a834fe3b3"
paired_requirement_tests: [{"requirement":"REQ-A97113AE618657084190-R148-01","test":"TEST-A97113AE618657084190-R148-01","status":"NotRun"},{"requirement":"REQ-A97113AE618657084190-R148-02","test":"TEST-A97113AE618657084190-R148-02","status":"NotRun"},{"requirement":"REQ-A97113AE618657084190-R196-01","test":"TEST-A97113AE618657084190-R196-01","status":"NotRun"},{"requirement":"REQ-A97113AE618657084190-R196-02","test":"TEST-A97113AE618657084190-R196-02","status":"NotRun"},{"requirement":"REQ-A97113AE618657084190-R196-03","test":"TEST-A97113AE618657084190-R196-03","status":"NotRun"},{"requirement":"REQ-A97113AE618657084190-R197-01","test":"TEST-A97113AE618657084190-R197-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate scoped private exact field mapping; owner approval pending","remaining_gate":"Owner approval precise local mapping design; actual graph/runtime NotRun."}
r197_review: {"disposition":"Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun","remaining_gate":"P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed."}
---

# Implementation contract: samueldb-encoding

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** CvFrame,PhysicalFrame,FormatVersion,Encoder,Decoder.
**Behavior:** Own CV1 tagged bytes and F1 framing; reject invalid/unknown required forms; storage defines object payload semantics.
**Allowed direct internal dependencies:** [types](types.md), [numeric](numeric.md), [resource](resource.md), [platform](platform.md), [error](error.md).
**Feature work:** [F08](../FEATURE-REGISTER.md#f08), [F10](../FEATURE-REGISTER.md#f10), [F56](../FEATURE-REGISTER.md#f56).
**Authority contracts:** [03-native-storage-protocol](../03-native-storage-protocol.md), [05-numeric-algorithms](../05-numeric-algorithms.md).

## Acceptance and failure handling
Canonical vectors match exact bytes. Verify length/header CRC before parsing bounded payload; no struct memory dumps.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-encoding/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-encoding/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-encoding/src/encoder.rs` | **encoder:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-encoding/src/decoder.rs` | **decoder:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-encoding/src/canonical.rs` | **canonical:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-encoding/src/format_version.rs` | **format version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-encoding/src/type_encoding.rs` | **type encoding:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | **numeric encoding:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-encoding/src/composite_encoding.rs` | **composite encoding:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-encoding/src/checksum.rs` | **checksum:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-encoding/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-encoding/src/compatibility.rs` | **compatibility:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L13: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
| Serialization | L1: Implementation contract: samueldb-encoding | Review section |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-A97113AE618657084190-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Encoding crate owns CV1 canonical tagged byte framing, exact parse/emit and F1 structural format/version/integrity checks only. Types/numeric own meaning/canonical arithmetic, resources own admission/holds, caller supplies auth/descriptor/provenance; storage/security/transaction own persisted payload, protection and commit.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../87-g1v-resources-errors-and-cv1.md) · [23-durable-file-envelope-draft.md](../../design/23-durable-file-envelope-draft.md) · [63-g2-durable-format-profile.md](../63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](../70-d1c-typed-embedded-profile.md) · [168-p1r1-protected-object-format.md](../168-p1r1-protected-object-format.md) · [20-format-and-wire-registries.md](../20-format-and-wire-registries.md) · [372-r055-data-interchange-contract.md](../372-r055-data-interchange-contract.md) · [types.md](types.md) · [numeric.md](numeric.md) · [resource.md](resource.md) · [error.md](error.md) · [Cargo.toml.contract.md](../../../crates/samueldb-encoding/Cargo.toml.contract.md).

### Normative behaviour and paired verification

**REQ-A97113AE618657084190-R148-01.** MUST keep distinct typed CV1 scalar and descriptor-bound row G1-V routes, validated canonical identity and independently qualified wider composite/extension/stream routes. Enforce scope before protected body, checked shortest length and precise nested consumption/semantic validation under current grant; no implicit cast or partial output.

**TEST-A97113AE618657084190-R148-01 (NotRun; verifies REQ-A97113AE618657084190-R148-01).** Independent matrix G1-V Null, Bool, integer -256, normalized Decimal 12.30, Rational 1/3, UTF-8 Text, Bytes, bound row [true,null] valid. Alternate integer zero, reducible fraction, trailing bytes, stale descriptor and arbitrary map refuse at respective boundary, no unauthorized prefix or allocations. Validate exact reference corpus independent of codec implementation.

**REQ-A97113AE618657084190-R148-02.** MUST isolate F1 structural evidence and approved version/role admission from typed value, auth or durable evidence. A valid CRC does not establish scope, receipt or protection. Eligible graph is only types/numeric/resource/platform/error, no cross-owner import or implicit weaker profile.

**TEST-A97113AE618657084190-R148-02 (NotRun; verifies REQ-A97113AE618657084190-R148-02).** Separate synthetic G2 case exact stored CRC then corrupted payload with retained checksum and unsupported required flag with recomputed checksum: both refuse appropriate proof. Separate protected auth fixture recomputes CRC after tag mutation: no plaintext/commit. Inspect actual target graph and compile minimal/eligible closure once source exists with no runtime effects from façade import.

### Applicability and open decisions

No direct storage or protocol lifecycle, semantic comparator, catalog lookup, migration or cryptographic custody. All F1/D1C/STREAM1/wider CV1/P1R1 are separately admitted candidates; G1-V has no durable or network claim.

**Open before D4:** Actual Rust interfaces, pinned dependency classes, independent corpus, safe allocator/host and protected-format evidence remain open; no format IDs or D4 certified.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 196 — Candidate design closure

Encoding cv1-hello-map0-reference (default off) has exactly seven selected source roles lib, canonical, decoder, encoder, composite_encoding, numeric_encoding, validation over inherited resource/g1-v and error/g1-v defaults off. All other Encoding paths, checksum, interchange, broad g1-v row/scalar feature, Types, Numeric, Platform and all external/dev/build dependencies are excluded; metadata unsigned Integer conversion remains Encoding CV1 byte validation plus Protocol-bound type range, not general numeric semantics.
Scope is a bounded borrowed metadata map/sequence helper for typed W1-HELLO-CODEC0. Encoding defines bytes and shortest frame/LEB128/UTF-8/Integer structural validity; Protocol owns literal field names, semantic ranges, list disjointness and negotiation. No broader CV1 generic maps or product scalar/row activation.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [22-canonical-value-profile-draft.md](../../design/22-canonical-value-profile-draft.md) · [encoding.md](encoding.md) · [Cargo.toml.contract.md](../../../crates/samueldb-encoding/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-encoding/src/lib.contract.md) · [decoder.contract.md](../../../crates/samueldb-encoding/src/decoder.contract.md) · [encoder.contract.md](../../../crates/samueldb-encoding/src/encoder.contract.md) · [composite_encoding.contract.md](../../../crates/samueldb-encoding/src/composite_encoding.contract.md) · [validation.contract.md](../../../crates/samueldb-encoding/src/validation.contract.md) · [canonical.contract.md](../../../crates/samueldb-encoding/src/canonical.contract.md) · [numeric_encoding.contract.md](../../../crates/samueldb-encoding/src/numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../20-format-and-wire-registries.md).

**REQ-A97113AE618657084190-R196-01.** Encoding MUST retain sole CV1 byte ownership while exposing only selected bounded metadata map helper.

**TEST-A97113AE618657084190-R196-01 (NotRun; verifies REQ-A97113AE618657084190-R196-01).** HC0-05 G1-V scalar rejects tag09 as before, selected helper admits exact Hello shape without general map/extension.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

AP1-S1 calls only separately proposed narrow stored-byte digest subcell; exact raw domain no prefix, private immutable extent and qualified finalization, no production parser or new type registry effect. Existing D1C digest and U1-F independent app graph do not authorize this edge; W1/interchange scopes remain separate and no combined activation or public AP1 rollout follows from proposed identity.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-encoding/Cargo.toml.contract.md) · [checksum.contract.md](../../../crates/samueldb-encoding/src/checksum.contract.md) · [25-independent-archive-reader.md](../25-independent-archive-reader.md).

**REQ-A97113AE618657084190-R196-02.** Encoding authority MUST keep each digest input domain and exact compiled selector independently reviewed.

**TEST-A97113AE618657084190-R196-02 (NotRun; verifies REQ-A97113AE618657084190-R196-02).** AS-DG4: a verified D1C or U1-F artifact alone does not qualify AP1-S1 stored-byte context, actual selected evidence NotRun.

**Design handoff disposition:** Separate AP1-S1 digest subcell proposal; no combined selector.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Independent CV1-MAP-LOCAL1 owner scope. CV1-MAP-LOCAL1 default-off proposed cv1-map-local1 selector, Encoding g1-v baseline ten canonical,compatibility,composite_encoding,decoder,encoder,format_version,lib,numeric_encoding,type_encoding,validation plus interchange only; checksum/W1 selectors excluded. Exact normal Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource; inherited existing G1-V Types9,Numeric13,Core11,Registry7,Resource8,Error7,Platform6; Encoding11+61 inherited=72 exact roles. Existing native x86_64-unknown-linux-gnu edition2021 lib, all dependencies g1-v defaults off, no new edge/dev/build/proc-macro/external target. Positive private exact logical field mapping, original and target each admitted existing CV1 scalar carrier same edition, no generic format or external destination/import/companion. Independently admitted source/target complete field inventories with exact stable FieldID, scalar descriptor/edition, nullable/optional, comparator, required metadata including presentation scale and original ordinal. Plan validates complete duplicate-free bijection of fields with exact semantic type/metadata support, scope and descriptor identities, explicit target projection order maps same stable IDs and retains original ordinals. No inferred mapping by display or value equality. Input separately enumerated each source FieldID exactly once with private Absent or Present(canonical complete CV1 scalar frame)—Absent allowed only optional, stays explicit absence metadata (not serialized Null); Null frame only nullable. Decode complete canonical scalar frame via existing strict decoder, verify exact type and metadata, re-encode using owner encoder and compare original exact bytes under same declared canonical type; type/identity and required metadata separately verified, not just byte or numeric agreement. Stage full target-ordered typed transfer list with field IDs, original ordinal, exact byte frame and presence; if any mapping, metadata, extent or exact scalar type unavailable refuse entire stage. Optional unknown companion/lossy formats not admitted; no target row/DDL or public envelope format. Original RequestGrant, measured charged scratch/output, complete enumeration and current scope/stop recheck before whole private output; never connector/writer, original input unchanged. Actual graph/source/runtime NotRun.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [interchange.contract.md](../../../crates/samueldb-encoding/src/interchange.contract.md) · [22-lossless-interchange.md](../22-lossless-interchange.md).

**REQ-A97113AE618657084190-R196-03.** Encoding owner MUST preserve exact private mapping scope independent of W1/AP1 and no live destination authority.

**TEST-A97113AE618657084190-R196-03 (NotRun; verifies REQ-A97113AE618657084190-R196-03).** CMO01 complete bijection and unsupported target metadata refusal, all source IDs retained. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped private exact field mapping; owner approval pending.

**Remaining gate:** Owner approval precise local mapping design; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

P1R1-FRAME0 uses separate proposed p1r1-frame-digest0 structural subcell: existing CRC32C exact header/frame preimages and SHA raw original100 header including CRC. No production ciphertext verification, AEAD provider or payload authority, no combined activation or transfer from D1C/AP1-S1/U1-F/W1.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-encoding/Cargo.toml.contract.md) · [checksum.contract.md](../../../crates/samueldb-encoding/src/checksum.contract.md) · [168-p1r1-protected-object-format.md](../168-p1r1-protected-object-format.md).

**REQ-A97113AE618657084190-R197-01.** Encoding owner MUST preserve separate P1R1 header checksum/digest domain from existing profile roles.

**TEST-A97113AE618657084190-R197-01 (NotRun; verifies REQ-A97113AE618657084190-R197-01).** PF-197-EO: matching prior artifact identity alone does not qualify this proposed exact graph or P1R1 authentication. NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
