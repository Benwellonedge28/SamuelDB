---
document_id: "SDB-DOC-8A41853CD1BA4F72C8CF"
title: "Privacy-preserving aggregate releases"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/34-privacy-preserving-aggregates"
contract_level: 3
design_path: "docs/implementation/34-privacy-preserving-aggregates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F71"]
prior_document_sha256: "bf55884d2b07fdc1d0c85582d27fadec3fac979eb072cec4e49b6e9199be4691"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "aed93c37a1cc96143b0b73be6386028c0870aa3b4774b0d8abec78de6c989330"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Privacy-preserving aggregate releases
**Feature F71. Gate G6/experimental, off by default.** Separate approximate analytics publication from exact production reports. Use [NIST SP 800-226](https://csrc.nist.gov/pubs/sp/800/226/final) to review mathematical assumptions, privacy units, composition and implementation hazards. This feature does not anonymize ordinary query output, waive consent or provide a guarantee before independent mathematical, privacy and implementation review.

## Scope and release mechanics
Profile DP0 first qualified workload: fixed authorized population and approved bounded-count or bounded-sum template over a single declared privacy unit (for example subject or account, never assumed to be a row). Set neighboring dataset relation, declared contribution bound per unit, value clamp for sum, allowed groups/windows, intended audience, data epoch and budget owner. Capture private request scope/receipts, not raw inputs, in release metadata. No default epsilon/delta for real data. Synthetic tests use fixture parameters only; deployment must choose parameters/budgets with qualified review. Prefer a vetted finite-precision implementation of the named mechanism; do not hand-roll random samplers or inferring privacy guarantees from research descriptions. No global “anonymous” label.

Authorize template + epoch → build private bounded aggregate → reserve privacy spend atomically across shared audience/threat and overlapping releases → draw sample exactly once with qualified CSPRNG → durably bind released result, final spend and idempotency key → expose sanitized result. Release store only returns the same result for same exact approved release key/parameters; a different group filter, authority or revision is another charged request or explicitly denied. Never publish a fresh sample after response timeout when prior spend/outcome may exist. Recovery replays the durable released value/spend, not a new noise draw. Abort before publication and release/retain reservation only according to proven rules; ambiguous exposure keeps spend reserved conservatively. Accounting formula and library chosen in protected capability review; absent proof returns Unsupported. Broad query frontends cannot route around bounded templates or create reset-budget variants.

Bound contributions before computing noise; restrict group naming based on approved public groups or qualified private selection mechanism, do not leak private cardinality via errors, plans, defaults or exact preview. Debug logs, clipping counts, seed values, exact aggregates and intermediary outputs are protected and never published by default. Leakage from overlapping views, repeated trials, metadata, trusted operator access, join multiplication and different privacy units must be reviewed explicitly. DP releases are labeled approximate and not available as ledger posting inputs or proofs of an exact total. Query-evidence receipt marks the mechanism/profile, privacy-unit declaration, protected dataset epoch or approved public form, formal parameters and omissions; do not recompute by deriving secret randomness.

**Acceptance A-71:** check contribution bounding and privacy-unit grouping under joins, concurrency prevents overspending, repeated identity/timeout returns same sanitized result and original spend, errors do not expose a private group or row. Purposely exceed budget, mutate identity via alternate window and overlap two approved outputs; verify accounting refuses or composes per qualified policy. Independently review math/finite-precision attack surfaces and published operational assumptions; do not mark controlled output safe merely because statistical tests pass.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: Scope and release mechanics | Review section |
| Ownership | L5: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L2: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L5: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L5: literal candidate | Review context |
| Acceptance criteria | L11: literal candidate | Review context |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L5–14, Scope and release mechanics; L6: Profile DP0 first qualified workload: fixed authorized population and approved bounded-count or bounded-sum template over a single declared privacy unit (for example subject or account, never assumed to be a row). Set neighboring dataset relation, declared contribution bound per unit, value clamp for sum, allowed groups/windows, intended audience, data epoch and budget owner. Capture private request scope/receipts, not raw inputs, in release metadata. No default epsilon/delta for real data. Synt […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
