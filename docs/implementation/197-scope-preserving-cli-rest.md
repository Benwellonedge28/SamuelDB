---
document_id: "SDB-DOC-8415BFC702F1824912FC"
title: "SDK-O1 adapter projection: CLI and REST"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/197-scope-preserving-cli-rest"
contract_level: 3
design_path: "docs/implementation/197-scope-preserving-cli-rest.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "85034922d4bd2d5b64fd3ea1d0617af83a1640d87e9b63f98b2d64add4a8c7b8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "483124cebb8393f65c47b81f0b119cd12f09c779a23181d370c70774467db8c5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDK-O1 adapter projection: CLI and REST

**Revision 087:** [Operational interfaces](418-r087-portability-operations-implementation-handoff.md#ops) specify scoped preview, dispatch, delivery and receipt boundaries.

**Revision 080:** [Operational restore](../../crates/samueldb-cli/src/commands/restore.contract.md) and [workflow resume](../../apps/samueldb-admin/src/workflow_runner.contract.md) separate preview, reattachment and promotion authority.

CLI/REST project qualified SDK/server operations; shell context, HTTP response code and opaque token possession confer no authority. Validate independent current principal, client tenant as narrowing intent, permitted action and expected catalog/policy generation on every path. Use canonical typed digest from normalized semantics, never lexical JSON member order, CLI display or transport ID. The same authoritative operation may resolve across supported adapters only under exact scope and explicit authorized receipt binding.

Versioned tagged lexical exact values carry integer, decimal coefficient and scale, or reduced rational numerator/positive denominator. Do not pass through binary float. Reject malformed grammar, exceeded textual bound and unsupported profile before dispatch. Missing, Null and zero differ. Human output renders exact/properly labelled rounded views; machine output retains typed receipt, numeric lexical form and precision descriptor. Parsing accepts explicit declared schema only, avoiding ambiguous duplicate keys or transport-specific coercion.

Stable adapter envelope: outcome category, scoped public error class, safe retry advice, redacted correlation, optional supported opaque resolution reference. 409 may carry known conflict; 503 may carry unavailable/unknown; status alone never authorizes retry or proves abort. CLI exit classes distinguish unsupported/invalid no-dispatch, nondisclosing refusal, definitive rejection, indeterminate and terminal success. Use existing route/status registry; do not mint new numeric exit values silently. Preview yields no effects, and execution rechecks its exact digest, approvals and current versions. Do not print credentials, raw parameters, opaque-token internals, private topology or hidden receipt details.

Acceptance: exact round trip of 9007199254740993, coefficient 123450/scale 4 and rational 1/3; semantic digest stable across equivalent adapters. Lost REST response resolves through authorized CLI exactly once. Reject stale preview before effect. Interrupted completed-looking stream without terminal evidence cannot claim completeness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L13: literal candidate | Review context |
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
