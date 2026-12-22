---
document_id: "SDB-DOC-AD18C4254DC7BC4FB6A0"
title: "Arbitrary-precision numeric contract"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/03-numeric"
contract_level: 1
design_path: "docs/design/03-numeric.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "c403af3962161ac3ef12d885cadc04a0d6af593b0a868a3fac70254557bc0c2e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ad540cbfce640b01a843029023123c3c4a574aa38469d54ab2f222ba98c103e7"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Arbitrary-precision numeric contract
**Status: proposed.** No fixed semantic digit cap. Finite resources, outputs and transport still require explicitly reported budgets. Internal limb layout is private and may change.

## Representation
Integer is sign and magnitude, with one zero. Decimal is signed integer coefficient × 10^exponent; numeric equality removes trailing base-10 factors, but declared/presentation scale is separate, preserved by the typed schema or explicit metadata. Rational is GCD-reduced, denominator positive, zero 0/1. Big float declares radix, precision, rounding and flags, with special-value policy frozen before interoperability. Complex, interval, measured and symbolic values have separate semantics and no default total order. Units/provenance are not just display strings.
 
Exact division returns a rational or a typed non-terminating error when exact decimal is required. Quantization/rounding is explicit and returns status. Never silently convert to IEEE binary floats or truncate on overflow. Mixed types use a schema-defined lossless common type or explicit conversions; indices cannot merge different equality domains by accident. Finite-precision functions must produce bit-identical results across certified reference targets under the same context, or advertise a different result contract.
 
Compare values with huge exponents without materializing trailing zeros where possible. Charge parsing, intermediate magnitude and output expansion before allocating. Use versioned canonical bytes and independent sortable key encodings. Check all buffer lengths and integer-index conversions. JSON and JavaScript bindings use tagged text/bytes for exact values; preserve the sign/scale policy in logical round trips.
 
## Evidence
Use independent arithmetic oracles, canonical goldens, malformed exponent fuzzing, arithmetic identities, ties and sign cases, divisions such as 1/3, precision far beyond 128 bits and deterministic comparison without expansion. Round-trip exact Vimbai amounts without importing accounting rules into SamuelDB.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: Representation | Review section |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L9: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L4: Representation | Review section |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L5: literal candidate | Review context |
| Observability | L11: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L5: literal candidate | Review context |
| Testing | L11: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
