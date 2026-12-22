---
document_id: "SDB-DOC-A94ABD4949AF7CB82B45"
title: "Reproducibility receipts for queries and calculations"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/29-query-replay-and-evidence"
contract_level: 3
design_path: "docs/implementation/29-query-replay-and-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A94ABD4949AF7CB82B45-R166-01"]
test_ids: ["TEST-A94ABD4949AF7CB82B45-R166-01"]
referenced_requirement_ids: ["F66"]
prior_document_sha256: "11a488e5d1566695275cc9a9c744d2d3e340487dcd0d2ebcb2d17d5125e94c74"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4289250668114d755f8732e65d0908abd7ab42c783a2db5e5a5b6063e4c81c0c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A94ABD4949AF7CB82B45-R166-01","test":"TEST-A94ABD4949AF7CB82B45-R166-01","status":"NotRun"}]
---

# Reproducibility receipts for queries and calculations

**Revision 049:** [Scoped design refinement](332-r049-provenance-and-incident-contract.md); this takes precedence for its named first profiles only.
**Feature F66. Gate G6.** Add a scoped audit product, not a second execution engine or a proof of universal correctness. See [typed query](07-query-runtime-and-indexes.md), [policy](09-security-and-crypto-profile.md), [portable functions](24-portable-data-functions.md) and [independent reader](25-independent-archive-reader.md). [W3C PROV-DM](https://www.w3.org/TR/prov-dm/) provides vocabulary for source entities, activities and agents, not a replacement for authorization.

## Evidence types and API
PrepareEvidence(receipt_policy, request, scope), ExecuteWithEvidence, VerifyStructure, RecomputeAuthorized. A receipt carries subject/tenant scope, semantic query/profile and version, namespaces and logical schema/comparator/numeric-context IDs, input-source digest and per-source frontier, committed vs provisional view, function/adapter versions, exact/approximation policy, ordered or unordered result hash, row count only when authorized, errors/terminal completeness, excluded or externally unverifiable inputs, capture/verification policy and optional external signature. Display authorization and reproducibility status separately: StructureValid, SignatureTrusted, RecomputedMatch, RecomputedMismatch, InputsExpired, UnavailableSource, UnsupportedSemantics or Incomplete. A signature proves the signer committed to a claim, not that a result is correct or globally complete. A replay from stale or incomplete external data cannot prove an original authoritative result.

## Canonical result and trust
An ordered result hash binds the full ordered typed row sequence with schema/profile and encoding version. For unordered results, use an explicitly declared multiset digest over canonical typed rows sorted bytewise on canonical bytes, retaining duplicates; compare under same snapshot/context and sorted semantics. Choose before running. Exact types and context preserve rounding flags and output scale separate from printed formatting. Stream budget is required to compute a complete receipt. If sorting or hashing fails, return NoReceipt or Incomplete rather than sign an incomplete hash as final. Salt or omit publicly visible low-entropy input hashes under governance; hashes are not anonymization. For approved signed evidence, authenticate the receipt envelope using the existing scoped trust mechanism; do not expose side effects on recompute.

Pin only snapshots and content references allowed by policy and leases. Recompute reauthorizes present scope, disallows access based solely on possession of a receipt and denies retention bypass. Opaque artifact metadata may be exported with separately authorized scope. Evidence cannot require each workload to retain records indefinitely. Capture provenance for foreign/federated sources per source and distinguish independently signed/stable inputs from assertion-only observations. Receipt store is additive and bounded; no second truth or changed query result.

**Acceptance A-66:** reproduce a scoped exact allocation result on a second local engine from a qualified AP1 snapshot. Compare order-sensitive and multiset representations, verify duplicate counts, deliberately change numeric precision and schema epoch, expire inputs, and deny a different tenant possessing the same receipt. A federated replay with a missing source must never say RecomputedMatch for the original complete result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: Evidence types and API | Review section |
| Interfaces | L6: Evidence types and API | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L1: Reproducibility receipts for queries and calculations | Review section |
| Resource safety | L10: literal candidate | Review context |
| Security | L9: Canonical result and trust | Review section |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L4: literal candidate | Review context |
| Observability | L6: Evidence types and API | Review section |
| Testing | L6: Evidence types and API | Review section |
| Acceptance criteria | L6: Evidence types and API | Review section |
| Traceability | L4: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. The host-admitted typed G1-V reference query MUST NOT use a query replay artifact as authorization, a replacement lease or permission to read another epoch. Existing byte assignments and activation are unchanged.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md).

**REQ-A94ABD4949AF7CB82B45-R166-01.** The host-admitted typed G1-V reference query MUST NOT use a query replay artifact as authorization, a replacement lease or permission to read another epoch.

**TEST-A94ABD4949AF7CB82B45-R166-01 (NotRun; verifies REQ-A94ABD4949AF7CB82B45-R166-01).** Replay a valid prior query evidence packet after its original lease closes; fail scope admission, even if identical rows remain visible at latest epoch.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
