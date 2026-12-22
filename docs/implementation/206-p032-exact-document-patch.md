---
document_id: "SDB-DOC-C951624CCCB0D883D9E6"
title: "P032: exact typed document patch"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/206-p032-exact-document-patch"
contract_level: 3
design_path: "docs/implementation/206-p032-exact-document-patch.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F38","P032"]
prior_document_sha256: "f895dc174b310333365802a890289cae273f474818f0d020c2ee5efdaa2f9a94"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "efd596e85255fb1d98a128a88cc545dc2fece234aae7a6c9e9cef8576d7286eb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P032: exact typed document patch

**Proposed F38 local profile.** Native patch request binds tenant/collection/key, schema/path profile, exact expected visible document revision, writer fence, current authorization, scoped replay key and canonical typed digest. Native segments are explicitly typed Member(exact key) or Index(nonnegative integer); root is the empty path. No inference between key "0" and index 0, special sentinels, wildcards, missing-container growth or Unicode normalization. Optional [JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901.html) and [JSON Patch](https://www.rfc-editor.org/rfc/rfc6902.html) adapters need separate conformance and refuse an unmapped operation rather than advertise full compatibility. No JSON-mediated precision loss or Null/Missing collapse.

Set at root replaces one document value; Remove root is unsupported (use authorized document delete). Set to an object member can create an authorized final member, not an intermediate path. Set to array position replaces an existing element only. Remove requires existing member/element and shifts array tail when applicable. ArrayInsert addresses an existing array plus position in [0,length] and shifts its tail. A set to typed Null keeps presence; Remove yields Missing. Check array indexes, shifts, path depth, typed encodings and allocation budget before accessing/applying. Evaluate ordered steps on a private staged copy; earlier steps change the paths seen by later steps.

Check path-level write permission and scope on each touched location and affected elements, and final schema/visibility before publication. If protected provenance cannot be checked, refuse nondisclosingly. For shifted arrays, require authorized mutation of the affected array region and evaluate destination-index policy, not only the inserted element. Bind exact revision, schema, policy and writer epoch at serialized commit; even disjoint patches from same revision may conflict. Commit new revision, changes and scoped receipt together; any malformed, denied, resource-exhausted or failed step leaves original revision intact. Resolve unknown result with same key/digest and current receipt rights.

Fixtures: Set Null vs Remove; member "0" vs index 0; insert then remove a shifted element; invalid last step publishes none; concurrent distinct edits under same expected revision conflict; lost response resolves once; revoked receipt reveals no protected values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
