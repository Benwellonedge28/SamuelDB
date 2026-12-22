---
document_id: "SDB-DOC-2D2C00128DD6BB21D0F9"
title: "Vector candidate providers, exactness proof and approximation gates"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/134-sdl-vector-candidate-index-and-qualification"
contract_level: 3
design_path: "docs/implementation/134-sdl-vector-candidate-index-and-qualification.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2D2C00128DD6BB21D0F9-R166-01"]
test_ids: ["TEST-2D2C00128DD6BB21D0F9-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "23e930cbf2b4f64155cbfe4832d5a9af972f225f1b3f551c324100ab5b16dce8"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cc921f0fed03ba64a34161fb97e595a2dd8d49faee79e6f3c284f2eee419c228"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-2D2C00128DD6BB21D0F9-R166-01","test":"TEST-2D2C00128DD6BB21D0F9-R166-01","status":"NotRun"}]
---

# Vector candidate providers, exactness proof and approximation gates

**Revision 057:** [Scoped design refinement](383-r057-fragment-and-merge-contract.md); applies only to the named candidate profiles.

**Revision 048:** [Scoped design refinement](324-r048-specialty-model-contract.md); this takes precedence for its named first profiles only.

**Design only; no approximate provider selected.** [SDL-V1 exact](132-sdl-v1-exact-vector-profile.md) and a later opted-in approximate profile offer different semantics, not an internal runtime toggle hidden from callers. [pgvector’s documentation](https://github.com/pgvector/pgvector) is an example of explicitly distinguishing exact search from approximate index search; SamuelDB does not inherit its types, metric choices, benchmarks or qualification.

## Allowed claims by evidence

| Work mode | Required evidence | Prohibited inference |
|---|---|---|
| Exact reference scan | Complete filtered authorized snapshot, exact typed comparator, complete ordered result | “The index reported k neighbours, therefore they are the nearest.” |
| Exact with accelerators | Proven candidate-set completeness or lower bound on every omitted authorized candidate **including equality and tie-order risk**, exact re-rank, same visibility and failure model. | “Floating-point or approximate prefilter + exact sort yields exact top k.” |
| Future ANN | Caller explicitly requests named approximate profile; metric/space/dimension/query parameters, algorithm/version/index frontier, policy and bounded candidate selection are qualified. Report this mode distinctly including score representation and measured/unknown quality context. | Approximate recall claims based only on re-ranking candidates, or implicit fallback when exact budget fails. |
| Hybrid text/vector | Versioned component scores, explicit combination/tie order, documented exact/approx dimensions and independent parity | Combining exact numbers with an incomplete candidate list creates exact global rankings. |

An exact index can eliminate a candidate only with a certified lower bound whose **exact** relation to kth score and stable key is sufficient. Equality requires either inclusion or proof that the key order cannot displace a returned tie. Approximate provider metrics may be bounded/binary; record quantization and scoring separately, keep raw exact authoritative values available for exact re-rank, and report “candidate score exact” separately from “top-k complete” if future ANN uses exact re-rank. Unknown/stale/missing coverage does not count as qualified approximation. Policy filters apply to the evaluation set and benchmark oracle; never disclose denied candidate count or quality metrics that expose private populations.

## Future qualification

Publish profile-scoped recall-at-k and latency measurements on declared workload/authorized query population, with seeds, revisions, distribution and failure/shortage cases. Use the exact reference on the same snapshot as an independent quality baseline. Missing authorized matches due to an ANN budget are explicitly approximate/incomplete, not valid ExactComplete and not a guarantee that fewer matches exist. Separate checksum verification, exact mathematical correctness, algorithmic quality, privacy, and production sizing. No model inference, embedding generation, training, external authorization or provider connection belongs in the query language itself.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L18: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L18: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L18: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L18: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L22: literal candidate | Review context |
| Scalability | L18: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L22: literal candidate | Review context |
| Security | L18: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: Allowed claims by evidence | Review section |
| Testing | L9: Allowed claims by evidence | Review section |
| Acceptance criteria | L9: Allowed claims by evidence | Review section |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [132-sdl-v1-exact-vector-profile.md](132-sdl-v1-exact-vector-profile.md) · [322-r048-query-index-contract.md](322-r048-query-index-contract.md).

**REQ-2D2C00128DD6BB21D0F9-R166-01.** Exact V1 execution MUST remain its separately qualified authoritative reference when an index is advisory; neither first G1-V advice nor approximate provider manifests qualify equivalent candidate replacement under this profile.

**TEST-2D2C00128DD6BB21D0F9-R166-01 (NotRun; verifies REQ-2D2C00128DD6BB21D0F9-R166-01).** NotRun: Provide eligible advisory metadata plus incomplete vector candidates containing two close matches while missing the true nearest; reference exact winner remains unchanged.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
