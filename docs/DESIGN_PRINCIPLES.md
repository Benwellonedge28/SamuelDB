---
document_id: "SDB-DOC-D5238732E64461C36C9D"
title: "Design principles"
document_type: "master-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 151
status: "draft"
implementation_status: "not-assessed"
component: "docs/DESIGN_PRINCIPLES"
contract_level: 0
design_path: "docs/DESIGN_PRINCIPLES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["MSDS-GOV-001","MSDS-GOV-002","MSDS-GOV-003","MSDS-GOV-004","MSDS-GOV-005","MSDS-GOV-006","MSDS-GOV-007","MSDS-GOV-008"]
test_ids: ["MSDS-TEST-001","MSDS-TEST-002","MSDS-TEST-003","MSDS-TEST-004"]
referenced_requirement_ids: []
prior_document_sha256: "7fb5b8425dadf242d71e47f007c6d80a5e8563a05e3b959135032c059a60bec4"
source_revision: "Rev145"
coverage_status: "evidence-locations-indexed; semantic review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "110fe692d1ba870a53a368c2831053d9dceb028450aff8fdb8fa01bc67a53f44"
---

# Design principles
- Enforce one authority per invariant and one compositional path from inputs to committed facts. Providers may extend mechanisms, not reinterpret semantic guarantees.
- Keep committed data exact, portable and interpretable after upgrades. Make rounding, approximate results, codec versions and unsupported conversions visible.
- Treat finite hardware resources and failure modes as explicit contracts. “Universal” is scope, not a physical promise; a budget refusal is preferable to silent truncation.
- Preserve privacy/sovereignty where possible: embedded operation without remote dependency; user-controlled keys, open export formats, provider adapters, air-gapped release path and separately qualified regional placement.
- Design for recoverability before advanced features. Unverified backups, deployment scripts, unit tests or compilation alone do not make a database production-ready.
- Adapt through proposed, approved and reversible changes. A faster plan must retain security, precision and transaction semantics.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Scope | L4: literal candidate | Review context |
| Ownership | L2: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L1: Design principles | Review section |
| Invariants | L2: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L5: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L4: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L4: literal candidate | Review context |
| Security | L4: literal candidate | Review context |
| Privacy | L5: literal candidate | Review context |
| Errors | L3: literal candidate | Review context |
| Reliability | L4: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Extensibility | L5: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L3: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L4: literal candidate | Review context |
| Open issues | L3: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Mukandara Software Design Standard (MSDS) 1.0.0

### Contract governance

- **MSDS-GOV-001:** Every design document MUST carry machine-readable YAML metadata with stable identity, status, design path, component, source revision, known implementation target, parent/authority references, dependency status and trace references. Unknown values MUST be explicit. IDs are allocated once; file moves and revisions preserve the ID and trace relationships.
- **MSDS-GOV-002:** Every design contract, including master, subsystem, crate, module, individual source and verification contracts, MUST address the full extensible catalogue of obligations relevant to its authority, complexity and risks, as governed by [MSDS](MSDS.md). No fixed subset or mandatory minimum/maximum topic or heading count applies. Additional component-specific obligations MUST be covered when relevant. Inherit an exact controlling clause or justify genuine inapplicability; do not omit an applicable requirement.
- **MSDS-GOV-003:** Sections MUST NOT be fixed in count, wording, or order. Combine, split, reorder or extend according to the actual component. A coverage obligation MAY be inherited from an identified controlling clause or explicitly inapplicable with a component-specific reason. Empty headings, generic filler, unreviewed inferred dependencies and unqualified N/A MUST NOT establish completion.
- **MSDS-GOV-004:** Keep the established paths and authority hierarchy; do not relocate, duplicate or silently weaken existing designs. A per-file contract MUST be owner-local wherever its implementation is planned. For this migration existing paths, including historic central designs, are unchanged.
- **MSDS-GOV-005:** MUST/MUST NOT specify mandatory/prohibited behaviour; SHOULD/SHOULD NOT allow a justified exception; MAY specifies optional behaviour. Each mandatory requirement MUST have a stable ID linked to exact acceptance and verification obligations. Existing identifiers remain canonical. New initial IDs identify immutable original evidence locations; maintain IDs through subsequent edits rather than recomputing them.
- **MSDS-GOV-006:** A reusable component MUST not hardcode particular consumers; document authoritative producer inputs, component validation/outputs/guarantees and authorized compatible consumers. Cross-component ownership changes require reconciliation, not duplicate implementations.
- **MSDS-GOV-007:** D0 conceptual → D1 structured → D2 specified → D3 reconciled → D4 implementation-ready → D5 implementation-verified → D6 production-validated. D4 requires complete applicable substantive coverage, resolved blocking ownership/interface/format/authority decisions, exact paths, independently measurable acceptance and requirement-to-test mapping. D5 and D6 require actual scoped evidence. No structural check alone promotes maturity.
- **MSDS-GOV-008:** Verification MUST check schema, path coverage, IDs, reference resolution, dependency cycles and direction, ownership, conflicts, traceability, compatibility, placeholder detection, D4 gates and eventual implementation conformance. Machine-detectable failures are separate from architectural reviewer decisions. Publish scope, inputs, observed results and NotRun/Blocked/Failed/Pass distinctly.

### Evidence acceptance for MSDS migration

- **MSDS-TEST-001:** Validate one YAML record per original design path, stable unique IDs and references to existing known targets; reject changed or missing archive members.
- **MSDS-TEST-002:** Recover the exact original body from each migrated file and compare SHA-256; reject even silent deletion of a historical requirement.
- **MSDS-TEST-003:** Reject a D4 assertion backed only by metadata, keyword matches, headings, duplicate generic text, or unexecuted fixtures.
- **MSDS-TEST-004:** On a change to existing clause, preserve its ID and record prior meaning, impacted parent contracts and concrete paired acceptance review. No runtime or policy activation follows from migration.


## Revision 150 — consolidated MSDS

[MSDS 1.0.0](MSDS.md) consolidates the full owner-approved flexible design document standard. Existing project governance and requirement IDs remain valid; no independent design authority or repository restructuring is created.


**Revision 151 governance clarification:** MSDS-GOV-002 revised on the owner’s direction to remove the separate fixed per-file topic subset. The stable requirement ID and all applicable substantive guarantees remain; [MSDS](MSDS.md) governs flexible, extensible coverage. Earlier coverage inventories are historical review inputs, not a cap.
