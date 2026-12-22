---
document_id: "SDB-DOC-A865A95D4145F02B1DB7"
title: "M08 subdesign: probability-distribution types and deterministic queries"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M08-probability-distributions"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M08-probability-distributions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-A865A95D4145F02B1DB7-E1F46BF1B7"]
referenced_requirement_ids: []
prior_document_sha256: "fd73d812891ecea4c05f855d5aa2db6744610f0ec5c78dee1da67dbd6e7e2720"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d0a0d46cc8aa756098cf541572561a94d535365603a2565bceb9df81e22d9349"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-A865A95D4145F02B1DB7-E1F46BF1B7"]}}
---

# M08 subdesign: probability-distribution types and deterministic queries

**Revision 047:** [Scoped design refinement](../318-r047-model-canonical-and-exact-semantics.md); this takes precedence for its named first profiles only.

**Master source:** §8.3 probability distributions, §10 scientific numeric semantics. **Owners:** types, numeric, scientific model, canonical encoding and query. **Gate:** optional G6 after exact rational, extensional type registration and verified exports. Does not treat scientific probability data as a differential-privacy mechanism, external AI execution or accounting authority. [Safe Rust](../52-safe-rust-and-contract-governance.md) and [exact numeric semantics](../05-numeric-algorithms.md) remain mandatory. Reuse existing types, numeric, scientific model and query contracts.

## Data and interfaces
DistributionDescriptor: registered type ID/version, support domain/comparator, kind, parameter schema/tags, exactness contract, authorized provenance, unit/context, optional codec/operator capability. Initial executable profile: finite categorical on a declared typed domain; explicit support entries with canonical keys and exact nonnegative rational masses; total exactly 1 under rational semantics. Zero-mass entries are omitted in canonical normalized form; reject or explicitly normalize according to chosen constructor mode, not behind a hidden rounding step. Constructors return VerifiedDistribution or invalid/over-budget. No ambient float or guessed tolerance for exact normalization. Store declaration and empirical observation sources separately; no implied claims about fit or future data. Continuous named families and mixtures reserve versioned registered descriptors, with explicit parameter domain/normalization/precision and proof once separately qualified; no silent handling today. Unknown registered type may be preserved in opaque qualified transport; cannot be queried or silently coerced.

Operations: Validate, ProbabilityOf, CumulativeAt for qualified ordered support, Expectation for typed numeric support, CompareCanonical for same profile, and optional SampleObserved or SampleDeterministic(seed, generator version, scoped budget). Outside support probability is exact zero iff valid support type. CumulativeAt includes mass at query boundary and rejects unordered domains. Expectation sums exact support × mass under budget; range/units must be commensurate. No general order of unrelated distributions; canonical fingerprint/equality does not assert mathematical equivalence beyond declared representation. Sampling is separate from proof or equality. If sampling qualifies, use vetted unbiased discrete selection over exact cumulative integer weights, with named deterministic generator/testing profile for reproducible synthetic analysis, no cryptographic or privacy claim from a test seed. Nonreproducible observations record provenance, and materialized transaction effects do not resample during replay. Unsupported continuous integration remains typed Unsupported, not hidden approximation.

## Canonical encoding and budget
Use CV1 registered extension value + versioned typed descriptor, stable support order by canonical key bytes (separate ordered query comparator), checked support count, reduced rational encoding, and declarative provenance. Duplicate canonical keys reject in strict constructor; an explicit aggregate constructor may combine entries exactly under reviewed profile. Bind operator/query artifacts to scope and type context. Reserve support scans, rational component growth, optional common denominator size and temporary storage before materialization. Enforce tenant and archive policy even on incomplete/anonymized derived summaries; outputs can reveal source data. Do not silently broaden access by calling summary a distribution.

## Acceptance
- PMF {(0,1/3),(1,2/3)} sums to exactly 1, CDF(0)=1/3, E=2/3, P(9)=0. Canonical bytes and round-trip preserve rational context without binary rounding.
- Reject negative mass, sum=4/3, duplicate labels under strict mode, and unit-incompatible expectation. Unordered categorical CDF returns Unsupported.
- Opposite input row order gives same canonical fingerprint. Different comparator or descriptor revision requires qualified explicit conversion.
- Force huge exact rational denominator common-factor budget, verify controlled ResourceExhausted and no partial stored result. Carry optional unsupported family opaquely in authorized export and reject evaluation. Loses no mass or precision by fallback.

Reference: [NIST probability-distribution handbook](https://www.itl.nist.gov/div898/handbook/eda/section3/eda36.htm) for conventional family definitions; separate qualified formulas and routines are required for additional families.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Scope | L8: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | L13: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L1: M08 subdesign: probability-distribution types and deterministic queries | Review section |
| Interfaces | L7: Data and interfaces | Review section |
| Behaviour | L8: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L8: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L12: Canonical encoding and budget | Review section |
| Security | L5: literal candidate | Review context |
| Privacy | L5: literal candidate | Review context |
| Errors | L8: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L13: literal candidate | Review context |
| Serialization | L12: Canonical encoding and budget | Review section |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | L5: literal candidate | Review context |
| Configuration | L8: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L7: Data and interfaces | Review section |
| Compliance | L5: literal candidate | Review context |
| Testing | L15: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L15: Acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L10: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | L18: literal candidate | Review context |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-A865A95D4145F02B1DB7-E1F46BF1B7 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–12, Data and interfaces; L9: DistributionDescriptor: registered type ID/version, support domain/comparator, kind, parameter schema/tags, exactness contract, authorized provenance, unit/context, optional codec/operator capability. Initial executable profile: finite categorical on a declared typed domain; explicit support entries with canonical keys and exact nonnegative rational masses; total exactly 1 under rational semantics. Zero-mass entries are omitted in canonical normalized form; reject or explicitly normalize accordi […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–24, Acceptance; L17: - PMF {(0,1/3),(1,2/3)} sums to exactly 1, CDF(0)=1/3, E=2/3, P(9)=0. Canonical bytes and round-trip preserve rational context without binary rounding.; existing IDs TEST-A865A95D4145F02B1DB7-E1F46BF1B7 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
