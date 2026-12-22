---
document_id: "SDB-DOC-FCF1FBFFB5BB1A7C8481"
title: "Draft canonical value profile SDB-CV1"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/22-canonical-value-profile-draft"
contract_level: 1
design_path: "docs/design/22-canonical-value-profile-draft.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "e8f0ed44e6d3f11695829866c818a97fdea4c9c32e89c619c7f7ac32fefda6a5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1115245facf20fb6dd4bd44b779e6a4e1abb55f98e3693b93d5be0472856fb71"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Draft canonical value profile SDB-CV1

**Revision 055:** [Scoped design refinement](../implementation/372-r055-data-interchange-contract.md); applies only to the named candidate profiles.
**Status: proposed wire specification, not yet frozen.** Apply this draft to candidate golden vectors, not production data. It refines [formats](04-formats-storage.md), [numeric](03-numeric.md) and [ADR-0005](../decisions/ADR-0005-canonical-encoding.md). The value profile is independent of storage or transmission frames. Use byte prefixes only as proposed here.

## Framing and primitive registry

Each value is tag (one octet) followed by payload length (shortest unsigned LEB128) followed by exactly that many payload bytes. Bounded profile frame lengths are checked before allocating, with no assumption that a wire frame can hold an arbitrarily large physical value. Internal sizes can use checked spans under negotiated policy. Value chunking is a different layer; CV1 does not expose a chunk boundary as numeric precision. A non-shortest or unterminated length rejects. Exact consumption is required inside every frame, and top-level typed decode rejects trailing bytes.

| Tag hex | Meaning | Canonical payload |
|---|---|---|
| 00 | Null | Empty. Missing is not a value tag. |
| 01 / 02 | False / true | Empty. |
| 03 | Big integer | Sign octet 00 zero, 01 positive, 02 negative; minimal unsigned big-endian magnitude follows. For zero, no magnitude. Nonzero requires at least one nonzero-first magnitude octet. |
| 04 | Big decimal | Two complete tag-03 frames, coefficient then base-10 exponent; zero must have exponent zero; any nonzero coefficient must not be divisible by ten. Presentation scale is schema/transport metadata outside value bytes. |
| 05 | Big rational | Two complete tag-03 frames: numerator and strictly positive denominator, normalized by GCD; zero is 0/1. |
| 06 | UTF-8 text | Valid shortest UTF-8, no implied normalization. Text equality and typed collation remain distinct rules. |
| 07 | Bytes | Opaque payload, including empty payload. |
| 08 | Sequence | Concatenated complete value frames with order preserved. |
| 09 | Text-key map | Concatenated pairs of tag-06 key and value frames. Unique keys sorted strictly by raw UTF-8 bytes, not by key length, encoded frame or locale. |
| 0A | Extension transport | 16 raw octets stable registered type ID, shortest unsigned LEB128 version, opaque payload remainder. Semantic decode requires approved extension and its own validation. |

Plain unknown tags are not safely skipped: reject. Applications opt into carrying a registered but unavailable extension opaquely through the extension transport. Treatment of associated type metadata (e.g. declared decimal scale) belongs to a higher authenticated schema/export envelope. Integers, decimals and rationals keep their type tags; they need not hash alike across logical type domains even if a typed numeric conversion establishes equal values. CV1 defines bytes, not sorting. Float, interval, tensor and specialized extensions remain gated and get their own ADR/registry entries.

## Hand-checkable hex vectors
All text below is design-form fixture data, not source code.

| Semantic value | Canonical bytes (hex) | Rationale |
|---|---|---|
| null | 00 00 | No payload. |
| true | 02 00 | No payload. |
| integer zero | 03 01 00 | Unique zero. |
| integer -256 | 03 03 02 01 00 | Negative sign, magnitude 0x0100. |
| decimal 12.30 | 04 08 03 02 01 7B 03 02 02 01 | Coefficient 123, exponent -1; display scale 2 travels separately. |
| rational 1/3 | 05 08 03 02 01 01 03 02 01 03 | Reduced numerator and denominator. |
| UTF-8 é | 06 02 C3 A9 | Not normalized with e + combining acute. |
| list [true, null] | 08 04 02 00 00 00 | Preserves order. |
| map {a:true, bb:null} | 09 0B 06 01 61 02 00 06 02 62 62 00 00 | Raw text-key order. |

Reject examples: 03 01 01 (positive without magnitude), 03 02 00 00 (alternate integer zero), 06 81 00 61 (non-shortest payload length), and any reversed or repeated map key. Nested validation budgets account for frame bytes, allocations, tree depth, arithmetic and map comparisons. Decoder tests include complete unknown types, truncated nested values and oversized minimal-length claims without allocations.

## Before freeze
Independent review of golden vectors, naming registry, structured value limits and large-value chunking semantics; explicit source of trusted schema metadata; deterministic conversion and checksum vectors on certified targets. Adopt only after future implementation produces byte-for-byte and rejection parity.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L23: literal candidate | Review context |
| Scope | L1: Draft canonical value profile SDB-CV1 | Review section |
| Ownership | L23: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L8: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L23: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L8: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L43: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L23: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L23: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | L23: literal candidate | Review context |
| Configuration | L1: Draft canonical value profile SDB-CV1 | Review section |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L8: literal candidate | Review context |
| Compliance | L8: literal candidate | Review context |
| Testing | L26: literal candidate | Review context |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L26: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
