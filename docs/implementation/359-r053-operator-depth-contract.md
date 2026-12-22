---
document_id: "SDB-DOC-5582B2FA19D491E0BA76"
title: "Cache accounting, local diagnostic bundles and scoped inspection"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/359-r053-operator-depth-contract"
contract_level: 3
design_path: "docs/implementation/359-r053-operator-depth-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F23","F26","F55","F56","F74"]
prior_document_sha256: "a8b5d9bf0c5aa1493c2ddf89f93e114a050b526b08a31d73c902379b79bec496"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9f02e7e931fbcabf6b2575922c66e36fc4d5a3fa712463bb13a133ae0e675247"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Cache accounting, local diagnostic bundles and scoped inspection

**Revision 053 candidate · F23/F26/F55/F56/F74.** Refines [metrics contract](298-p070-observability-redaction-and-counters.md), [support observability](../operations/OBSERVABILITY.md), [scoped discovery](348-r051-tenant-extension-boundaries.md) and [Studio](10-wire-sdk-and-studio.md).

## Count cache outcomes once

Count one authorized foreground lookup terminal as hit when an admitted entry is returned, miss for no valid entry, or bypass for a lookup explicitly admitted with cache disabled. Background prefetch, pre-admission denials and internal retries do not count. Count eviction only at actual accounting-owner residence removal, once per entry even under invalidation/eviction races; label the winning reason capacity/expired/invalidated. No tenant or cache key in global labels. Hit ratio is hit/(hit+miss), undefined at zero, never computed across resets. Fixture prefetch, hit, bypass, stale miss and deny yield hit1/miss1/bypass1 and ratio 1/2.

## Local diagnostic release is explicit

A preparation request binds exact scope, instrument allowlist/version, time window and local-only destination class. Authorize each instrument before collecting bounded structured fields; no freeform SQL, credentials, physical paths or opaque recovery tokens. Use one collection generation and mark unavailable sections explicitly using only authorized reasons. Recheck authority at deterministic seal, releasing one manifest with exact section/version digests or no artifact when required authorization/collection fails. No upload; cancellation leaves no usable partial bundle. Fixture secret in a free-form error stays out, and mid-collection revocation prevents publication. Unsupported probe is unavailable, not synthetic zero or success.

## Inspector paginates one authorized metadata cut

Return only authorized logical catalog metadata in stable ID order, with filtered counts only if declared and allowed. Pin one snapshot and bind opaque cursor to caller, tenant, policy epoch, query/filter/ordering, expiry and last stable ID. Never create a new continuation at a different cut or expose physical names and topology by convenience. Lost pin or revoked policy gives CursorUnavailable without implying object existence. Closing or exhaustion releases pins. Fixture insert earlier object between pages: no duplicates/new object on existing cursor; revoke before next page and no page issues. A metadata view cannot grant activation or writer rights.

For the monitoring dashboard, preserve the registry's undefined, unavailable and process-reset states in visual output. An undefined hit ratio must not be displayed as zero percent, stale evidence not as live, and a display setting must not change admission or metrics collection.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Cache accounting, local diagnostic bundles and scoped inspection | Review section |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L15: literal candidate | Review context |
| Integration | L15: literal candidate | Review context |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L1: Cache accounting, local diagnostic bundles and scoped inspection | Review section |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L17: literal candidate | Review context |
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
