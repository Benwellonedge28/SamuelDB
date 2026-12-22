---
document_id: "SDB-DOC-E79D656AFC16A5F1EF13"
title: "MEDIAQ1 policy, publication and compatibility"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/166-mediaq1-policy-publication-and-compatibility"
contract_level: 3
design_path: "docs/implementation/166-mediaq1-policy-publication-and-compatibility.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E79D656AFC16A5F1EF13-R166-01"]
test_ids: ["TEST-E79D656AFC16A5F1EF13-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "0a930b6554a231d347144793464380932a7c66c03a7859c0868928902b883812"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "01963b9d475a51de48dea50bc8e15c67cd516cbf7a91c61e35e03e8d35012456"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-E79D656AFC16A5F1EF13-R166-01","test":"TEST-E79D656AFC16A5F1EF13-R166-01","status":"NotRun"}]
---

# MEDIAQ1 policy, publication and compatibility

**Revision 068:** [MEDIA-CURRENT1](410-r068-current-media-derivative-generations.md) explicitly negotiates stricter current-membership release without changing history.

## Snapshot and response fence

1. Security admits principal, tenant, collection, requested lane use, revision identity projection, rank disclosure and an exact linearizable policy/revocation generation. Bind immutable collection descriptor and data snapshot through the same transaction authority. The query does not read original bytes and does not inherit raw-media permission; it needs the source search-visibility grant and separate current rights for each derivative and view.
2. Resolve scoped membership and immutable references, then gate source, derived representation, review state, retention/withdrawal visibility, and each projected identity. Predicate, candidate inclusion, missingness and rank are disclosure paths. Evaluate text/vector only after those checks, even under an index. Access refusal is opaque under existing non-disclosure rules.
3. Buffer the full authorized result. At publication, require a security gate that atomically compares the policy generation and admits the entire immutable envelope into the authorized response output while holding the corresponding short guard. Revocation and response admission are ordered at this boundary; no promise to retrieve already admitted/transmitted bytes. If governing effect, expiry, retention visibility, custody or review generation changed before admission, discard all candidates and return the ordinary retryable scope-change outcome, with no dropped-row or rank details. Abort the whole attempt; do not merely recheck selected TOP rows, because newly visible or withdrawn rows affect rank. A provider unable to prove the guard refuses the profile. Do not grant a lock holding while awaiting arbitrary network writes.
4. Freeze data and collection schema to the read snapshot, but enforce current exclusion evidence rather than resurrecting historical permission. Record safe audit refs for version/epoch, plan, result outcome and budget class; no counts, terms, score, snippets, labels or hidden IDs in default cross-tenant logs. Timing and shared-resource side channels need separate isolation/qualification; these rules guarantee only the specified logical results/non-disclosure.

## Artifact evolution and failure

- Compaction/restore may change physical locations, not revision identity or scoped snapshot values. Restore does not regenerate artifacts; an unresolved authoritative ordered membership or digest proof is explicit failure. No shared cache reuse across tenant, policy, review generation, collection version, snapshot or profile. Initial implementation should disable result reuse; derived indexes remain hints unless exact cover is independently proved.
- Upgrade text segmentation, normalization, review eligibility, embedding model, dimensions, metric or fusion policy under a new immutable descriptor and binding version. Build candidate replacement slots under separate authority, validate all identities and switch catalog references transactionally. Existing pinned reads may continue only while rights remain valid and selected descriptor stays readable. If switching invalidates policy, use the publication fence; never silently compare old/new spaces or move offsets to revised text.
- Invalid syntax/parameter is distinguishable before any authorized row lookup. Unsupported capability, revoked/changed scope, integrity corruption in eligible data and exhausted resources are explicit typed failure categories. Protected detail is internal. A denied lane must not raise a row-specific bad-data error or leak whether a slot exists.
- Approximate search, excerpt/score projection, a portable wire format, and large collection rollout need independent evidence. Prerequisites: MEDIA1/EXTRACT1 lineage semantics; qualified exact vector, storage and policy providers for selected lanes; compatible profile registry; complete snapshot membership. Retain an explicit disabled capability if any prerequisite is unqualified.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | L17: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: Snapshot and response fence | Review section |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L1: MEDIAQ1 policy, publication and compatibility | Review section |
| Errors | L12: Artifact evolution and failure | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L17: literal candidate | Review context |
| Compatibility | L1: MEDIAQ1 policy, publication and compatibility | Review section |
| Observability | L10: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | L13–20, Artifact evolution and failure; L15: - Compaction/restore may change physical locations, not revision identity or scoped snapshot values. Restore does not regenerate artifacts; an unresolved authoritative ordered membership or digest proof is explicit failure. No shared cache reuse across tenant, policy, review generation, collection version, snapshot or profile. Initial implementation should disable result reuse; derived indexes remain hints unless exact cover is independently proved. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [165-mediaq1-exact-ranking-and-resources.md](165-mediaq1-exact-ranking-and-resources.md) · [410-r068-current-media-derivative-generations.md](410-r068-current-media-derivative-generations.md).

**REQ-E79D656AFC16A5F1EF13-R166-01.** MEDIAQ1 MUST validate current source-slot generation and authorized rank/projection release through the exact governing fence, then either output a complete qualified result or explicitly refuse; filtered metadata does not authorize candidate counts.

**TEST-E79D656AFC16A5F1EF13-R166-01 (NotRun; verifies REQ-E79D656AFC16A5F1EF13-R166-01).** NotRun: A matched OCR derivative is superseded after ranking but before release; deny result under stale slot without revealing rank/count or alternate restricted lane.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
