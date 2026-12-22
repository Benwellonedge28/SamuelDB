---
document_id: "SDB-DOC-C0BED10E1FC93CABA0D6"
title: "M08: Composite values, typed nullability and primitive gaps"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M08-composite-and-temporal-types"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08"]
prior_document_sha256: "f9ec867994fdb60d9f4dbd6dfe5fe1d8494032ea05a8f3fb9a4e09537050b3e7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ce6a9b8e96310a7629b17b9afbd7d664d39559bdfed5227267aeae98788e9dd7"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M08: Composite values, typed nullability and primitive gaps

**Status:** proposed design; no implementation or provider qualification implied. **Owners:** types owns logical identity and comparators; encoding owns bytes; catalog/schema owns bindings. Use [universal types](../../data-model/UNIVERSAL_TYPE_SYSTEM.md), [CV1](../features/F08.md) and [time contexts](../31-temporal-and-measurement-contexts.md). Existing CV1 list/map tags do not automatically define newly registered logical types or their wire tags.

| Logical form | Admission and equality |
|---|---|
| Fixed array / list | Array descriptor has declared length; list permits variable length subject to work and transport budgets. Preserve order and multiplicity. Reject length or element-domain mismatch; no implicit list/array coercion. |
| Map / set | Admit keys or members only under registered exact equality and deterministic canonical identity. Maps associate one value per key; sets have no presentation order. Reject duplicate canonical members/keys in encoded input rather than allowing a second physical representation. Typed set ordering for serialization may be canonical bytes; it is not query order. |
| Tuple / record | Tuple uses ordered typed positions and fixed arity. Record uses stable field IDs coupled to schema version, independent of textual aliases; canonical field order follows the pinned versioned descriptor and its qualified codec; G1-V/D1C use descriptor order, not implied FieldID sort. Reject duplicate field IDs or wrong tuple arity. |
| Union / enum | Use stable discriminant IDs scoped to registered type families; union cases carry only the admitted case payload, enum cases carry none. Untagged trial decoding and silent reuse of retired case IDs are forbidden. |
| Reference | Store registered target class, scoped object ID and stable logical key; resolve through current authorization/declared snapshot, never as a host address. A dangling link is accepted only by an explicitly declared qualified relation policy. |
| Optional / nested | Keep absent, explicit NULL and present value distinct as the surrounding schema permits. Bound traversal depth, node count and output size as policy, with checked counters. Recursive schemas do not justify infinite wire structures. |

Boolean, UTF-8 text and raw bytes remain distinct qualified primitive forms; registered opaque identity preserves a type namespace/version and canonical representation independently of host memory or display text. Calendar date, civil time, instant/timestamp and duration are distinct domains. Define exact elapsed duration as a signed integer count in a declared time unit; a calendar-relative span must be independently tagged, applied to an explicit calendar/time context and never assumed equal to an elapsed day. Range/overflow and precision changes require explicit conversions. Unknown required descriptors yield Unsupported; an approved opaque export conveys original type/version and bytes with no implied comparison, validation or use in an index. One shared type authority registers additional types; no model invents its own discriminant, coercion or equality rules.

## Conformance
Validate fixed array arity, map or set duplicates after canonical key normalization, tag/payload mismatch, record rename preserving field ID, optional null distinct from absent, dangling/foreign references and bounded nesting. Round-trip 24 elapsed hours separately from one calendar day across a qualified time transition; reject unqualified conversion. No new wire tag assigned here without versioned registry and golden fixtures.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L14: literal candidate | Review context |
| Scope | L14: literal candidate | Review context |
| Ownership | L14: literal candidate | Review context |
| Does not own | L14: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L14: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L14: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L17: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L17: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L17: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L14: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L14: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L17: literal candidate | Review context |
| Compatibility | L14: literal candidate | Review context |
| Extensibility | L17: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L17: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L14: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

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
