---
document_id: "SDB-DOC-3C7AD5F850272ECDE75E"
title: "D1C catalog descriptor bytes and restoration"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/71-d1c-catalog-records"
contract_level: 3
design_path: "docs/implementation/71-d1c-catalog-records.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3C7AD5F850272ECDE75E-R149-01","REQ-3C7AD5F850272ECDE75E-R149-02","REQ-3C7AD5F850272ECDE75E-R159-01","REQ-3C7AD5F850272ECDE75E-R160-01"]
test_ids: ["TEST-3C7AD5F850272ECDE75E-R149-01","TEST-3C7AD5F850272ECDE75E-R149-02","TEST-3C7AD5F850272ECDE75E-R159-01","TEST-3C7AD5F850272ECDE75E-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "3611f1ac01a21613894198785963bc0d2989d6584b0ec7e20b65076848ee722e"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "40df8be170462d1840fafedfca4e69117296e3a8897b21e10b1ac3b28830f247"
paired_requirement_tests: [{"requirement":"REQ-3C7AD5F850272ECDE75E-R149-01","test":"TEST-3C7AD5F850272ECDE75E-R149-01","status":"NotRun"},{"requirement":"REQ-3C7AD5F850272ECDE75E-R149-02","test":"TEST-3C7AD5F850272ECDE75E-R149-02","status":"NotRun"},{"requirement":"REQ-3C7AD5F850272ECDE75E-R159-01","test":"TEST-3C7AD5F850272ECDE75E-R159-01","status":"NotRun"},{"requirement":"REQ-3C7AD5F850272ECDE75E-R160-01","test":"TEST-3C7AD5F850272ECDE75E-R160-01","status":"NotRun"}]
---

# D1C catalog descriptor bytes and restoration

**Revision 065:** Apply [descriptor/receipt reconciliation](407-r065-d1c-catalog-receipt-reconciliation.md) before accepting a checkpoint as a replay base.

**Revision 051:** [Scoped design refinement](345-r051-foundation-bindings.md); applies only to the named first profiles.

**Scope:** only [D1C mode 2](70-d1c-typed-embedded-profile.md). The catalog is authoritative; a secondary lookup or a user key cannot introduce metadata. F1, CV1 and [D1 transaction payloads](65-wal-payload-and-chain-encoding.md) retain their physical framing. The write coordinator publishes catalog and data as a single logical state.

## Logical namespace and representation

The fixed namespace is `main`; its identity for this profile is the pair (TenantID, exact UTF-8 name). Object and field names use exact UTF-8 with no folding or normalization at the typed API. Empty strings or U+0000 reject; policy can impose checked resource bounds, not silent shortening. Object names are unique within main across both kinds; field names are unique within one object. IDs are 16-byte nonzero opaque values, never reused within their type/scope; field ID uniqueness is within the named object. UUID text is neither an ID nor interchangeable with its byte representation.

Reserve the 16-byte logical target `00000000000000000000000000000001` for the catalog, never a user object ID. A catalog WAL mutation uses this target and Put, the encoded descriptor’s object ID as a complete CV1 Bytes key (tag 07, payload 16 octets), old version absent, inline CV1 value kind 1. The batch uses the admitted tenant binding; catalog state belongs to that tenant. For checkpoint record class 2, segment Scoped ObjectID is the same reserved target; the descriptor key and value bytes are identical to WAL, and record version position is its original commit position. Any class/target disagreement fails required semantic validation. Unknown internal records never become user rows.

Descriptor is one CV1 sequence with five entries in exact order:

| Slot | CV1 type | Value constraints |
|---|---|---|
| 0 | Integer | descriptor version 1 only |
| 1 | Integer | resulting catalog epoch, checked positive u64 |
| 2 | Integer | object kind: 1 relation, 2 KV |
| 3 | Text | exact object name; namespace implicit main |
| 4 | Sequence | kind-specific body below |

For a **relation**, body is a 2-element sequence: primary field ID as Bytes(16), then ordered sequence of field descriptors. Each field descriptor is a 4-element sequence: Bytes(16) ID, Text name, Integer type code from [row registry](73-d1c-rows-keys-and-reads.md), Boolean nullable (canonical CV1 false/true tags). Field order is creation order/presentation order and determines row slots; it cannot change through this profile. Exactly one primary field must resolve in the descriptor, be non-nullable and have an admitted key type. Require at least one field. For **KV**, body is a sequence of Integer key type and Integer value type; key must be admitted for keys, and values are not nullable in D1C. Integer slots are full minimal CV1 Integer frames, not little-endian u64 TLVs; only assigned slots explicitly constrained to u64 use a bounded semantic decode. No extras, duplicate IDs/names, missing fields, unsupported type codes or multi-meaning defaults.

## Commit rules

A Create operation uses expected current catalog epoch. While holding the writer, check scope, unique ID/name and schema validity; stage the catalog mutation entirely before requesting a terminal marker. Encode descriptor with prior epoch + 1 using checked arithmetic. TxBegin records **prior** epoch; a verified commit installs exactly one successor. Data-only transactions retain epoch; their TxBegin epoch must equal current replay epoch. No policy epoch change in D1C. A rejected create leaves no descriptor, no epoch gap and no consumed name. No hidden bootstrap transaction; empty genesis has epoch and data position 0. Creation positions may be nonconsecutive (other committed data writes may intervene).

## Recovery and checkpoint

Read required catalog records before exposing data. For each descriptor require class/target, tenant, ID and name match, and a nonzero creation position not beyond manifest position. Catalog descriptors are immutable in this mode: versions per catalog key must be unique and there is exactly one live descriptor per positive epoch. Sort descriptors by decoded epoch in memory within budget for verification; verify contiguous 1..manifest catalog epoch, with strictly increasing creation positions. Order on disk remains the [segment contract](66-manifest-and-checkpoint-payloads.md); verification order does not redefine physical sorting. A clean checkpoint with no descriptors must have epoch 0. Verify all live rows reference a descriptor created *strictly before* their commit position. Validate catalog and rows jointly before the checkpoint becomes a trusted replay base. Replaying qualified post-checkpoint commits applies the same schema and epoch checks at each verified terminal decision. If a required descriptor is malformed, unsupported, mismatched or missing, refuse ordinary readiness. Do not re-create it from rows, accept stale epoch, or use a shadow catalog.

Owner seams: [catalog object](../../crates/samueldb-catalog/src/object.contract.md), [catalog validation](../../crates/samueldb-catalog/src/validation.contract.md), [catalog transaction](../../crates/samueldb-catalog/src/transaction.contract.md), [checkpoint](../../crates/samueldb-checkpoint/src/checkpoint.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L35: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L27: Commit rules | Review section |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: Logical namespace and representation | Review section |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L29: literal candidate | Review context |
| Scalability | L25: literal candidate | Review context |
| Determinism | L25: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L31: Recovery and checkpoint | Review section |
| Serialization | L9: Logical namespace and representation | Review section |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L29: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

D1C mode 2 descriptor logical/physical integration contract consumes validated Schema proposal and current Catalog identity/epoch, accepted only by transaction and recovery owner. Independent checkpoint validator reads exact descriptor records and coherent row evidence. G1-V inherits explicitly named logical rules only.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](02-core-api-identities.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [object.contract.md](../../crates/samueldb-catalog/src/object.contract.md) · [validation.contract.md](../../crates/samueldb-catalog/src/validation.contract.md) · [constraint.contract.md](../../crates/samueldb-schema/src/constraint.contract.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](407-r065-d1c-catalog-receipt-reconciliation.md).

### Normative behaviour and paired verification

**REQ-3C7AD5F850272ECDE75E-R149-01.** MUST validate immutable descriptor shape before staging: exact name valid UTF-8, nonempty/no NUL, IDs nonzero 16-octet in their declared scope, object name uniqueness across relation/KV, field ID/name uniqueness, primary field exact nonnullable admitted key, preserved order. Catalog reserved logical target cannot be user ObjectID.

**TEST-3C7AD5F850272ECDE75E-R149-01 (NotRun; verifies REQ-3C7AD5F850272ECDE75E-R149-01).** Use object name composed é and decomposed e+acute separately: valid different UTF-8, no normalization, unique object IDs. Try duplicate exact name across kinds, zero FieldID, repeated FieldID and nullable primary; each refusal leaves epoch/frontier unchanged. Attempt reserved catalog ID as user object; refuse under D1C, no user row.

**REQ-3C7AD5F850272ECDE75E-R149-02.** MUST validate actual qualified D1C checkpoint/replay with exactly one live descriptor per positive epoch 1..E, strictly increasing creation positions not beyond manifest frontier, all live rows reference descriptors created strictly before row position. Data-only commits retain catalog epoch; storage ordering is not epoch authority.

**TEST-3C7AD5F850272ECDE75E-R149-02 (NotRun; verifies REQ-3C7AD5F850272ECDE75E-R149-02).** Manifest frontier 5, E=2, descriptors created at positions 1 and 4, row for first at 2 and second at 5: logical check passes given all other proofs. Mutate second to epoch 3, create position 5 paired with row at 5, or missing required descriptor: refuse ordinary readiness; do not infer descriptor from row and do not fall back to stale epoch.

### Applicability and open decisions

Only D1C profile physical records are governed here; Schema/Types own validity and codec framing, transaction decides terminal publication, recovery qualifies coherent checkpoint. No unsupported G1-V durable record implied.

**Open before D4:** Real bytes, cryptographic/provider barrier evidence, actual restore and crash tests remain separate NotRun; no format revisions allocated.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### G1-V logical identity applicability (not D1C physical record adoption)

The approved volatile G1-V profile reuses this contract's logical identity domains: user ObjectID is opaque nonzero 16 octets excluding the catalog-reserved logical target ...01; FieldID is opaque nonzero 16 octets unique in its typed parent ObjectID scope. G1-V catalog issuance is defined solely by the owner-local object_id and object contracts: deterministic checked monotone 128-bit values for the instance-owned object allocator and creation-order per-object FieldIDs, canonical 16-byte big-endian allocation representation, non-reuse even for unpublished provisional IDs, explicit exhaustion without wrap. The reserve is ObjectID-specific; field payload ...01 is valid. Admission remains an opaque live in-process wrapper with role/scope/cut checks; identity bytes are not issued public authority. This shared logical subset does not adopt D1C WAL, checkpoint/manifest record representation, durable allocation/replay, class tags, policy-byte rules or any storage startup. D1C existing logical assigned-ID and durable recovery/encoding obligations remain exactly as specified in this document. G1-V allocator counters are not durable or catalog epoch/frontier counters.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [object_id.contract.md](../../crates/samueldb-catalog/src/object_id.contract.md) · [object.contract.md](../../crates/samueldb-catalog/src/object.contract.md) · [field.contract.md](../../crates/samueldb-schema/src/field.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Scope: synthetic G2-D1C mode 2 only. Preserve all G1-V semantics and the assigned on-disk encoding. This design adds no authority, source dependency, format ID or runtime evidence.

Controlling design references: [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md).

**REQ-3C7AD5F850272ECDE75E-R159-01.** MUST accept only assigned one-create descriptor framing, with slot count, CV1 carrier and declared ID role checked before epoch admission. Catalog reserved ObjectID is invalid for user allocation but the same bytes are valid for a FieldID under its proper parent. Restore may validate existing assigned durable IDs but must not reconstruct or derive new allocation authority from descriptor order, G1-V counters, or successful receipt lookup.

**TEST-3C7AD5F850272ECDE75E-R159-01 (NotRun; verifies REQ-3C7AD5F850272ECDE75E-R159-01).** NotRun: at manifest E=2/F=5, qualified descriptors at 1 and 4 and rows at 2 and 5 are coherent. Replace descriptor key with Text of equal visible contents, reuse the reserved ObjectID as user key, or move descriptor creation to its row position: reject ordinary readiness. An otherwise valid nonzero FieldID ending in 01 must not be rejected solely because of the ObjectID reservation.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md).

**REQ-3C7AD5F850272ECDE75E-R160-01.** MUST require mode 3 committed Create to match the original reservation’s scoped key, TxID, frozen digest and ObjectID, and verify exact allocation coverage independently of descriptor epoch sequence. A recovered reservation without a descriptor is valid only under complete allocation proof; no catalog reconstruction from rows or max(live IDs).

**TEST-3C7AD5F850272ECDE75E-R160-01 (NotRun; verifies REQ-3C7AD5F850272ECDE75E-R160-01).** NotRun: A complete ledger contains ...02 reserve-only, ...03 aborted, ...04 committed with one descriptor. Verify H=4, epoch 1; remove the evidence for ...03 and refuse ordinary readiness even if all live rows are readable structurally.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
