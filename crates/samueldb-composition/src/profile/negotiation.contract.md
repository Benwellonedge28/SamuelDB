---
document_id: "SDB-DOC-8C60C0E4E5FA521C5EA5"
title: "Contract: crates/samueldb-composition/src/profile/negotiation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/src/profile/negotiation.rs"
contract_level: 4
design_path: "crates/samueldb-composition/src/profile/negotiation.contract.md"
implementation_path: "crates/samueldb-composition/src/profile/negotiation.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8C60C0E4E5FA521C5EA5-R152-01","REQ-8C60C0E4E5FA521C5EA5-R152-02","REQ-8C60C0E4E5FA521C5EA5-R160-01","REQ-8C60C0E4E5FA521C5EA5-R235-01"]
test_ids: ["TEST-8C60C0E4E5FA521C5EA5-A598AE4C71","TEST-8C60C0E4E5FA521C5EA5-2785C312E5","TEST-8C60C0E4E5FA521C5EA5-R152-01","TEST-8C60C0E4E5FA521C5EA5-R152-02","TEST-8C60C0E4E5FA521C5EA5-R160-01","TEST-8C60C0E4E5FA521C5EA5-R235-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "e65b4914586e8a0f99d6703761c04952b6bfdcc89117b359bf2a5f6dadd7b2eb"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "61513278827c8915aac4ecfce86286003d327854f237fe3c71fd7ea9a0b484a9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-8C60C0E4E5FA521C5EA5-2785C312E5"],"verification":["TEST-8C60C0E4E5FA521C5EA5-2785C312E5"]}}
paired_requirement_tests: [{"requirement":"REQ-8C60C0E4E5FA521C5EA5-R152-01","test":"TEST-8C60C0E4E5FA521C5EA5-R152-01","status":"NotRun"},{"requirement":"REQ-8C60C0E4E5FA521C5EA5-R152-02","test":"TEST-8C60C0E4E5FA521C5EA5-R152-02","status":"NotRun"},{"requirement":"REQ-8C60C0E4E5FA521C5EA5-R160-01","test":"TEST-8C60C0E4E5FA521C5EA5-R160-01","status":"NotRun"},{"requirement":"REQ-8C60C0E4E5FA521C5EA5-R235-01","test":"TEST-8C60C0E4E5FA521C5EA5-R235-01","status":"NotRun"}]
---

# Contract: crates/samueldb-composition/src/profile/negotiation.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: composition. [Crate design](../../../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
plan(ProfileRequest, approved registry snapshot, BoundProviderSet).

## Behavior and failure contract
Resolve all required capabilities at one pinned revision; optional skips are reported, duplicates or ambiguous matches refuse, and plan is sealed to profile, scope and version.

## Required verification
Order permutations give same plan or same ambiguity; stale config epoch cannot construct. Do not return success on an unsupported mode or when evidence is missing.

## Sealed profile wiring and provider boundaries (R080)

Enumerate complete eligible bundles at the pinned revision, reject ambiguous required selections without explicit policy resolution, and never combine individually eligible components from incompatible bundles. Consume configuration, registry and provider identity generations together at activation. Fixture: two provider combinations conflict on durability evidence; mixed roles cannot satisfy the mandatory contract.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-039](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-039), [M05-040](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-040), [M06-015](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-015), [M56-022](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-022), [M57-029](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-029).

Negotiate observable semantics before choosing an eligible physical provider. A different CPU, operating system or storage adapter may affect eligibility and performance but cannot weaken exactness; absent parity proof refuses the requested bundle. Swap qualified identical logical providers in the reference fixture and require identical typed result, outcome and earned durability.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SelectQualifiedAssembly validates exact scoped configuration, registry and provider fingerprints before comparing eligible bundles. Keep rejection explanation separate from provider-private facts. Given codec+durability candidate A and weaker bundle B, a policy demanding protection that neither qualifies yields Unsupported; mixing A's proof with B's handle cannot pass.

## Paired interface R091 · M02

[Integration rule M02](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m02) · [Counterpart](../../../../crates/samueldb-platform/src/provider.contract.md).

M02 consumer of platform/src/provider: pin exact candidate handle/role plus authorized dossier, reject post-selection substitutions and compare all required roles together before activation. Fixture valid read provider with wrong medium plus individually valid writable provider on another incompatible scoped tuple yields no mixed durable bundle, and any owned candidates are released without touching adopted resources.

## Paired interface R093 · R08

[Integration rule R08](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r08) · [Counterpart](../../../../crates/samueldb-platform/src/capabilities.contract.md).

