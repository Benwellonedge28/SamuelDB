---
document_id: "SDB-DOC-DF6B30A31DFFB5EDEFAC"
title: "D1C row, KV, key and scan contracts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/73-d1c-rows-keys-and-reads"
contract_level: 3
design_path: "docs/implementation/73-d1c-rows-keys-and-reads.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DF6B30A31DFFB5EDEFAC-R159-01","REQ-DF6B30A31DFFB5EDEFAC-R160-01"]
test_ids: ["TEST-DF6B30A31DFFB5EDEFAC-R159-01","TEST-DF6B30A31DFFB5EDEFAC-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "268c97026c07d8d98fab2a22f939382b390e6801267ef3bb820ee071af0ed5f0"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7ff6c4381877e6bef61f60760a15458b98055fd5d82945d18865d97fa3abb52"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-DF6B30A31DFFB5EDEFAC-R159-01","test":"TEST-DF6B30A31DFFB5EDEFAC-R159-01","status":"NotRun"},{"requirement":"REQ-DF6B30A31DFFB5EDEFAC-R160-01","test":"TEST-DF6B30A31DFFB5EDEFAC-R160-01","status":"NotRun"}]
---

# D1C row, KV, key and scan contracts

**Revision 051:** [Scoped design refinement](345-r051-foundation-bindings.md); applies only to the named first profiles.

**Scope:** initial typed embedded profile. Implement with existing companions for [value validation](../../crates/samueldb-encoding/src/validation.contract.md), [MVCC visibility](../../crates/samueldb-mvcc/src/visibility.contract.md) and the [database handle](../../crates/samueldb-core/src/database.contract.md).

| Code | Declared type | Admitted as key? | Validation and order |
|---:|---|---|---|
| 1 | BigInteger (CV1 03) | Yes | Normalized exact integer; signed numerical comparison. |
| 2 | BigDecimal (CV1 04) | No | Exact normalized CV1 coefficient/exponent; no rounding, no implicit scale, no implicit integer promotion. |
| 3 | BigRational (CV1 05) | No | Reduced exact numerator/positive denominator under CV1; no float conversion. |
| 4 | Text (CV1 06) | Yes | Valid UTF-8; byte-lexicographic order over payload. No Unicode normalization. |
| 5 | Bytes (CV1 07) | Yes | Opaque payload, byte-lexicographic order. |
| 6 | Boolean (CV1 01 false, 02 true) | No | Only canonical zero-length boolean frames. |

CV1 Null tag 00 is an operation/field state, not an allowed key or standalone KV value. Nullable fields explicitly store Null; absent field is invalid in a full typed row. Limits on allocation, length and scan size are negotiated profile/resource constraints; no coercion, truncation or machine-word maximum for semantic integer values. Inline candidate storage bounds are representational and must be refused before publication when exceeded. A decimal presentation-scale policy is not part of this minimal descriptor; a typed value of 12.30 has exact meaning equal to 12.3, while its displayed scale is not durable in D1C.

## Stored value construction and equality

A relation row is one CV1 Sequence with exactly one typed entry per declared field in descriptor order; duplicate/missing/surplus fields cannot pass the typed binder. Its separate CV1 key must be byte-identical to the row’s primary field frame, after canonical validation. Equality is within the single declared domain; no bytes/text alias and no conversion just to force a match. A KV pair stores one complete CV1 scalar of declared value type. Use physical ValueKind 1 for either. Delete is ValueKind 0, no payload, with the exact canonical key. For a checkpoint use D1 segment record class 1 and the same logical object ID, TenantID, CV1 key/value and original version position. A checkpoint must contain each currently visible live key exactly once; no tombstones needed **in the new checkpoint** because it is complete, and only post-coverage decisions may be replayed. Do not discard older required objects/WAL while any pin depends on them. Within a D1C segment file, logical payloads are strictly ordered by record class numeric, TenantID bytes, logical ObjectID bytes, complete canonical key bytes, then commit position numeric. This order is physical only. Required manifest order does not replace a duplicate check across all referenced segment files. Duplicate visible keys in reconstructed checkpoint state or key/row mismatch fail required validation.

## Typed operations and predictable results

- `Get` binds ObjectID against the pinned catalog and validates a complete typed key. Return Found(typed value, visible committed position) or NotFound; while writing a staged row uses a distinct Staged marker with no invented commit position. Unsupported object, wrong type or denial is not a NotFound application success.
- `Put` replaces a complete record and may insert a missing key; callers requiring insert-only/cas semantics cannot assume Put provides them. `Delete` requires a currently visible key, taking the writer’s overlay into account.
- `Scan` takes optional inclusive lower/exclusive upper bounds of the key type, ascending only, and a caller-requested positive page size capped by the effective policy. Equal endpoints yield an empty range; reversed endpoints reject InvalidValue. A continuation is an opaque in-process, budget-accounted handle pinned to transaction, object, endpoints and last returned logical key; resume strictly greater than that last key. It cannot cross transactions, restart or change projection. A scan over a write overlay carries its overlay generation; successful mutation invalidates old tokens for that overlay, returning StaleCursor. Close releases the pin; a read error/cancellation requires restarting from the current transaction’s valid cursor or opening a new transaction, never treating an incomplete page as complete.
- The reference scan may collect and sort visible keys under a checked budget; if no qualified algorithm can serve the requested range, return ResourceExhausted. Ordering uses the type comparator in the registry, **never** lexicographic comparison on a complete CV1 frame. Point reads may index canonical identity bytes; an optional derived index cannot change results.

Acceptance examples: keys -1, 2, 256 sort numerically in that order. Bytes key empty sorts before 00; Text keys `z` and `aa` sort `aa`, `z` despite CV1 lengths. Nullable decimal Null is not a missing field, zero or a deleted row. Comparing complete row bytes for equality does not establish a numeric sort order.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L20: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L26: literal candidate | Review context |
| Dependencies | L20: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L22: Typed operations and predictable results | Review section |
| Integration | L26: literal candidate | Review context |
| Concurrency | L25: literal candidate | Review context |
| Scalability | L26: literal candidate | Review context |
| Determinism | L20: literal candidate | Review context |
| Resource safety | L16: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L24: literal candidate | Review context |
| Recovery | L26: literal candidate | Review context |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L29: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Scope: synthetic G2-D1C mode 2 only. Preserve all G1-V semantics and the assigned on-disk encoding. This design adds no authority, source dependency, format ID or runtime evidence.

Controlling design references: [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [74-d1c-semantic-vectors.md](74-d1c-semantic-vectors.md).

**REQ-DF6B30A31DFFB5EDEFAC-R159-01.** MUST validate complete CV1 frames against the pinned descriptor on both typed write and qualified restore. For Relation enforce full field order and nullability and primary-value equality with its decoded key; for KV accept only declared canonical non-null value. Use typed semantic key order for bounds, not descriptor key framing or raw CV1 frame byte order.

**TEST-DF6B30A31DFFB5EDEFAC-R159-01 (NotRun; verifies REQ-DF6B30A31DFFB5EDEFAC-R159-01).** NotRun: insert exact Integer -2, -1, and 1; bounded scan [-2,1) yields -2,-1 numerically. Reject a relation row missing a nullable slot, a complete row whose primary disagrees with its key, and a standalone KV Null without silently rewriting input.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md).

**REQ-DF6B30A31DFFB5EDEFAC-R160-01.** MUST keep existing CV1 key/row codecs and logical D1C.1 request unchanged, bind visible mode 3 rows to already committed exact descriptor identity and never use a reserved-but-unpublished descriptor to authorize a model write.

**TEST-DF6B30A31DFFB5EDEFAC-R160-01 (NotRun; verifies REQ-DF6B30A31DFFB5EDEFAC-R160-01).** NotRun: The same canonical valid row encodes identically in mode 2 and mode 3; a row targeting a merely reserved mode 3 ID is refused. Non-null KV and full Relation field slot rules are unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
