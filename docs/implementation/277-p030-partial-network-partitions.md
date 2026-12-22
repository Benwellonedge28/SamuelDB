---
document_id: "SDB-DOC-000C37A0DA4A799F0C58"
title: "P030 · Partial network partitions (DIST-PART1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/277-p030-partial-network-partitions"
contract_level: 3
design_path: "docs/implementation/277-p030-partial-network-partitions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-000C37A0DA4A799F0C58-F2FAF05352"]
referenced_requirement_ids: ["F31","F33","P030"]
prior_document_sha256: "881a49cd38d368ae4a7938f5145d28e7837856d05a8a049174c098b8498c77d4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "779d7d1b56af1ce175cfdc00ee4aebf27192d19ab259b4ab624ccc8248dcb0c7"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-000C37A0DA4A799F0C58-F2FAF05352"],"verification":["TEST-000C37A0DA4A799F0C58-F2FAF05352"]}}
---

# P030 · Partial network partitions (DIST-PART1)

**Revision 045 · candidate design, not an implementation.** [F31](features/F31.md) · [F33](features/F33.md) · [Existing owner contract](../../crates/samueldb-distributed/src/partition.contract.md).

## Scope, authority and contract

Receipt lookup binds tenant, operation identity and digest. Committed and Aborted require durable authority; Pending can be positively recorded and OutcomeUnknown covers loss of observation. Timeout with uncertain dispatch proves neither commit nor abort. Majority requires actual acknowledgements in the applicable term and configuration. Strong writes/read barriers refuse absent quorum; opt-in certified historical reads obey DIST-SNAP1 and do not upgrade their guarantee; OFF1 local records remain provisional until the existing reconciliation authority accepts them. A prepared participant that loses the decision authority retains intent and conflict protection, cannot expose prepared writes and applies the authoritative decision exactly once on return. Unrelated reachable ranges continue only under their declared profile.

## Acceptance evidence

Fixture: prepare transfer 9 on two shards; coordinator seals commit before B loses reachability. B reports uncertainty, holds intent, then applies the decision once.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope, authority and contract | Review section |
| Ownership | L5: Scope, authority and contract | Review section |
| Does not own | L5: Scope, authority and contract | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: Acceptance evidence | Review section |
| Testing | L9: Acceptance evidence | Review section |
| Acceptance criteria | L9: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-000C37A0DA4A799F0C58-F2FAF05352 | 9 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–9, Scope, authority and contract; L8: Receipt lookup binds tenant, operation identity and digest. Committed and Aborted require durable authority; Pending can be positively recorded and OutcomeUnknown covers loss of observation. Timeout with uncertain dispatch proves neither commit nor abort. Majority requires actual acknowledgements in the applicable term and configuration. Strong writes/read barriers refuse absent quorum; opt-in certified historical reads obey DIST-SNAP1 and do not upgrade their guarantee; OFF1 local records remai […]; existing IDs TEST-000C37A0DA4A799F0C58-F2FAF05352 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L10–16, Acceptance evidence; L12: Fixture: prepare transfer 9 on two shards; coordinator seals commit before B loses reachability. B reports uncertainty, holds intent, then applies the decision once.; existing IDs TEST-000C37A0DA4A799F0C58-F2FAF05352 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
