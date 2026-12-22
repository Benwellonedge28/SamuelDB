---
document_id: "SDB-DOC-38476F2F741A4DD1C9B1"
title: "M16: Qualified graph, temporal, columnar and scientific access structures"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M16-specialized-index-access"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M16-specialized-index-access.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-38476F2F741A4DD1C9B1-1E71C31223"]
referenced_requirement_ids: ["F18","F46","F47","F72","F73","F74"]
prior_document_sha256: "045ee8ffca17a4794771804a7b3b49e418d4da8e8dcfd782dce58b9bcabfde18"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "eaa7a31eeef4e9b84cc15ab83ea1ac18fa09937cdda66ee41e243d8bff3e2a2c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-38476F2F741A4DD1C9B1-1E71C31223"]}}
---

# M16: Qualified graph, temporal, columnar and scientific access structures

**Status:** proposed G6 capability profiles, after [F18 exact baseline](../features/F18.md); no separate data authority, new Rust paths or unsupported provider promotion. Keep candidates derived and exact refinement capability registered. These additions complement [F46](../features/F46.md), [F47](../features/F47.md), [F73](../features/F73.md), [F72](../features/F72.md) and [F74](../features/F74.md).

| Family | Descriptor and candidate operation | Qualification boundary |
|---|---|---|
| Graph adjacency | Stable source/target IDs, relation/direction, schema scope and recorded frontier; enumerate outgoing/incoming authorized edge hints. | Recheck edge visibility, temporal range where requested and both endpoints; denied path segments cannot leak counts or result existence. |
| Time-series | Typed source/key, effective-time comparator/context, recorded frontier and late-event completeness; seek qualified interval candidates and prune proven extents. | Effective time is not commit order; half-open bounds and late corrections must refine against recorded authoritative history. |
| Columnar | Versioned zone/stripe extent summaries, field/type/context, NULL/completeness flags, snapshot and scope; prune only stripes proven disjoint. | Derived summaries cannot omit qualifying rows or convert numeric/context; no global exact total from incomplete stripe coverage. |
| Scientific | First qualify exact metadata and coordinate/tensor-chunk bounds keyed by declared dimensions, units and underlying immutable scientific object versions. | Any richer structure or approximate science algorithm is roadmap-only until individually qualified; unsupported CRS/unit/model/context cannot silently reduce to an approximation. |

Build under an authorized pinned snapshot, stream exact baseline to an isolated shadow, reconcile committed updates/deletes through a proven frontier and verify independent reference parity. Atomic activation checks descriptor, policy and generation; safe reclamation observes all relevant pins. Verify via scoped count/digest/reference coverage plus adversarial fixtures; partial samples alone cannot promote a shadow. If digest, parity, query qualification or frontier comparison fails, mark ineligible before it can suppress rows, then reference scan if semantics/budget permit or return explicit refusal. No cross-tenant metadata leakage. Adaptive tuning proposes only independently equivalent provider changes; authority/consistency and permission remain unchanged.

## Acceptance
- Authorized adjacency yields the same multiplicity as reference graph at recorded snapshot and never counts a denied endpoint.
- Query interval [10,20) after late event and correction catches every eligible event, excludes 20 and preserves older pinned history.
- Stripe with qualifying NULL or exact wide value is retained when summary cannot prove exclusion; wrong epoch or partial summary triggers safe reference.
- Verify scientific unit/shape mismatch rejection, bounds parity and out-of-budget refusal. Corrupt one derived candidate structure; mark ineligible, keep authoritative rows and rebuild a shadow under a new verified generation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L12: literal candidate | Review context |
| Does not own | L12: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L15: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L12: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L12: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L12: literal candidate | Review context |
| Configuration | L12: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L12: literal candidate | Review context |
| Testing | L14: Acceptance | Review section |
| Implementation plan | L12: literal candidate | Review context |
| Acceptance criteria | L14: Acceptance | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L12: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-38476F2F741A4DD1C9B1-1E71C31223 | 14 | evidence_group |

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
| Acceptance evidence | L15–21, Acceptance; L16: - Authorized adjacency yields the same multiplicity as reference graph at recorded snapshot and never counts a denied endpoint.; existing IDs TEST-38476F2F741A4DD1C9B1-1E71C31223 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