R08 consumer paired with platform/src/capabilities: resolve one coherent requested tuple before ownership, distinguishing optional capability absence from required unsupported configuration. If independent worker scheduling proof is missing, refuse requested exact parallel profile; only run a separately requested permitted reference. Staging alone creates no ordinary Ready; retain explicit diagnostics without substituting external runtime or unsafe provider.

## Implementation acceptance R096-ROOT-07

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C07. Bundles A and B each have a different required part of a named durable profile but no one coherent combination. Do not merge feature labels and report Ready. With separately qualified single cohesive C, evidence for required roles and generation admits candidate only; advance generation before activation and require refusal. Count zero logical effects in all negotiation-only cases.

## End-to-end schedule R099-T01-2

[Implementation schedule T01](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t01) · [Step 1](../../../../crates/samueldb-platform/src/capabilities.contract.md#end-to-end-schedule-r099-t01-1) · [Step 3](../../../../crates/samueldb-composition/src/readiness.contract.md#end-to-end-schedule-r099-t01-3). Documentary acceptance only; not executed.

T01 · Step 2 of 3. Request explicit D1C with expected profile and host state. H fails because required barrier proof is missing; do not combine H discovery with H2's dossier or fallback to local volatile. Positive H2 can produce inert sealed candidate for exact deployment generation, then suspend before adoption. Expose matched tuple, qualified provider and required proof; release all losing provisional grants.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R099-T01 record the requested named profile, independently collected capability/proof kinds, source instance tuple, and the exact generation used for negotiation. Use a call-counting test factory outside negotiation to show that mixing H observations with H2's durability dossier cannot create a candidate or start a factory. Block sign-off if optional feature discovery is indistinguishable from required proof.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take the profile owner's frozen named demand and the platform owners' independently witnessed evidence kinds for one exact instance and generation. Compute the admitted intersection first, then allow the assembly factory to see only that qualified result. Mixed durability dossiers, omitted required evidence or incompatible scope stop before factory entry with no optional-to-required substitution.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A current exact requested tuple with all required qualified capabilities can hand off a private negotiated plan, not a Ready instance. An advertised provider fact without its matching durable proof, or an unsupported mandatory request, refuses before building. Optional misses remain absent, not auto-enabled; only renegotiation from current same-target inputs can retry, and no volatile fallback follows a failed durable request.

## Master clause reconciliation R118 M14-046

[Pinned master clause M14-046](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L756-L756) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-046). Reviewed-partial; design only, runtime NotRun.

Accept a named explicit consistency tuple only against the actually qualified per-profile proof; list optional misses separately. A request for stronger or unspecified behavior cannot be made successful via default mode, opaque negotiation, caller guess or another provider's evidence. Negotiated plan remains inert until its own generation and activation boundary are validated.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

G1-V release requires explicit selection and exact mandatory validation with unsupported flags refused before any backend opening. A stale or mismatched synthetic durable tuple has its own refusal path and cannot silently recover with G1-V. Recheck current host/engine qualification rather than reusing a previously accepted plan after generation changes.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Negotiation may combine scoped registry and platform proof with validated configuration, not directly import provider implementations to test and substitute them. Only matching current qualified facts can form an inert plan. Ambiguous provider or unavailable evidence refuses selection before factory power; it never promotes current health to a passed profile.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-W06: Offer a compatible explicitly requested profile alongside a higher edition with an unavailable mandatory feature. Only the explicitly admitted option may win under the owning negotiation rule; a higher edition must not silently turn off a required invariant. Preserve requested and effective guarantees plus rejection reason for the unusable edition.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L60: Build prerequisites and handoff R110 | Review section |
| Data model | L22: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L24: Implementation handoff R087 | Review section |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L34: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L66: Failure decisions R113 | Review section |
| Serialization | L28: literal candidate | Review context |
| Compatibility | L78: Release qualification relevance R123 | Review section |
| Observability | L54: Implementation sign-off evidence R103 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L42: Implementation acceptance R096-ROOT-07 | Review section |
| Traceability | L18: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8C60C0E4E5FA521C5EA5-A598AE4C71 | 54 | evidence_group |
| TEST-8C60C0E4E5FA521C5EA5-2785C312E5 | 90 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R087; L29: SelectQualifiedAssembly validates exact scoped configuration, registry and provider fingerprints before comparing eligible bundles. Keep rejection explanation separate from provider-private facts. Given codec+durability candidate A and weaker bundle B, a policy demanding protection that neither qualifies yields Unsupported; mixing A's proof with B's handle cannot pass. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L85–90, Dependency and authority boundary R128; L89: Negotiation may combine scoped registry and platform proof with validated configuration, not directly import provider implementations to test and substitute them. Only matching current qualified facts can form an inert plan. Ambiguous provider or unavailable evidence refuses selection before factory power; it never promotes current health to a passed profile.; existing IDs TEST-8C60C0E4E5FA521C5EA5-2785C312E5 | Review applicability and completeness |
| Failure/recovery | L67–72, Failure decisions R113; L71: A current exact requested tuple with all required qualified capabilities can hand off a private negotiated plan, not a Ready instance. An advertised provider fact without its matching durable proof, or an unsupported mandatory request, refuses before building. Optional misses remain absent, not auto-enabled; only renegotiation from current same-target inputs can retry, and no volatile fallback follows a failed durable request. | Review applicability and completeness |
| Acceptance evidence | L91–97, Implementation evidence packet R134; L95: R134-W06: Offer a compatible explicitly requested profile alongside a higher edition with an unavailable mandatory feature. Only the explicitly admitted option may win under the owning negotiation rule; a higher edition must not silently turn off a required invariant. Preserve requested and effective guarantees plus rejection reason for the unusable edition.; existing IDs TEST-8C60C0E4E5FA521C5EA5-2785C312E5 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Resolve a requested capability set into one coherent pinned configuration, registry, scope and provider bundle; return an inert plan or typed ambiguity/refusal before core lifecycle construction.

