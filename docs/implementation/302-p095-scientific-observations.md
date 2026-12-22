---
document_id: "SDB-DOC-E085455E7B21FFD967AA"
title: "P095 · Scientific observation interchange (SCI-OBS1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/302-p095-scientific-observations"
contract_level: 3
design_path: "docs/implementation/302-p095-scientific-observations.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E085455E7B21FFD967AA-R196-01"]
test_ids: ["TEST-E085455E7B21FFD967AA-881FD940F9","TEST-E085455E7B21FFD967AA-R196-01"]
referenced_requirement_ids: ["F37","F43","F45","P095"]
prior_document_sha256: "cc387399922f1b1a1206d708a481c7b8be7a0c8633c567a65de6fdbfbe4404cb"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae96fbe9af5180d6411330fc2be1c2bfc3192772d435c6d55379aaba32ca5445"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-E085455E7B21FFD967AA-881FD940F9"],"verification":["TEST-E085455E7B21FFD967AA-881FD940F9"]}}
paired_requirement_tests: [{"requirement":"REQ-E085455E7B21FFD967AA-R196-01","test":"TEST-E085455E7B21FFD967AA-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
---

# P095 · Scientific observation interchange (SCI-OBS1)

**Revision 058:** [Scoped design refinement](394-r058-ingestion-time-contract.md); applies only to the named candidate profiles.

**Revision 053:** [Scoped design refinement](358-r053-model-depth-contract.md); applies only to the named candidate profiles.

**Revision 046 refinement:** [Exact scoped decision](311-distributed-and-science-evidence-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F37](features/F37.md) · [F43](features/F43.md) · [F45](features/F45.md) · [Existing owner contract](../../crates/samueldb-model/src/scientific/dataset.contract.md).

## Scope, authority and contract

Version the stream of dataset descriptor, referenced unit and calibration definitions, canonical observations and terminal digest. Scope each key by dataset, source namespace/ID, source epoch and sequence. Bind source event time/reference, original commit coordinate, quantity/unit, uncertainty, calibration and raw artifact digest. Destination assigns a separate commit coordinate. Bounds must contain the value and share dimension; reject unresolved metadata instead of guessing. Derive converted observations with explicit conversion version, preserving originals. Stage until terminal digest, references and policies pass, then publish atomically. Same key plus identical canonical payload is harmless; differing data aborts.

## Acceptance evidence

Fixture: 3/2 m within [7/5,8/5] m imports unchanged twice; same key with 2 m or uncertainty in seconds fails.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Scope, authority and contract | Review section |
| Ownership | L11: Scope, authority and contract | Review section |
| Does not own | L11: Scope, authority and contract | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L15: Acceptance evidence | Review section |
| Testing | L15: Acceptance evidence | Review section |
| Acceptance criteria | L15: Acceptance evidence | Review section |
| Traceability | L13: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-E085455E7B21FFD967AA-881FD940F9 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L12–15, Scope, authority and contract; L14: Version the stream of dataset descriptor, referenced unit and calibration definitions, canonical observations and terminal digest. Scope each key by dataset, source namespace/ID, source epoch and sequence. Bind source event time/reference, original commit coordinate, quantity/unit, uncertainty, calibration and raw artifact digest. Destination assigns a separate commit coordinate. Bounds must contain the value and share dimension; reject unresolved metadata instead of guessing. Derive converted o […]; existing IDs TEST-E085455E7B21FFD967AA-881FD940F9 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–22, Acceptance evidence; L18: Fixture: 3/2 m within [7/5,8/5] m imports unchanged twice; same key with 2 m or uncertainty in seconds fails.; existing IDs TEST-E085455E7B21FFD967AA-881FD940F9 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Positive immutable logical dataset candidate validation over fully supplied finite synthetic observations of homogeneous exact Rational quantity (or narrow exact Integer if declared), one explicitly declared registered synthetic unit/dimension/calibration descriptor and supplied provenance reference. No unit transform: require exact quantity domain, unit identity/version, dimension and calibration context match; do not use Numeric-private UNIT-MEAS-LOCAL1 conversion or create public numeric/Type seam. For each observed value q and explicit uncertainty interval [lo,hi], require lo<=q<=hi under unchanged exact comparator, same typed unit/context for bounds. Missing required interval/ref fails rather than infer zero. Provenance record preserves supplied source dataset/source namespace/identity/epoch/sequence, observed/effective coordinate metadata, original artifact identity/digest as inert supplied metadata, explicit role measured vs simulated vs derived. No receipt or observed fact truth minted. Validate canonical observation keys unique and ordered by registered exact key comparator; same source label with different identity never merges. Complete supplied member list validates against descriptor and declared count; assemble immutable charged candidate with references and positive logical completeness of supplied fixture only. No deterministic fixture generator or digest algorithm/preimage in this branch, no SCI-OBS1 stream framing/import, conversion, calibration inference, source verification or atomic publish. Scope qualifies candidate descriptor/observation acceptance, not scientific validity or data interchange.

Select separate default-off model-sci1-observation-pure Model library branch. Exact unchanged native Model G1-V 13+73 transitive source roles; add only scientific/dataset.rs, scientific/measurement.rs, scientific/provenance.rs, scientific/mod.rs. Normal direct edges still types/schema/catalog/core/error; no direct numeric, new provider, transaction, external/build/dev or new target. Exact selected owner role inventory registered separately; actual build NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [dataset.contract.md](../../crates/samueldb-model/src/scientific/dataset.contract.md) · [measurement.contract.md](../../crates/samueldb-model/src/scientific/measurement.contract.md) · [provenance.contract.md](../../crates/samueldb-model/src/scientific/provenance.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/scientific/mod.contract.md) · [311-distributed-and-science-evidence-reconciliation.md](311-distributed-and-science-evidence-reconciliation.md).

**REQ-E085455E7B21FFD967AA-R196-01.** The MODEL-SCI1-observation-pure helper MUST implement exact positive fixture behavior and preserve source identity, provenance and effect boundaries.

**TEST-E085455E7B21FFD967AA-R196-01 (NotRun; verifies REQ-E085455E7B21FFD967AA-R196-01).** Fixture units m@v1 quantity 3/2 within [7/5,8/5] same context, source S epoch1 seq7 and measured role. Candidate immutable valid; quantity2 outside interval, sec context or duplicate source key refuses. Measured and simulated equal values keep different provenance tags; record cannot imply calibration or verified digest. Governing profile compares complete immutable artifact and all negative controls. NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
