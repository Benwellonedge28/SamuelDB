---
document_id: "SDB-DOC-62EEED18BE5BD3D3682B"
title: "PEX1 immutable registration and revocation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/182-pure-extension-registration-and-revocation"
contract_level: 3
design_path: "docs/implementation/182-pure-extension-registration-and-revocation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "1a55094582ca4c2ced7bc6bf32521dee8f70a592f0e5e303935e7254c44542b4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f48863d43422ff09a21d655972455109b173a0478c008078719dcb68e7fc5ce1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# PEX1 immutable registration and revocation

**Revision 073:** [Dependency classification](../../crates/samueldb-catalog/src/dependency.contract.md) and [hard revocation](../../crates/samueldb-extension-api/src/lifecycle.contract.md) separate preserving bytes from continuing to execute them.

**Revision 047:** [Scoped design refinement](316-r047-security-and-artifact-admission.md); this takes precedence for its named first profiles only.

Catalog/registry owns extension identity; extension-api owns typed descriptors/validation; security owns scope and scoped execution grants; resource owns reservations; transaction owns data changes. Manifest binds tenant namespace, immutable artifact ID/version, program and interface digests, interpreter/cost/codec versions, required bounds, qualified target and provenance proof. Signature is publisher evidence, not authorization.

Inspect → Stage → Validate → Authorize → Activate → Drain → Retire. Staging stores private bounded canonical bytes; no execution at registration. Validation is structural and typed; independent qualification uses explicitly authorized synthetic fixtures outside the registry transaction. Activation is an audited CAS from expected generation and approved exact digest. Same ID/version with different digest conflicts; a new interface requires a new version and explicit consumer negotiation. Failed qualification or authorization cannot enter Active. A catalog restore cannot reactivate obsolete grants or silently substitute code when the selected version is unavailable.

Invocation binds exact active digest, profile, policy epoch and caller scope at admission. Revalidate current activation and grant before result consumption/publication; if changed before the local output boundary, abandon the private result and refund resources. Already committed materialized facts remain true, not rerun or erased by withdrawal. Draining prevents new invocations and is not a grant to publish stale work. Retire only under reference proof and retained provenance requirements. Prior approval or origin signature cannot keep a revoked version eligible.

Type errors include invalid manifest/program, unqualified profile, unsupported operation, scope denied, stale activation, resource exhausted, numeric domain error, cancellation and invalid output. Policy-hidden artifacts are outwardly indistinguishable from inaccessible identities. Retrying pure invocation uses the same eligible digest and current scope; retrying a database mutation uses its authoritative transaction identity, never extension completion as receipt.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | L9: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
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
