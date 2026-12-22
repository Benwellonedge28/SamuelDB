---
document_id: "SDB-DOC-1A60283D23E1FF459BB2"
title: "P068 · REST finite streaming terminal (REST-STREAM1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/296-p068-rest-stream-terminal"
contract_level: 3
design_path: "docs/implementation/296-p068-rest-stream-terminal.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-1A60283D23E1FF459BB2-3E27B86423"]
referenced_requirement_ids: ["F24","F25","P068"]
prior_document_sha256: "e1ded006cd7a28bfd643a9187d306cfa0963d456c891182b3dfd9cf0e1329256"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4a1a757f006cb6d376e91528e7b96ce3326b67d72d6f1e1205566fb4aadb75ec"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-1A60283D23E1FF459BB2-3E27B86423"],"verification":["TEST-1A60283D23E1FF459BB2-3E27B86423"]}}
---

# P068 · REST finite streaming terminal (REST-STREAM1)

**Revision 046 refinement:** [Exact scoped decision](310-client-stream-and-telemetry-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F24](features/F24.md) · [F25](features/F25.md) · [Existing owner contract](../../crates/samueldb-server/src/request.contract.md).

## Scope, authority and contract

A finite authorized read negotiates application/json-seq and named profile; ordinary HTTP failures apply before admission. Frame UTF-8 records with RS before and LF after per [RFC 7464](https://www.rfc-editor.org/rfc/rfc7464.html). Emit open{version,request_id,snapshot}, then data{seq,rows} with consecutive canonical decimal-string seq from "1", then exactly one end{status,last_seq,error?}; last_seq="0" for no data. Only status=ok on a valid terminal record completes the result. Bad framing, gaps, trailing records or EOF before end mean incomplete. Reauthorize every batch, charge before encoding, stop pulling without output credit, release snapshots on disconnect or policy idle deadline. No writes or auto-resume.

## Acceptance evidence

Fixture: disconnect after seq=1 is incomplete; zero-row success produces end(ok,"0").

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Scope, authority and contract | Review section |
| Ownership | L7: Scope, authority and contract | Review section |
| Does not own | L7: Scope, authority and contract | Review section |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L11: Acceptance evidence | Review section |
| Testing | L11: Acceptance evidence | Review section |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-1A60283D23E1FF459BB2-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–11, Scope, authority and contract; L10: A finite authorized read negotiates application/json-seq and named profile; ordinary HTTP failures apply before admission. Frame UTF-8 records with RS before and LF after per [RFC 7464](https://www.rfc-editor.org/rfc/rfc7464.html). Emit open{version,request_id,snapshot}, then data{seq,rows} with consecutive canonical decimal-string seq from "1", then exactly one end{status,last_seq,error?}; last_seq="0" for no data. Only status=ok on a valid terminal record completes the result. Bad framing, gap […]; existing IDs TEST-1A60283D23E1FF459BB2-3E27B86423 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–18, Acceptance evidence; L14: Fixture: disconnect after seq=1 is incomplete; zero-row success produces end(ok,"0").; existing IDs TEST-1A60283D23E1FF459BB2-3E27B86423 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