Related controlling paths: [composition.md](../../../../docs/implementation/crates/composition.md) · [provider.contract.md](../../../samueldb-platform/src/provider.contract.md) · [capabilities.contract.md](../../../samueldb-platform/src/capabilities.contract.md) · [readiness.contract.md](../readiness.contract.md).


**REQ-8C60C0E4E5FA521C5EA5-R152-01.** Negotiation MUST evaluate optional capability evidence within the chosen coherent bundle, and MUST NOT relabel a missing mandatory role as an optional skip to produce an otherwise valid plan.

**TEST-8C60C0E4E5FA521C5EA5-R152-01 (NotRun; verifies REQ-8C60C0E4E5FA521C5EA5-R152-01).** NotRun: request required durable publication and optional acceleration; candidate A supports only acceleration, candidate B lacks the required publication proof; verify both discovery-order permutations refuse rather than emit a reduced profile.

**REQ-8C60C0E4E5FA521C5EA5-R152-02.** Negotiation MUST bind the selected role evidence to the exact provider identity and generation used in the plan; rejected candidate cleanup MUST exclude already adopted external handles.

**TEST-8C60C0E4E5FA521C5EA5-R152-02 (NotRun; verifies REQ-8C60C0E4E5FA521C5EA5-R152-02).** NotRun: construct candidate plan from a valid scoped provider then replace only its registry generation before sealing; require stale refusal and ensure a separately adopted provider held by another assembly is not released.

**Applicability:** Selection does not establish writer custody, persistence, recovery, listener readiness or application transaction authority. Platform supplies qualification and core owns lifecycle.

**Open before D4:** Concrete tie-resolution mechanism, Rust handle types and host qualification dossier remain to be implemented and measured under the approved dependency ceiling.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Select only an explicitly requested D1C-ID1 candidate with graph identity and coherent qualified mandatory role offer, never best-effort D1C mode 2 conversion. Missing provider/graph evidence blocks. The mode-3 reservation feature is an owner evidence requirement, not a new composition authority or direct edge.

Controlling design references: [mod.contract.md](mod.contract.md) · [provider_set.contract.md](../ports/provider_set.contract.md) · [Cargo.toml.contract.md](../../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../../examples/embedded/Cargo.toml.contract.md).

**REQ-8C60C0E4E5FA521C5EA5-R160-01.** MUST refuse incomplete or wrong-mode offers rather than downgrade an explicit D1C-ID1 request.

**TEST-8C60C0E4E5FA521C5EA5-R160-01 (NotRun; verifies REQ-8C60C0E4E5FA521C5EA5-R160-01).** Proposed NotRun: two inert offers carry mode-2 support and a detached mode-3 metadata descriptor respectively; neither constitutes the full current mode-3 offer.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — Current exact Registry and Core context selection

**REQ-8C60C0E4E5FA521C5EA5-R235-01.** Select D1cId1 only using fresh actual owner view; delegate required version/role/descriptor and grant checks to existing Core DurableOpenContext::validate. No fallback or new provider qualification.

**TEST-8C60C0E4E5FA521C5EA5-R235-01 (NotRun; verifies REQ-8C60C0E4E5FA521C5EA5-R235-01).** Actual active Registry mode3 exact offer accepted, G1V request unsupported, retired generation lacks eligible current offer.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
