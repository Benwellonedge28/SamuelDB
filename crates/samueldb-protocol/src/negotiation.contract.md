---
document_id: "SDB-DOC-A8548607156470452A23"
title: "Rust contract: crates/samueldb-protocol/src/negotiation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/negotiation.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/negotiation.contract.md"
implementation_path: "crates/samueldb-protocol/src/negotiation.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A8548607156470452A23-9E73E878F3","REQ-A8548607156470452A23-53D0C7ED15","REQ-A8548607156470452A23-R154-01","REQ-A8548607156470452A23-R154-02","REQ-A8548607156470452A23-R193-01","REQ-A8548607156470452A23-R194-01","REQ-A8548607156470452A23-R195-01","REQ-A8548607156470452A23-R233-01"]
test_ids: ["TEST-A8548607156470452A23-2B1D6194EB","TEST-A8548607156470452A23-34388968DE","TEST-A8548607156470452A23-AB7845C4C1","TEST-A8548607156470452A23-R154-01","TEST-A8548607156470452A23-R154-02","TEST-A8548607156470452A23-R193-01","TEST-A8548607156470452A23-R194-01","TEST-A8548607156470452A23-R195-01","TEST-A8548607156470452A23-R233-01"]
referenced_requirement_ids: ["F24","F25","F54","P099"]
prior_document_sha256: "cca99518e507804edd49bc28ba0ca8ffff918f8ec63b59e4f07b149d38e43002"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "43059d652804579c23733efbc4fc6dd84f55c430551789d8b6fc63a45491ad3f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A8548607156470452A23-9E73E878F3","REQ-A8548607156470452A23-53D0C7ED15"],"dependency":["TEST-A8548607156470452A23-AB7845C4C1"],"verification":["TEST-A8548607156470452A23-AB7845C4C1"]}}
paired_requirement_tests: [{"requirement":"REQ-A8548607156470452A23-R154-01","test":"TEST-A8548607156470452A23-R154-01","status":"NotRun"},{"requirement":"REQ-A8548607156470452A23-R154-02","test":"TEST-A8548607156470452A23-R154-02","status":"NotRun"},{"requirement":"REQ-A8548607156470452A23-R193-01","test":"TEST-A8548607156470452A23-R193-01","status":"NotRun"},{"requirement":"REQ-A8548607156470452A23-R194-01","test":"TEST-A8548607156470452A23-R194-01","status":"NotRun"},{"requirement":"REQ-A8548607156470452A23-R195-01","test":"TEST-A8548607156470452A23-R195-01","status":"NotRun"},{"requirement":"REQ-A8548607156470452A23-R233-01","test":"TEST-A8548607156470452A23-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Whole-bundle registry and admissible protected adapter selection remain open."}
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
approved_design_scopes: ["W1-INERT0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-protocol/src/negotiation.rs

**Revision 039 controlling candidate overlay:** [Profile decision](../../../docs/implementation/184-w1-capability-negotiation.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/negotiation.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Offered/supported major/minor, feature and bounds sets → explicit selected tuple or refusal reason

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Never infer parity from transport or binary; intersect supported versions/features, preserve mandatory flags, bind limits for lifespan and signal explicit transition for new requests, not midflight weakening.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
VersionIncompatible; RequiredFeatureMissing; ProfileUnavailable.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Required exact streaming absent on alternate transport; refuse without REST fallback; agreed byte and batch bounds remain independent.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Bounded frames and exact transport grants (R079)

Bound offer count/shape and reject divergent duplicate IDs. Admit intersection of whole compatible bundles, not pooling X from (R1,X) with Y/version from another offered tuple.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M27-014](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m27-014), [M29-009](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-009).

External driver qualification requires an exact supported interface tuple plus mandatory capability set proved by conformance on both endpoints. Version overlap without typed exact-value or terminal outcome support does not qualify an SDK for those paths. A transport provider cannot replace the decision/error contract.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**SelectExactOffer(peer offers, approved local bundles, effective host limits) → one pre-auth offer or unsupported.** Evaluate required semantics jointly, then intersect limits within the chosen bundle. Overlapping individual features without one qualified whole bundle fails before authenticated work; successful selection yields no tenant grant and holding it does not authorize dispatch.

## Paired interface R091 · K03

[Integration rule K03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k03) · [Counterpart](../../../crates/samueldb-protocol/src/version.contract.md).

**K03 consumer ← Protocol Version (crates/samueldb-protocol/src/version.rs).** Intersect peer offers with QualifiedWireTuples and session ceilings, preserving per-bundle requirements before proposing one pre-auth choice. Peer offering only v2/A refuses before admission despite both components being recognized individually; no allocation of operation grants.

## Implementation acceptance R094-OPS-14

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**WIRE-A02.** Approved complete bundles v1/A and v2/B: peer offering v2/B plus absent optional O reaches negotiated pre-auth bundle with O disabled; peer offering only v2/A fails mandatory intersection. Count zero application operations for either until independent session authentication/admission.

## End-to-end schedule R099-O01-2

[Implementation schedule O01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o01) · [Step 1](../../../crates/samueldb-protocol/src/version.contract.md#end-to-end-schedule-r099-o01-1) · [Step 3](../../../crates/samueldb-protocol/src/message.contract.md#end-to-end-schedule-r099-o01-3). Documentary acceptance only; not executed.

**O01 · Limit candidate.** Constrain the selected exact tuple to compatible required features and the smaller negotiated resource ceilings. Both peers supporting v2/B can create one pre-auth offer, not a ready session. If one mandatory feature is absent, stop at negotiation and retain no application credit reservation.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Negotiation sign-off.** Record exact approved local offers, peer tuple and chosen finite limits under optional W1 fixture. Remove one mandatory feature or offer only a version/codec splice with no whole tuple; actual session owner must record zero authenticated application grants and zero requests. Chosen pre-auth envelope is not feature activation or login evidence.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Bind exact wire suites from already qualified composition capability evidence and local limits; select one whole compatible tuple before creating pre-auth Handshake state. Deliver only negotiation result to session/authentication owner, with no verified principal embedded. Unknown mandatory capability or tuple mismatch is Unsupported rather than version splicing, anonymous mode or profile activation.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Required feature absent from every whole approved tuple refuses before ready session or application credit, freeing offered-plan buffers. Correctly negotiated tuple but failed independent scope authentication still yields no application context. Retry with exact supported capabilities and verified binding, not mixed component negotiation, plaintext or anonymous downgrade.

## Master clause reconciliation R117 M27-014

[Pinned master clause M27-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1217-L1217) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m27-014). Reviewed-partial; design only, runtime NotRun.

A later foreign-language SDK consumer needs a stable admitted tuple and approved independent driver conformance at the requested capability, not merely one overlapping field or successful connection. Keep required versus optional extensions separate, including exact values and terminal distinctions. Unknown required semantics refuses before application state; optional absence leaves only documented narrower capabilities.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional W1 bundle selection requires exact version/codec/required features and scoped transport evidence from the qualified composition, separate from G1-V. Synthetic byte round trip is not peer qualification. If no fully proven tuple, advertise no compatible route or pre-auth choice and do not splice fields, fall back to anonymous or force endpoint startup.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Consume externally supplied qualified capabilities and current limits via existing core/resource/protocol interfaces, with no direct registry activation, security authorization or platform fallback. Selection produces inert pre-auth tuple only. Missing capability refuses instead of opening weaker transport, installing provider or constructing opaque PrincipalContext.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**W1 negotiation worksheet.** Local and peer offers share one independently listed qualified registered tuple and differ in optional features and bound; capture exact chosen common capabilities and lower resource ceiling, with still-pre-auth state. Remove mandatory feature or offer a splice of approved components without a qualified whole combination and require terminal refusal with zero authenticated owner operations. Preserve policy and offered tuple identities.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-006

**W1 tuple exact.**

- **Input and exact expected result:** A peer requesting required exact Decimal coefficient 123450 with qualifier scale 4 can enter only a jointly qualified W1 tuple supporting the carrier; expected projection retains 12.3450 semantics, never host float or erased required qualifier.
- **Scope, failure and reviewer evidence:** If peers overlap in version but not that required carrier profile, fail offer without terminal result or authenticated scope; optional capability remains absent. Retain effective profile/limits and zero W1 operation admission.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | L55: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R123 | Review section |
| Observability | L63: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A8548607156470452A23-9E73E878F3 | 14 | requirement_group |
| REQ-A8548607156470452A23-53D0C7ED15 | 19 | requirement_group |
| TEST-A8548607156470452A23-2B1D6194EB | 24 | evidence_group |
| TEST-A8548607156470452A23-34388968DE | 63 | evidence_group |
| TEST-A8548607156470452A23-AB7845C4C1 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R087; L44: **SelectExactOffer(peer offers, approved local bundles, effective host limits) → one pre-auth offer or unsupported.** Evaluate required semantics jointly, then intersect limits within the chosen bundle. Overlapping individual features without one qualified whole bundle fails before authenticated work; successful selection yields no tenant grant and holding it does not authorize dispatch. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Never infer parity from transport or binary; intersect supported versions/features, preserve mandatory flags, bind limits for lifespan and signal explicit transition for new requests, not midflight weakening.; existing IDs REQ-A8548607156470452A23-9E73E878F3, REQ-A8548607156470452A23-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R127; L98: **Dependency/authority guard:** Consume externally supplied qualified capabilities and current limits via existing core/resource/protocol interfaces, with no direct registry activation, security authorization or platform fallback. Selection produces inert pre-auth tuple only. Missing capability refuses instead of opening weaker transport, installing provider or constructing opaque PrincipalContext.; existing IDs TEST-A8548607156470452A23-AB7845C4C1 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: **Failure decisions:** Required feature absent from every whole approved tuple refuses before ready session or application credit, freeing offered-plan buffers. Correctly negotiated tuple but failed independent scope authentication still yields no application context. Retry with exact supported capabilities and verified binding, not mixed component negotiation, plaintext or anonymous downgrade. | Review applicability and completeness |
| Acceptance evidence | L100–105, Implementation evidence packet R132; L104: **W1 negotiation worksheet.** Local and peer offers share one independently listed qualified registered tuple and differ in optional features and bound; capture exact chosen common capabilities and lower resource ceiling, with still-pre-auth state. Remove mandatory feature or offer a splice of approved components without a qualified whole combination and require terminal refusal with zero authenticated owner operations. Preserve policy and offered tuple identities.; existing IDs TEST-A8548607156470452A23-AB7845C4C1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A8548607156470452A23-9E73E878F3, REQ-A8548607156470452A23-53D0C7ED15 and existing verification identifiers TEST-A8548607156470452A23-AB7845C4C1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Offered and supported wire/profile bundles yield explicit chosen tuple and independent limits.

Controlling and related design paths: [protocol.md](../../../docs/implementation/crates/protocol.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md).

### Normative behaviour and paired acceptance

**REQ-A8548607156470452A23-R154-01.** MUST select a complete compatible offered bundle preserving required flags, not synthesize a bundle from incompatible offers

**TEST-A8548607156470452A23-R154-01 (NotRun; verifies REQ-A8548607156470452A23-R154-01).** NotRun: offer two bundles individually lacking one requirement but union would satisfy; assert RequiredFeatureMissing rather than mixed choice

**REQ-A8548607156470452A23-R154-02.** MUST pin negotiated byte and batch bounds independently for the session, refusing mid-flight downgrade to weaker semantics

**TEST-A8548607156470452A23-R154-02 (NotRun; verifies REQ-A8548607156470452A23-R154-02).** NotRun: start exact stream with bound 128 bytes and 2 batches, propose midstream relaxed semantics; assert original profile and independent limits retained

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Select whole registered bundle compatible with both peers' required semantics, local qualified capability and resource grants before freezing tuple. Optional unknown semantics omitted, required unknown refuses; effective limits cannot exceed either side. Do not change chosen tuple mid-request due to refreshed settings.

Readiness: targeted design refinement only. Whole-bundle registry and admissible protected adapter selection remain open. No activation or implementation conformance is claimed.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**REQ-A8548607156470452A23-R193-01.** Negotiation MUST reject nonempty individual-feature intersections that do not form one admitted supported bundle.

**TEST-A8548607156470452A23-R193-01 (NotRun; verifies REQ-A8548607156470452A23-R193-01).** Peer requires feature X with version 2; local only v1+X and v2+Y. No v2+X manufactured; repeated Hello cannot amend an active binding.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Whole-bundle registry and admissible protected adapter selection remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

ChooseFixtureBundle is independent of frame inspection and receives immutable synthetic local/remote typed offers, complete sorted unique registered bundle rows and host cap. Validate local, peer, then all registry rows before selection. For every offer validate closed interval and strictly increasing unique disjoint required/optional feature lists; for each registry row strict version order and strict feature order. FeatureKey u32 labels only test inputs. Candidate predicate: version within both intervals; local required subset row; peer required subset row; row subset local union and peer union. Implement sorted merge checks with forward indexes, no allocating unions; retain only last eligible row while scanning whole registry. Meter list/row observations, interval/order/merge comparisons, and final cap min comparisons through Resource before access. Work failure anywhere, including after provisional eligible row, discards candidate and returns ResourceExhausted. Return exact row's borrowed features, index, version and min of four payload caps only after complete pass. Empty/no eligible → Unsupported. No synthetic Chosen wire encode, peer capability registry mutation, mid-session renegotiation or broadened selector.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [version.contract.md](version.contract.md) · [error.contract.md](error.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-A8548607156470452A23-R194-01.** Typed offer selection MUST return one complete row only after validating all inputs and exhausting actual whole-registry search, without combining features across rows or emitting partial selection on grant refusal.

**TEST-A8548607156470452A23-R194-01 (NotRun; verifies REQ-A8548607156470452A23-R194-01).** WI-04–05: supplied rows yield index 1, (1,1,[7,8,9],40); two rows individually missing alternate mandatory feature -> Unsupported; duplicate/reversed/overlap inputs -> InvalidValue; grant limited to 58 steps after provisional WI-04 row -> ResourceExhausted, complete run consumes 68 steps.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-protocol/src/negotiation.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): W1-INERT0. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-A8548607156470452A23-R195-01.** Preserve the approved role boundary for W1-INERT0; do not use its documented handoff to widen the component or assert execution.

**TEST-A8548607156470452A23-R195-01 (NotRun; verifies REQ-A8548607156470452A23-R195-01).** RV195-APPROVAL-negotiation.contract.md: verify this exact role against Rev194 scope membership W1-INERT0; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 233 selected local implementation candidate

REQ-A8548607156470452A23-R233-01: Complete ordered offer and registry validation followed by sorted forward subset/union search; one immutable registry row borrowed, never mixed features or partial success. Exact logical work schedule and bounded fixed scratch.

TEST-A8548607156470452A23-R233-01: WI-04 exactly 68 steps and row1, 58-step failure without partial result. WI-05 duplicates, overlap, order, unknown optional feature, no eligible row; private construction compile-negative. Exact local native test and graph outputs are recorded separately; no hosted, real network or broader protocol capability claimed. W1-HELLO-CODEC0 remains held pending its own exact Encoding helper graph.
