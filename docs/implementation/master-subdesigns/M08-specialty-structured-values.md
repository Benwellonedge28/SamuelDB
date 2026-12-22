---
document_id: "SDB-DOC-77E068A2700427BBE126"
title: "M08: Structured scientific, hardware and quantum representations"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M08-specialty-structured-values"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M08-specialty-structured-values.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F43","F57"]
prior_document_sha256: "9b55909a2eb954d5675997c99862de742dcf7084dd0ec51dc633f3aa7a53cdca"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0763cc12d95f32fbac246d4ce2937e2ea03f1b0790fe2188eaf219100484ccfc"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M08: Structured scientific, hardware and quantum representations

**Status:** design candidate only. See [specialty profiles](../features/F43.md), [future computing data](../features/F57.md), [type extensions](../16-extensions-foreign-interfaces.md), and [tensor detail](M09-tensor-and-sparse-vector.md). These are registered data representations using the common type catalog, not authorities to run simulators, HDL, circuits or control equipment.

- A matrix profile is rank two with ordered typed axes, shape and layout ID; distinct transpose or conversion records provenance and never silently swaps physical or logical axes.
- A sparse array descriptor binds logical shape, element domain, layout/coordinate profile, declared implicit value and qualified absence semantics. Immutable typed chunks are referenced under the ordinary tenant scope; a malformed coordinate, missing chunk or unsupported fill cannot silently become zero.
- A hardware-description value may hold a qualified language/version identifier, source bytes or asset digest, declared component/port schema, topology and scope/provenance. Treat source and wiring descriptors as inert data; admission validates shape and references, never compiles or instantiates a trusted plugin.
- A quantum-related descriptor may represent a circuit as versioned declared gate labels, operand-wire references and measurement declarations; observed counts and amplitude descriptors remain distinct forms with stated exactness, basis/ordering and context. Neither interpretation nor storage provides a quantum runtime, verified simulation claim or command channel. Unknown gate/type meaning permits only explicitly qualified opaque transport; no inferred validation or execution.
- Scientific measurements bind source/version, unit and precision context, uncertainty and authorization. Optional comparison, indexing and query operators are admitted only with registered semantics, differential proof and version compatibility; opaque data does not gain an operator through byte equality.

Admission: bind type registry and stable typed identifiers, check complete declared references and checked shape/offset budgets, verify declared asset metadata/digests, then publish through the ordinary catalog/data transaction. Export reports supported logical/opaque modes, scope and provenance; reject mandatory unknown semantics rather than silently interpreting, truncating or executing content. Preserve no runtime permissions inside stored description values.

## Evidence
Reject out-of-range wire/port and tensor coordinates without committed publication. Distinguish empty rank-two matrix from scalar and preserve axis order in typed export. Preserve exact observations without relabeling simulated output as measured. Provide intentionally unsupported hardware/quantum descriptor and prove safe opaque round-trip fails if the recipient cannot preserve required provenance. No validation executes a stored program.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Scope | L5: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Architecture | L7: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L1: M08: Structured scientific, hardware and quantum representations | Review section |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L11: literal candidate | Review context |
| Integration | L14: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L6: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L6: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L8: literal candidate | Review context |
| Serialization | L1: M08: Structured scientific, hardware and quantum representations | Review section |
| Compatibility | L5: literal candidate | Review context |
| Extensibility | L7: literal candidate | Review context |
| Configuration | L5: literal candidate | Review context |
| Observability | L13: Evidence | Review section |
| Interoperability | L8: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L13: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L13: Evidence | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L6: literal candidate | Review context |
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
