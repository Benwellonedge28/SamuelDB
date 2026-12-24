---
document_id: "SDB-DOC-21CC5D37DC9EA049CDE2"
title: "Contract: crates/samueldb-extension-api/src/pure_validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/pure_validation.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/pure_validation.contract.md"
implementation_path: "crates/samueldb-extension-api/src/pure_validation.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-21CC5D37DC9EA049CDE2-R153-01","REQ-21CC5D37DC9EA049CDE2-R153-02","REQ-21CC5D37DC9EA049CDE2-R165-01","REQ-21CC5D37DC9EA049CDE2-R193-01","REQ-21CC5D37DC9EA049CDE2-R195-01","REQ-21CC5D37DC9EA049CDE2-R196-01","REQ-21CC5D37DC9EA049CDE2-R233-01"]
test_ids: ["TEST-21CC5D37DC9EA049CDE2-F7A86C685F","TEST-21CC5D37DC9EA049CDE2-BED7DE933A","TEST-21CC5D37DC9EA049CDE2-F3BC8883CC","TEST-21CC5D37DC9EA049CDE2-R153-01","TEST-21CC5D37DC9EA049CDE2-R153-02","TEST-21CC5D37DC9EA049CDE2-R165-01","TEST-21CC5D37DC9EA049CDE2-R193-01","TEST-21CC5D37DC9EA049CDE2-R195-01","TEST-21CC5D37DC9EA049CDE2-R196-01","TEST-21CC5D37DC9EA049CDE2-R233-01"]
referenced_requirement_ids: []
prior_document_sha256: "96554f252008d88cc77e20211edad18f1b0728fea1bcf7d6c42a221918277a14"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "86830539670632e1b6d55bd59eab58d7229567845dab48006b4bb8b546a349a9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-21CC5D37DC9EA049CDE2-F3BC8883CC"],"verification":["TEST-21CC5D37DC9EA049CDE2-F3BC8883CC"]}}
paired_requirement_tests: [{"requirement":"REQ-21CC5D37DC9EA049CDE2-R153-01","test":"TEST-21CC5D37DC9EA049CDE2-R153-01","status":"NotRun"},{"requirement":"REQ-21CC5D37DC9EA049CDE2-R153-02","test":"TEST-21CC5D37DC9EA049CDE2-R153-02","status":"NotRun"},{"requirement":"REQ-21CC5D37DC9EA049CDE2-R165-01","test":"TEST-21CC5D37DC9EA049CDE2-R165-01","status":"NotRun"},{"requirement":"REQ-21CC5D37DC9EA049CDE2-R193-01","test":"TEST-21CC5D37DC9EA049CDE2-R193-01","status":"NotRun"},{"requirement":"REQ-21CC5D37DC9EA049CDE2-R195-01","test":"TEST-21CC5D37DC9EA049CDE2-R195-01","status":"NotRun"},{"requirement":"REQ-21CC5D37DC9EA049CDE2-R196-01","test":"TEST-21CC5D37DC9EA049CDE2-R196-01","status":"NotRun"},{"requirement":"REQ-21CC5D37DC9EA049CDE2-R233-01","test":"TEST-21CC5D37DC9EA049CDE2-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Concrete graph schema, cost/depth policy and operator registry."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-extension-api/src/pure_validation.rs

**Proposed Safe Rust source, not implemented.** Owner: extension-api. [Design](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [Qualification](../../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Validate immutable expression and fold graph, types, contexts, profile and static bounds.

## Acceptance
X02/X03/X04: no invalid program activation.

## Extension identity and pure execution (R081)

Reject dependency cycles and statically bound all inlined calls before allocation, using checked arithmetic for fold cost. Where fold allowance is body bound B and maximum element count L, reserve a conservative B times L plus controlling and input costs; multiplication overflow is a refusal, not wraparound to a small budget.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ValidateProgram(immutable graph, pinned type/operator registry, cost profile, depth limit) → graph proof or refusal.** Traverse dependencies in deterministic topological order, reject cycles, and accumulate conservative checked upper bounds before activation. A valid shared DAG receives one canonical proof for identical inputs; an unbound node, cycle or overflow cannot allocate runner state.

## Paired interface R090 · D11

[Integration rule D11](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d11) · [Counterpart](../../../crates/samueldb-extension-api/src/pure_eval.contract.md).

**D11 producer → Pure Evaluation (crates/samueldb-extension-api/src/pure_eval.rs).** Bind structural proof to exact immutable graph, approved dependencies, effective cost profile and typed context before runner allocation. Checked arithmetic and graph cycle validation precede handoff. A proof for regenerated artifact cannot pair with old graph bytes; on failure release analysis state.

## Implementation acceptance R094-OPS-22

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**EXT-A01.** For bounded fold fixture maximum elements 3 and admitted worst-case body 4 work units, validate at least 12 fold-body units plus documented control overhead using checked arithmetic before runner creation. An allowance exactly one below computed bound or overflow refuses; artifacts remain inert and runner initialization count is zero.

## End-to-end schedule R098-O07-1

[Implementation schedule O07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o07) · [Step 2](../../../crates/samueldb-extension-api/src/pure_eval.contract.md#end-to-end-schedule-r098-o07-2) · [Step 3](../../../crates/samueldb-extension-api/src/permission.contract.md#end-to-end-schedule-r098-o07-3). Documentary acceptance only; not executed.

**O07 · Validate.** In separately qualified pure test profile verify graph inputs, exact artifact, rational context and checked budget before creating its proof. A variant with unknown dependency or conservative arithmetic overflow produces no initialized evaluator and returns temporary proof resources.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Graph-bound sign-off.** Compare actual qualified validator evidence with an independent bounded cost oracle for a frozen graph, exact context and declared fold cap. Missing dependency, overflow or one-unit deficit must withhold runner admission; verify no evaluator allocation before failure and release static proof state. A manifest hash alone does not demonstrate conservative execution bounds.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Use immutable ExtensionManifest input, pinned qualified exact operators and named numeric context to validate complete graph, cycles and conservative FuelBudget before constructing evaluation evidence. Pass only validated immutable graph to pure evaluator, not provider or privilege handles. Unsupported dependency or unprovable bound prevents evaluator construction with no host fallback.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** A cycle, unknown pinned function or overflowing static cost proof rejects before evaluator allocation and releases proof workspace. A previous proof for changed artifact/context is not reusable. Retry with newly validated exact immutable graph and supported bound; a structurally valid candidate has no active execution or publication capability until separately granted.

## Master clause reconciliation R118 M22-007

[Pinned master clause M22-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1105-L1105) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m22-007). Reviewed-partial; design only, runtime NotRun.

Qualified resource declaration shall account for input shape, exact-numeric growth, evaluated logical frames and both private working-set and result bounds. Repeated memoized subgraph use can share charges only within its declared frame; sharing a digest across fold iterations does not reduce conservative frame accounting. Overflow or unprovable bound prevents invocation even when an empirical sample is small.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** PEX1 admission needs independently qualified typed graph, declared dependencies, deterministic resource profile and conservative bound evidence. G1-V exact arithmetic proofs alone do not establish interpreter availability. Leave program route disabled if needed proof missing; no approximate numeric shortcut, native fallback or foreign runtime enablement.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Check pinned types, exact artifact declarations and resource proof via authorized extension/core/types/resource seams. No native platform, storage or query implementation imports to guess bounds, execute callbacks or discover dynamic dependencies during validation. Unprovable graph/type/cost returns rejected inert candidate and zero evaluator allocation.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Pure proof worksheet.** Independently bound a three-step fold by per-frame body cost plus declared controller and input costs; hand exact enough typed candidate to validator and compare derived conservative proof. Control introduces a cycle or decreases allowance below verified bound, yielding no evaluator allocation. Capture graph hash, cost-profile version and integration allocation witness without treating arithmetic oracle alone as runtime performance.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R129 | Review section |
| Requirements | L43: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L1: Contract: crates/samueldb-extension-api/src/pure_validation.rs | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L15: Implementation handoff R085 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L19: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-21CC5D37DC9EA049CDE2-F7A86C685F | 8 | evidence_group |
| TEST-21CC5D37DC9EA049CDE2-BED7DE933A | 39 | evidence_group |
| TEST-21CC5D37DC9EA049CDE2-F3BC8883CC | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R085; L20: **ValidateProgram(immutable graph, pinned type/operator registry, cost profile, depth limit) → graph proof or refusal.** Traverse dependencies in deterministic topological order, reject cycles, and accumulate conservative checked upper bounds before activation. A valid shared DAG receives one canonical proof for identical inputs; an unbound node, cycle or overflow cannot allocate runner state. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R129; L74: **Dependency/authority guard:** Check pinned types, exact artifact declarations and resource proof via authorized extension/core/types/resource seams. No native platform, storage or query implementation imports to guess bounds, execute callbacks or discover dynamic dependencies during validation. Unprovable graph/type/cost returns rejected inert candidate and zero evaluator allocation.; existing IDs TEST-21CC5D37DC9EA049CDE2-F3BC8883CC | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: **Failure decisions:** A cycle, unknown pinned function or overflowing static cost proof rejects before evaluator allocation and releases proof workspace. A previous proof for changed artifact/context is not reusable. Retry with newly validated exact immutable graph and supported bound; a structurally valid candidate has no active execution or publication capability until separately granted. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R133; L80: **Pure proof worksheet.** Independently bound a three-step fold by per-frame body cost plus declared controller and input costs; hand exact enough typed candidate to validator and compare derived conservative proof. Control introduces a cycle or decreases allowance below verified bound, yielding no evaluator allocation. Capture graph hash, cost-profile version and integration allocation witness without treating arithmetic oracle alone as runtime performance.; existing IDs TEST-21CC5D37DC9EA049CDE2-F3BC8883CC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ValidateProgram checks exact immutable graph, type and operator registry, depth and checked cost profile, and creates proof only for validated graph.

Controlling and related design paths: [pure_eval.contract.md](pure_eval.contract.md) · [portable_function.contract.md](portable_function.contract.md).

### Normative behaviour and paired acceptance

**REQ-21CC5D37DC9EA049CDE2-R153-01.** Validation MUST reject cycles and unbound dependencies before runner allocation.

**TEST-21CC5D37DC9EA049CDE2-R153-01 (NotRun; verifies REQ-21CC5D37DC9EA049CDE2-R153-01).** NotRun: Construct graph A→B→A with an additional valid literal; assert no proof and no evaluator starts.

**REQ-21CC5D37DC9EA049CDE2-R153-02.** The proof MUST bind exact graph and cost context; a changed graph may not reuse structural proof.

**TEST-21CC5D37DC9EA049CDE2-R153-02 (NotRun; verifies REQ-21CC5D37DC9EA049CDE2-R153-02).** NotRun: Prove DAG computing x+1 under pinned cost profile; substitute x+2 without rerunning validation. Assert proof mismatch prevents runner allocation.

### Applicability and remaining decisions

Static bounds use checked arithmetic and deterministic graph traversal, without authorizing execution.

**Open before D4:** Concrete graph encoding and static-cost correctness remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md).

**REQ-21CC5D37DC9EA049CDE2-R165-01.** Pure validation MUST scope reusable structural proof to immutable graph, transitive dependency revision, operator/type/numeric/cost profiles and checked static depth; cache lookup never supplies current policy or execution resources.

**TEST-21CC5D37DC9EA049CDE2-R165-01 (NotRun; verifies REQ-21CC5D37DC9EA049CDE2-R165-01).** NotRun: Graph bytes unchanged but one frozen operator cost profile changes; reuse refuses. Reusing exact proof after authorization revoked still cannot start evaluation.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Validate each graph component against exact immutable operator/type/context registry; record reachable operand constraints and checked depth separately from any current runtime grant. Revalidation after registry change must not rely on a cached proof for coincidentally equal structure.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [pure_eval.contract.md](pure_eval.contract.md) · [version.contract.md](version.contract.md).

**REQ-21CC5D37DC9EA049CDE2-R193-01.** A validation proof must bind transitive operator revisions, not just graph bytes.

**TEST-21CC5D37DC9EA049CDE2-R193-01 (NotRun; verifies REQ-21CC5D37DC9EA049CDE2-R193-01).** Graph uses operator K at revision 1; K revision changes while graph hash remains equal. Reject cached proof for old K and do not start evaluation until exact new proof.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Concrete graph schema, cost/depth policy and operator registry..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own complete pre-evaluation graph scan. Nonempty and exact lengths; charge n validation work first, each node references earlier index; argument references in declared bounds and usize-valid; every node type Boolean. Store proof by immutable graph borrow plus exact arg count; no cache/serialized proof. Check all If branches structurally even if condition constant. Return no proof on first invalid node in index order.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](manifest.contract.md) · [version.contract.md](version.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [capability.contract.md](capability.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [portable_function.contract.md](portable_function.contract.md) · [extension.contract.md](extension.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-21CC5D37DC9EA049CDE2-R195-01.** Structure proof MUST bind actual immutable graph and validate even untaken branches.

**TEST-21CC5D37DC9EA049CDE2-R195-01 (NotRun; verifies REQ-21CC5D37DC9EA049CDE2-R195-01).** Graph Const(true), Argument(0), If(0,1,3) self/forward ref ⇒ invalid despite true condition; graph Const(true), Argument(0), If(0,1,0) with one argument passes. n−1 validation allowance refuses before node reads.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/pure_validation.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-21CC5D37DC9EA049CDE2-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/pure_validation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-21CC5D37DC9EA049CDE2-R196-01 (NotRun; verifies REQ-21CC5D37DC9EA049CDE2-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/pure_validation.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — All-node exact immutable graph proof

**REQ-21CC5D37DC9EA049CDE2-R233-01.** After descriptor length/effect admission charge n validation allowance before reading any node; no partial charge if insufficient. Check every earlier-index edge and checked argument index, including both If branches; first bad node in canonical order refuses. Proof privately borrows actual immutable graph and exact argument count; no serialization or caching.

**TEST-21CC5D37DC9EA049CDE2-R233-01 (NotRun; verifies REQ-21CC5D37DC9EA049CDE2-R233-01).** Self/forward reference in untaken branch refuses although condition true; n-1 validation allowance refuses before node reads; valid exact graph reaches evaluator, no proof forge.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
