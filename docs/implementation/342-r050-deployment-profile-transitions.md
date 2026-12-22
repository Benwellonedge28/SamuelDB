---
document_id: "SDB-DOC-2F14C175681DD254533A"
title: "Deployment profile activation and bounded topology changes"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/342-r050-deployment-profile-transitions"
contract_level: 3
design_path: "docs/implementation/342-r050-deployment-profile-transitions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-2F14C175681DD254533A-E1F46BF1B7"]
referenced_requirement_ids: ["F01","F20","F26","F29","F32","F56"]
prior_document_sha256: "46699572a2e58781c98063c6cfee3ff04c1da75ccd94cfc2d66a39f409f29154"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2e479bc077bc6f86077b8333ee4570ea069348d61ad703b321853a8a4225fcc3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-2F14C175681DD254533A-E1F46BF1B7"]}}
---

# Deployment profile activation and bounded topology changes

**Revision 054:** [Scoped design refinement](367-r054-config-and-readiness-contract.md); applies only to the named candidate profiles.

**Revision 050 candidate · F01/F20/F26/F29/F32/F56.** Refines [profiles](01-profiles-and-defaults.md), [profile assembly](crates/composition.md), [workspace admission](327-r048-workspace-activation-and-authority.md), and [platform qualification](330-r049-platform-qualification-contract.md).

## Dependency admission

A deployment request names one capability profile, persistence/identity, security scope, admitted user-operation set and resource limits. A reviewed profile manifest lists exact required components plus explicitly selected optional ones and supported input tuples. Validate and bind only that transitive closure; presence of a compiled crate, available credential, or reachable service does not authorize discovery, connecting to it, or Ready. The pre-open check may inspect local evidence but must not create writable roots or expose tenant data. Unsupported required component yields typed refusal before admission. A separately selected narrower profile must be a fresh reported request, never a hidden downgrade. Replicated requires qualified group authority; partitioned requires qualified ranges, routes and coordinated ownership; multi-region additionally requires current placement policy and eligible communications. Elastic is a named extension requiring qualified topology epoch transitions, not just node count.

## Safe promotion and scaling

A profile change record binds exact source incarnation/epoch, desired closure and format, retained history and affected routes, effective policy, and predecessor pin. Stage replacement without granting it write eligibility. Require old admission fence and an independently validated recovery boundary; publish by expected-epoch CAS under existing topology authority. If cancel or crash leaves the outcome unknown, retain fences and consult this record, not observed traffic. Rollback is a new generation that must reconcile post-cutover decisions before changing routes. Resource scaling never changes type, isolation, receipt durability or residency policy. Do not load an auto-scaler for a fixed single-process profile.

## Acceptance

Disable the network components and verify that an embedded profile neither attempts external connections nor advertises remote capabilities. Request multi-region with one unqualified region and verify no staging writer or listener can appear as Ready. Scale a single partition at generation 7, lose the epoch-8 reply, retry and verify one active writer and unchanged transaction guarantees.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L7: Dependency admission | Review section |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L17: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L15: Acceptance | Review section |
| Acceptance criteria | L15: Acceptance | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-2F14C175681DD254533A-E1F46BF1B7 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L8–11, Dependency admission; L10: A deployment request names one capability profile, persistence/identity, security scope, admitted user-operation set and resource limits. A reviewed profile manifest lists exact required components plus explicitly selected optional ones and supported input tuples. Validate and bind only that transitive closure; presence of a compiled crate, available credential, or reachable service does not authorize discovery, connecting to it, or Ready. The pre-open check may inspect local evidence but must n […] | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–20, Acceptance; L18: Disable the network components and verify that an embedded profile neither attempts external connections nor advertises remote capabilities. Request multi-region with one unqualified region and verify no staging writer or listener can appear as Ready. Scale a single partition at generation 7, lose the epoch-8 reply, retry and verify one active writer and unchanged transaction guarantees.; existing IDs TEST-2F14C175681DD254533A-E1F46BF1B7 | Review applicability and completeness |

Open evidence-location review: interface, requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
