---
document_id: "SDB-DOC-88AA76F78498F11F0774"
title: "G1-V resource reservations, canonical decoding and error order"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 156
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/87-g1v-resources-errors-and-cv1"
contract_level: 3
design_path: "docs/implementation/87-g1v-resources-errors-and-cv1.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "c7c5716f0b4d9b6e8a7e956c3a6ff3a73777b9ac39d9cf99c0240f21476ded9f"
source_revision: "Rev145"
coverage_status: "R156 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "28a55746d7e2220911cd2ca308f32ef86f640e963d4278de3674d141e0c60dfc"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# G1-V resource reservations, canonical decoding and error order

**Revision 081:** [Bounded CV1 decoding](../../crates/samueldb-encoding/src/decoder.contract.md) and [numeric zero fixtures](../../crates/samueldb-encoding/src/numeric_encoding.contract.md) retain exact parent consumption and distinct canonical tags.

**Revision 080:** [Scoped database readiness](../../crates/samueldb-core/src/database.contract.md) and [outcome representation](../../crates/samueldb-error/src/result.contract.md) distinguish durable proof, volatile admission and empty successful output.

**Revision 055:** [Scoped design refinement](372-r055-data-interchange-contract.md); applies only to the named candidate profiles.

**Revision 051:** [Scoped design refinement](349-r051-first-implementation-handoff.md); applies only to the named first profiles.

**Revision 018 candidate.** These rules bind admission, exact volatile operations, and the CV1 harness without creating a separate security, budget, type or outcome authority.

## Reservations and cleanup

1. Before consuming a provably expensive input, check scoped parent and operation budgets on memory bytes, retained state, input/output, intermediate limb work, nesting depth, buffered results, and deadline. An injectable or measured policy sets allowed limits; payload lengths and counters may be bounded by their declared representation. Exponent magnitude alone is not allocated memory. Unknown or unbounded expansion must either be explicitly incrementally charged or refused; it is not grounds to attempt allocation hoping for success.
2. Reserve parent+child under the same accounting decision. Use checked size/work arithmetic and Safe Rust fallible or pre-reserved allocation paths where the profile promises recoverable resource refusal. No hidden allocation must occur inside root publication. Do not assert every platform allocator failure is catchable: if a required allocation contract cannot be shown, that path cannot qualify. Memory provider does not promise protection against physical host failure.
3. On successful stage, charge retained staged state and refund temporary scratch. At publication transfer retained charges to the new root and keep pinned prior roots accounted until their final release. On errors, close all scratch/partial outputs; retain accounting for already valid transaction state. Deadline-canceled or aborted transactions discard only their unpublished effects. Charge attempts and work once; retry obtains a new operation reservation, not a second charge on a closed grant.

## CV1 scalar/row harness

Use the [existing CV1 profile](../design/22-canonical-value-profile-draft.md), including minimal unsigned LEB128 length prefixes and unique tags. The G1-V typed harness admits Null/Bool/Integer/Decimal/Rational/Text/Bytes, plus the single row Sequence structure whose slots are known by the pinned descriptor. It is not full arbitrary CV1 map/sequence or opaque-extension support. The wider codec remains separately deployable. For every length, validate stop/overflow/minimality and require payload availability before allocating. Decode bounded nested Integer frames inside Decimal/Rational; require exact payload consumption, canonical sign, denominator normalization and strict UTF-8. Check a row schema and its field count/types in the same grant; extra/missing slots fail rather than inferred null. A valid longer CV1 value that exceeds the budget returns ResourceExhausted, not InvalidValue merely for size. Encoder compares encode/decode canonical identity within its declared type; bytewise comparison does not implement numeric ordering.

## Deterministic priority at an operation boundary

| Stage | Rule |
|---|---|
| 1. Handle and scope | Block stale handle, authorization failure or unsupported requested profile before inspecting protected payload; sanitize diagnostics. A denied request reveals no row, type or receipt existence. |
| 2. Envelope and reserve | Check observable header shape, bounded length grammar and policy grant before materializing content. If resource refusal prevents checking inner bytes, report only ResourceExhausted, not claims about semantic validity. Cancellation/deadline is tested before taking admission and at bounded work safe points. |
| 3. Typed validation/operation | Present and decoded data that violates declared format, type or arithmetic domain is InvalidValue or a more specific declared typed failure. Canonical malformed bytes never become a normal value; named exact conversion with proven other prime denominator factor returns NonTerminating. |
| 4. Publication | Recheck current writer, grant and cancel under the boundary; all effects are staged until this point. After success report known volatile result even if a later cancel is observed. No storage receipt class can be substituted. |

Cursor and in-process operation identifiers are not durable tokens. Redacted diagnostics include class and named phase only (plus sanitized correlation under policy). Record limits and fixture seed in verification evidence. See [resource admission](../../crates/samueldb-resource/src/admission.contract.md), [reservations](../../crates/samueldb-resource/src/reservation.contract.md), [encoding validation](../../crates/samueldb-encoding/src/validation.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L23: Deterministic priority at an operation boundary | Review section |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L21: literal candidate | Review context |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | L23: Deterministic priority at an operation boundary | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L15: literal candidate | Review context |
| Determinism | L21: literal candidate | Review context |
| Resource safety | L1: G1-V resource reservations, canonical decoding and error order | Review section |
| Security | L16: literal candidate | Review context |
| Errors | L1: G1-V resource reservations, canonical decoding and error order | Review section |
| Recovery | L13: Reservations and cleanup | Review section |
| Serialization | L21: literal candidate | Review context |
| Compatibility | L16: literal candidate | Review context |
| Observability | L32: literal candidate | Review context |
| Testing | L16: literal candidate | Review context |
| Acceptance criteria | L16: literal candidate | Review context |
| Traceability | L1: G1-V resource reservations, canonical decoding and error order | Review section |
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


## Revision 156 — G1-V semantic reconciliation

### Approved complete-span CV1 error precedence refinement (R156)
For this named G1-V bounded single-frame harness only, resolve the prior open finite length and simultaneous resource/truncation classification by the decoder.contract.md R156 reference algorithm. After controlling handle/scope/profile/cancel checks, inspect each authorized charged prefix byte, recognizing shortest ULEB128 against actual enclosing extent without host-width narrowing. No fixed octet-length ceiling; actual finite scope extent and permitted inspection work are the bounds. Proved invalid prefix or complete minimal declared length exceeding actual available enclosing bytes is InvalidValue before any payload reservation, including too-small body grant. For top-level one-frame, confirmed trailing data is InvalidValue. An available structurally exact body lacking the materialization/semantic grant is ResourceExhausted, and ungranted prefix inspection cannot assert later malformed syntax. In nested contexts enforce each child's containing extent and exact parent consumption. Missing actual complete-span qualification cannot fabricate truncation; return only established upstream refusal. See validation owner for privacy and stop rules. This supersedes overlapping ambiguous wording only, retains historical IDs, and creates no new transport errors, limits, broader codec or storage capability.

Controlling design references: [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md) · [validation.contract.md](../../crates/samueldb-encoding/src/validation.contract.md) · [22-canonical-value-profile-draft.md](../design/22-canonical-value-profile-draft.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
