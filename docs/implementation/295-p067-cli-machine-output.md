---
document_id: "SDB-DOC-2E2A70FA60105A64A5FC"
title: "P067 · Finite CLI machine output (CLI-MACHINE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/295-p067-cli-machine-output"
contract_level: 3
design_path: "docs/implementation/295-p067-cli-machine-output.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-2E2A70FA60105A64A5FC-EF2CBE70A6"]
referenced_requirement_ids: ["F25","F26","P067"]
prior_document_sha256: "389c3c5ddd66c2a020bfdc4f72f8ac2db80f2b6eddd88e75fcb027bd1c36907c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2c93d8e650a47a542a0bfaa42cb0adf93c2f67ae46c99a1f753f0eaa8fafd4c5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-2E2A70FA60105A64A5FC-EF2CBE70A6"],"verification":["TEST-2E2A70FA60105A64A5FC-EF2CBE70A6"]}}
---

# P067 · Finite CLI machine output (CLI-MACHINE1)

**Revision 049:** [Scoped design refinement](329-r049-schema-and-interchange-contract.md); this takes precedence for its named first profiles only.

**Revision 046 refinement:** [Exact scoped decision](310-client-stream-and-telemetry-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F25](features/F25.md) · [F26](features/F26.md) · [Existing owner contract](../../crates/samueldb-cli/src/output.contract.md).

## Scope, authority and contract

For a finite command --output=typed-json-v1 emits one UTF-8 JSON object and LF. Required version=1, request_id and status=ok/error/unknown; ok includes result and no error; non-ok includes class, code and retry (none, same_request_only or lookup_receipt) and forbids result. Receipts originate only from the authority. Typed values reuse the existing exact JSON mapping, not native number shortcuts. Diagnostics are stderr-only. Exit 0 ok, 2 invalid/profile, 3 denied/hidden, 4 conflict/resource/unavailable, 5 definitive canceled non-commit, 6 unknown outcome, 7 local I/O/protocol. A failed flush means output failure, not database rollback. Unsupported versions refuse predispatch.

## Acceptance evidence

Fixture: lost commit response returns 6 plus lookup_receipt; successful exact decimal retains coefficient and scale.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Scope, authority and contract | Review section |
| Ownership | L9: Scope, authority and contract | Review section |
| Does not own | L9: Scope, authority and contract | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-2E2A70FA60105A64A5FC-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: For a finite command --output=typed-json-v1 emits one UTF-8 JSON object and LF. Required version=1, request_id and status=ok/error/unknown; ok includes result and no error; non-ok includes class, code and retry (none, same_request_only or lookup_receipt) and forbids result. Receipts originate only from the authority. Typed values reuse the existing exact JSON mapping, not native number shortcuts. Diagnostics are stderr-only. Exit 0 ok, 2 invalid/profile, 3 denied/hidden, 4 conflict/resource/unav […]; existing IDs TEST-2E2A70FA60105A64A5FC-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Fixture: lost commit response returns 6 plus lookup_receipt; successful exact decimal retains coefficient and scale.; existing IDs TEST-2E2A70FA60105A64A5FC-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
