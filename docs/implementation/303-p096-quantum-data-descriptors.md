---
document_id: "SDB-DOC-D86782BECD282FEE96A3"
title: "P096 · Quantum experiment data descriptors (QDATA1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/303-p096-quantum-data-descriptors"
contract_level: 3
design_path: "docs/implementation/303-p096-quantum-data-descriptors.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D86782BECD282FEE96A3-R196-01"]
test_ids: ["TEST-D86782BECD282FEE96A3-F2FAF05352","TEST-D86782BECD282FEE96A3-R196-01"]
referenced_requirement_ids: ["F43","F57","P096"]
prior_document_sha256: "7a98f401e69df4df2d59ce05955b49e48fda2fc0e13254589dff7e81798af70c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7a6ab65fbc8530d2802fd637b7b09f9b8142a26b59ef289aeb4ddd2fcffd9b88"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-D86782BECD282FEE96A3-F2FAF05352"],"verification":["TEST-D86782BECD282FEE96A3-F2FAF05352"]}}
paired_requirement_tests: [{"requirement":"REQ-D86782BECD282FEE96A3-R196-01","test":"TEST-D86782BECD282FEE96A3-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-QDATA1-histogram-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
---

# P096 · Quantum experiment data descriptors (QDATA1)

**Revision 045 · candidate design, not an implementation.** [F43](features/F43.md) · [F57](features/F57.md) · [Existing owner contract](../../crates/samueldb-model/src/interoperability.contract.md).

## Scope, authority and contract

An immutable scoped experiment revision binds format, ordered unique logical wire IDs, outcome encoding and exact shot count. Profile supports measured bit-string histograms; each bin uses ASCII 0/1 and width equals wire count, first character corresponding to first wire. Bin order is bytewise ascending; reject duplicate bins, nonpositive counts, or mismatch between arbitrary-precision sum and nonnegative shot total. Preserve provenance and optional original bytes/digest; opaque unsupported formats make no typed capability claim. Atomic publication binds checked descriptor/digest and cancellation leaves no revision. These values are inert experimental data, not device control.

## Acceptance evidence

Fixture: wires [a,b], bins {"01":2,"10":1} yield a=0,b=1 twice; declaring four shots fails.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope, authority and contract | Review section |
| Ownership | L5: Scope, authority and contract | Review section |
| Does not own | L5: Scope, authority and contract | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: Acceptance evidence | Review section |
| Testing | L9: Acceptance evidence | Review section |
| Acceptance criteria | L9: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D86782BECD282FEE96A3-F2FAF05352 | 9 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–9, Scope, authority and contract; L8: An immutable scoped experiment revision binds format, ordered unique logical wire IDs, outcome encoding and exact shot count. Profile supports measured bit-string histograms; each bin uses ASCII 0/1 and width equals wire count, first character corresponding to first wire. Bin order is bytewise ascending; reject duplicate bins, nonpositive counts, or mismatch between arbitrary-precision sum and nonnegative shot total. Preserve provenance and optional original bytes/digest; opaque unsupported form […]; existing IDs TEST-D86782BECD282FEE96A3-F2FAF05352 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L10–16, Acceptance evidence; L12: Fixture: wires [a,b], bins {"01":2,"10":1} yield a=0,b=1 twice; declaring four shots fails.; existing IDs TEST-D86782BECD282FEE96A3-F2FAF05352 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Positive inert bit-string histogram validation under exact supplied immutable experiment descriptor with ordered unique logical fixture wire IDs, exact recorded revision/source-provenance reference and nonnegative arbitrary-precision Integer stated shot count. Each complete bin key is ASCII 0 or 1 byte sequence exactly width=wire count (first byte corresponds to first declared wire), positive exact Integer count. Initial narrow width positive and admitted; no generic quantum execution or opaque unsupported data conversion. Ordered bins strict raw ASCII byte lexicographic, reject duplicates or unordered noncanonical input rather than repair. Sum all counts with original exact owner Integer arithmetic under paid limb/work budget and compare exact sum to stated total; zero shots permits empty bin set. Keep exact descriptor wire order and supplied provenance identity, do not assign outcome to reordered wires; return immutable checked histogram candidate not physical measurement proof or apparatus information. No hash authenticity, circuit synthesis, device/simulator/control, artifact load or commit. No BLOB/wire representation changes.

Select separate default-off model-qdata1-histogram-pure Model library branch. Exact unchanged native Model G1-V 13+73 transitive source roles; add only interoperability.rs. Normal direct edges still types/schema/catalog/core/error; no direct numeric, new provider, transaction, external/build/dev or new target. Exact selected owner role inventory registered separately; actual build NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [interoperability.contract.md](../../crates/samueldb-model/src/interoperability.contract.md).

**REQ-D86782BECD282FEE96A3-R196-01.** The MODEL-QDATA1-histogram-pure helper MUST implement exact positive fixture behavior and preserve source identity, provenance and effect boundaries.

**TEST-D86782BECD282FEE96A3-R196-01 (NotRun; verifies REQ-D86782BECD282FEE96A3-R196-01).** Wires [a,b], bins 01:2,10:1 total3 yield a0,b1 twice and a1,b0 once. Total4, key width1, duplicate01, invalid ASCII or duplicate wire reject. Empty bins total0 valid. Governing profile compares complete immutable artifact and all negative controls. NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-QDATA1-histogram-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
