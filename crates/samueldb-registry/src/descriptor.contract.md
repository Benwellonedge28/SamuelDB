---
document_id: "SDB-DOC-3C047BAF1F3DAA06DCED"
title: "Rust contract: crates/samueldb-registry/src/descriptor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/descriptor.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/descriptor.contract.md"
implementation_path: "crates/samueldb-registry/src/descriptor.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3C047BAF1F3DAA06DCED-813FFB0E44","REQ-3C047BAF1F3DAA06DCED-6D2BA34116","REQ-3C047BAF1F3DAA06DCED-R149-01","REQ-3C047BAF1F3DAA06DCED-R149-02","REQ-3C047BAF1F3DAA06DCED-R216-01","REQ-3C047BAF1F3DAA06DCED-R219-01","REQ-3C047BAF1F3DAA06DCED-R220-GROUP-01","REQ-3C047BAF1F3DAA06DCED-R220-ORDER-01","REQ-3C047BAF1F3DAA06DCED-R221-JOIN-01","REQ-3C047BAF1F3DAA06DCED-R221-K1-01","REQ-3C047BAF1F3DAA06DCED-R223-01"]
test_ids: ["TEST-3C047BAF1F3DAA06DCED-A2E94225D0","TEST-3C047BAF1F3DAA06DCED-1559B87472","TEST-3C047BAF1F3DAA06DCED-462CB555EF","TEST-3C047BAF1F3DAA06DCED-R149-01","TEST-3C047BAF1F3DAA06DCED-R149-02","TEST-3C047BAF1F3DAA06DCED-R216-01","TEST-3C047BAF1F3DAA06DCED-R219-01","TEST-3C047BAF1F3DAA06DCED-R220-GROUP-01","TEST-3C047BAF1F3DAA06DCED-R220-ORDER-01","TEST-3C047BAF1F3DAA06DCED-R221-JOIN-01","TEST-3C047BAF1F3DAA06DCED-R221-K1-01","TEST-3C047BAF1F3DAA06DCED-R223-01"]
referenced_requirement_ids: ["F01","F53","P099"]
prior_document_sha256: "466041cb4256b89dd8d18f72aa59fc79bd45196de990873c0841f07a28945a80"
source_revision: "Rev145"
coverage_status: "R216 owner-approved Q0 static qualification; selected owner tests Pass; whole-runtime/host qualification separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4c76024b5108b7ad576a8d16f52bcbecf548bd0a99a41e4ea2d4359f371d5ef4"
paired_requirement_tests: [{"requirement":"REQ-3C047BAF1F3DAA06DCED-R149-01","test":"TEST-3C047BAF1F3DAA06DCED-R149-01","status":"NotRun"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R149-02","test":"TEST-3C047BAF1F3DAA06DCED-R149-02","status":"NotRun"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R216-01","test":"TEST-3C047BAF1F3DAA06DCED-R216-01","status":"Pass"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R219-01","test":"TEST-3C047BAF1F3DAA06DCED-R219-01","status":"Pass"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R220-GROUP-01","test":"TEST-3C047BAF1F3DAA06DCED-R220-GROUP-01","status":"Pass"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R220-ORDER-01","test":"TEST-3C047BAF1F3DAA06DCED-R220-ORDER-01","status":"Pass"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R221-JOIN-01","test":"TEST-3C047BAF1F3DAA06DCED-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R221-K1-01","test":"TEST-3C047BAF1F3DAA06DCED-R221-K1-01","status":"Pass"},{"requirement":"REQ-3C047BAF1F3DAA06DCED-R223-01","test":"TEST-3C047BAF1F3DAA06DCED-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-registry/src/descriptor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/descriptor.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Declared provider kind, stable ID, version range, trust and effect metadata yield a typed immutable descriptor.

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind identity to declared behavior, readonly inspection data and reviewed capability scope without executing provider operations during inspection.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Missing mandatory metadata or unknown required feature returns unsupported rather than an inferred descriptor.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inspect a valid descriptor with an injectable call counter and prove no provider invocation happens.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Freeze validated identity, revision, artifact digest, declared effects and evidence references. Unknown required fields or signer/digest mismatch refuse before invocation. Inspect must never call provider code.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-016).

Future models register exact semantic descriptors and authority/compatibility requirements; codecs that only preserve bytes cannot supply comparisons, search coverage or write behavior. Verify inert forward retention for a registered unknown semantic operation where authorized, and require an explicit unsupported result rather than introducing an application-defined fallback.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BindDescriptorShape(kind tag, stable identity, canonical capability/effect metadata, supported descriptor profile) → immutable typed descriptor or unsupported.** Require all critical members and ordered version range before deriving identity. Same display name with different immutable kind or scope cannot alias one binding. Reject conflicting duplicates without constructing a live port.

## Paired interface R090 · D10

[Integration rule D10](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d10) · [Counterpart](../../../crates/samueldb-registry/src/compatibility.contract.md).

**D10 producer → Registry Compatibility (crates/samueldb-registry/src/compatibility.rs).** Emit immutable typed descriptor binding exact kind, interface/codec range and effect metadata after rejecting unsupported critical fields. Valid shape yields inert descriptor only; duplicate contradictory metadata refuses without a port or staged registration.

## Implementation acceptance R097-OPS-20

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D20.** Parse two distinct immutable descriptors with identical printable names but different kind/identity fields. Preserve distinct ID/stable kind and no alias. Duplicate mandatory fields or omitted effect constraints invalidate descriptor before selection; release descriptor decode buffers and create no runtime registrations by parsing.

## End-to-end schedule R099-O05-1

[Implementation schedule O05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o05) · [Step 2](../../../crates/samueldb-registry/src/registration.contract.md#end-to-end-schedule-r099-o05-2) · [Step 3](../../../crates/samueldb-registry/src/provider.contract.md#end-to-end-schedule-r099-o05-3). Documentary acceptance only; not executed.

**O05 · Form immutable candidate.** Validate typed kind, stable identity and complete effects without loading code. Candidates with equal labels but different immutable identities remain separate; unknown critical capability rejects before staging. Finite validation releases temporary decode memory.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Descriptor identity sign-off.** Parse same-label candidates with distinct immutable kinds/IDs and compare actual immutable typed records to independent fixture definitions. Candidate with unknown critical effect or contradictory duplicate field refuses registration eligibility before runtime loading. Parsing changes no active binding; release decoder buffers and preserve distinct identities.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Bind stable typed provider kind/ID, version and required effect metadata before exposing an immutable ProviderDescriptor. Registration consumes it with separate trust/qualification proof; descriptor shape itself authenticates no provider. Unknown critical fields or conflicting identity refuse without installing code, merging scopes or opening a qualified port.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Contradictory duplicate fields or unknown required effect prevents immutable descriptor construction and frees decode state. Valid same-display labels do not merge distinct immutable identities or reuse an active port. Correct exact authorized descriptor/evidence can retry registration through owner, without using previous label or partially recognized fields to activate code.

## Master clause reconciliation R120 M22-002

[Pinned master clause M22-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1100-L1100) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m22-002). Reviewed-partial; design only, runtime NotRun.

Identify an extension/provider registration by immutable stable identity within its governed registry scope, separately from display name, artifact digest and version. Same human-readable label across scopes cannot alias identities or inherit bindings. An old exact identity is not sufficient to use replaced artifact bytes; activation evidence must independently bind the admitted generation and artifact.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V may use a statically admitted volatile provider descriptor but dynamic provider/extension discovery and activation need separate qualification. Verified structural descriptor tests alone grant no executable port. Missing critical metadata/effect evidence keeps candidate inert or refused; requalify exact kind, identity/version and runtime scope without treating names as compatibility or authority.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Registry internally relies only on resource/error for validating inert ProviderDescriptor data. Do not import concrete owners (storage/extension/security/server) to normalize hidden provider effects or instantiate implementation during descriptor parsing. Missing exact kind, version or advertised semantics refuses; valid descriptor cannot be used as a qualified live port.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Descriptor identity worksheet.** Synthetically declare same printable name for two distinct immutable IDs/kinds. Actual decoder and catalog-candidate view must preserve distinction and yield no active port. Include duplicate required field or unknown critical-effect case refusing descriptor; retain independent expected identity/descriptor shapes and zero factory calls.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L4: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3C047BAF1F3DAA06DCED-813FFB0E44 | 12 | requirement_group |
| REQ-3C047BAF1F3DAA06DCED-6D2BA34116 | 17 | requirement_group |
| TEST-3C047BAF1F3DAA06DCED-A2E94225D0 | 22 | evidence_group |
| TEST-3C047BAF1F3DAA06DCED-1559B87472 | 61 | evidence_group |
| TEST-3C047BAF1F3DAA06DCED-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Checked manifest/observation identity → immutable ProviderDescriptor with declared kind, stable ID, artifact digest, version range, capability/effect scope, required fields and qualification references. Descriptor shape is inert; registry registration consumes independent trust and qualification evidence.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [registration.contract.md](registration.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

### Normative behaviour and paired verification

**REQ-3C047BAF1F3DAA06DCED-R149-01.** MUST validate all required shape/identity fields and ordered version range before returning an immutable descriptor; same printable label cannot alias distinct immutable IDs, kinds or digests. Duplicate contradictory fields or unknown critical effect must refuse, not normalize into a familiar provider.

**TEST-3C047BAF1F3DAA06DCED-R149-01 (NotRun; verifies REQ-3C047BAF1F3DAA06DCED-R149-01).** Construct descriptors named Memory with synthetic stable IDs m1/m2, distinct artifact digests d1/d2, and ordered supported intervals. Both are independently distinguishable despite same name. In a third record duplicate the critical kind with conflicting values, then in another invert the required version interval. Both refuse with no admitted descriptor or provider-open event.

**REQ-3C047BAF1F3DAA06DCED-R149-02.** MUST keep claimed provenance, effect and capability facts distinct from independent approval; immutable descriptor cannot be modified in place or silently retagged with a successor digest. Validation/inspection must never call provider methods or infer Ready from a recognized shape.

**TEST-3C047BAF1F3DAA06DCED-R149-02 (NotRun; verifies REQ-3C047BAF1F3DAA06DCED-R149-02).** Inspect a structurally valid descriptor claiming volatile read capability, then supply an artifact digest mismatch to registration. The descriptor remains bound to its original bytes but does not become qualified; invocation/factory counters stay zero. Substitute d3 bytes under existing descriptor d1 and confirm no rewritten descriptor, compatibility claim or stage authority.

### Applicability and open decisions

Static G1-V descriptor evidence may be constructed from pre-approved injected provider facts, without network lookup or dynamic installation. Descriptor does not own catalog type IDs, encoded bytes, signature policy/authentication or operation implementation.

**Open before D4:** Freeze supported descriptor version/field vocabulary, required effects and immutable identity representation under the existing manifest/format registries before implementation; trust and qualification evidence from owning crates and exact tests remain NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.

## Revision 216 — Native specialization identity

Samuel approved the Rev215 static Q0 binding direction. This amendment records the selected native owner implementation and narrow evidence; all unqualified broader runtime/hosting/cryptographic claims and older NotRun evidence remain distinct.

**REQ-3C047BAF1F3DAA06DCED-R216-01.** The immutable G1V descriptor MUST distinguish absent specialization (baseline) from Q0Reference with exact nonzero identity, assembly artifact, executor and combined provider-clock fingerprints. The inert constructor may represent incomplete input, but specialized preparation MUST reject a zero fingerprint. Edition G1V and existing LocalEnginePort role remain unchanged. Native fingerprints are trusted-review identity labels, not content authentication, runtime capability, wire encoding or a substitute for exact live owner/adapter binding. No new serialized tag or edition is assigned.

**TEST-3C047BAF1F3DAA06DCED-R216-01.** The actual Registry unit q0_review_refuses_ordinary_missing_foreign_and_mismatched_assembly passed: same G1V baseline has None specialization; four individually changed and four individually zero fingerprints cannot qualify; specialized inert labels cannot qualify ordinary preparation.

Prior document SHA-256 before this amendment: `4239f08d8f322ba361bb101866bf3686d01f4e95782c8ad06b62d60687dbec46`.


## Revision 219 — Distinct inert static aggregate identity

Owner-approved narrow native AGG0 integration, not hosted or production qualification. Existing design text and historical NotRun scopes retained.

**REQ-3C047BAF1F3DAA06DCED-R219-01.** The existing G1V LocalEnginePort MUST differentiate no specialization, Q0Reference projection and Q0AggregateReference. The aggregate constructor takes the same four inert fingerprint categories, not copied projection conformance; the exact separate kind is part of descriptor equality and all four fingerprints must be nonzero at specialized preparation. No new wire representation, edition, provider, capability or dependency. The internal fingerprint completeness path is shared while the specialization predicates remain disjoint.

**TEST-3C047BAF1F3DAA06DCED-R219-01 (Pass for the named local controls only; verifies REQ-3C047BAF1F3DAA06DCED-R219-01).** Actual aggregate_review_refuses_cross_specialization_and_incomplete_exact_evidence passed: equal fingerprint bytes do not equate projection and aggregate classes; separately changed and separately zero identity, artifact, executor and provider-clock labels each refuse. Ordinary compare and prepare_static cannot qualify aggregate labels. Selected g1-v and q0-read-extension suites cover this case.

Prior document SHA-256 before this amendment: `40861bbf423ee29cb1d26d6e626638c7074180a3e7b835d8696fcd2ee9b2f76a`.


## Revision 220 — Distinct inert static GROUP0 identity

Owner-approved narrow native GROUP0 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-3C047BAF1F3DAA06DCED-R220-GROUP-01.** The G1V LocalEnginePort descriptor MUST differentiate Q0GroupedReference from absent, projection, global aggregate and the other new query reference specialization. Exact descriptor equality includes specialization class, identity, artifact, executor and combined provider-clock fingerprints; each of the four fingerprints must be nonzero for this class. Existing specialized preparation predicate invokes shared completeness logic without treating another kind as evidence. No wire assignment, new edition/role, provider or authority from an inert label.

**TEST-3C047BAF1F3DAA06DCED-R220-GROUP-01 (Pass for named local controls only; verifies REQ-3C047BAF1F3DAA06DCED-R220-GROUP-01).** Actual grouped_review_refuses_cross_specialization_and_incomplete_exact_evidence passed under ordinary g1-v and selected Q0, including all four changed and all four zero fingerprint checks, wrong class despite equal label bytes, ordinary comparison refusal and cross-class review refusal.


## Revision 220 — Distinct inert static Q0-ORDER1 identity

Owner-approved narrow native Q0-ORDER1 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-3C047BAF1F3DAA06DCED-R220-ORDER-01.** The G1V LocalEnginePort descriptor MUST differentiate Q0OrderedReference from absent, projection, global aggregate and the other new query reference specialization. Exact descriptor equality includes specialization class, identity, artifact, executor and combined provider-clock fingerprints; each of the four fingerprints must be nonzero for this class. Existing specialized preparation predicate invokes shared completeness logic without treating another kind as evidence. No wire assignment, new edition/role, provider or authority from an inert label.

**TEST-3C047BAF1F3DAA06DCED-R220-ORDER-01 (Pass for named local controls only; verifies REQ-3C047BAF1F3DAA06DCED-R220-ORDER-01).** Actual ordered_review_refuses_cross_specialization_and_incomplete_exact_evidence passed under ordinary g1-v and selected Q0, including all four changed and all four zero fingerprint checks, wrong class despite equal label bytes, ordinary comparison refusal and cross-class review refusal.

Prior document SHA-256 before both amendments: `61d649f97a6c980b8a08a31570bc5a2e6fa3b2c1572a9d1805ae43f93e3bedad`.


## Revision 221 — Separate static SQL-J1 identity

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-3C047BAF1F3DAA06DCED-R221-JOIN-01.** The existing G1V LocalEnginePort specialization MUST distinguish Q0JoinReference from no specialization, all previous Q0 reference classes and its peer. Inert descriptor labels retain identity, artifact, executor and combined provider-clock fingerprints; all four nonzero and class+labels exact at independently reviewed preparation. No new wire ID, edition, provider or authority from class or equal fingerprint labels.

**TEST-3C047BAF1F3DAA06DCED-R221-JOIN-01 (Pass for named local owner controls only; verifies REQ-3C047BAF1F3DAA06DCED-R221-JOIN-01).** Actual join_review_refuses_cross_specialization_and_incomplete_exact_evidence passes exact independent per-fingerprint changes/zeros, cross-class refusal even with equal labels, ordinary comparison and wrong specialization refusal.


## Revision 221 — Separate static SDL-K1 identity

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-3C047BAF1F3DAA06DCED-R221-K1-01.** The existing G1V LocalEnginePort specialization MUST distinguish K1PointReference from no specialization, all previous Q0 reference classes and its peer. Inert descriptor labels retain identity, artifact, executor and combined provider-clock fingerprints; all four nonzero and class+labels exact at independently reviewed preparation. No new wire ID, edition, provider or authority from class or equal fingerprint labels.

**TEST-3C047BAF1F3DAA06DCED-R221-K1-01 (Pass for named local owner controls only; verifies REQ-3C047BAF1F3DAA06DCED-R221-K1-01).** Actual point_review_refuses_cross_specialization_and_incomplete_exact_evidence passes exact independent per-fingerprint changes/zeros, cross-class refusal even with equal labels, ordinary comparison and wrong specialization refusal.

Prior document SHA-256 before this amendment: `466041cb4256b89dd8d18f72aa59fc79bd45196de990873c0841f07a28945a80`.


## Revision 223 — Scoped D1C-ID1 static Registry qualification

**REQ-3C047BAF1F3DAA06DCED-R223-01.** Mode3 StaticEdition::D1cId1 and Role::LocalDurableEnginePort are explicitly distinct. Descriptor::local_d1c_id1 carries nonzero exact compiled identity, artifact, provider qualification label and no query specialization; getter returns only inert reviewed provider label. No generation, live writer or root authority from descriptor alone.

**TEST-3C047BAF1F3DAA06DCED-R223-01 (verifies REQ-3C047BAF1F3DAA06DCED-R223-01).** exact_adapter_independent_facts_scope_and_predecessor: wrong artifact, zero identity, mismatched provider and non-mode3 negotiation refuse. Independent final evidence is recorded separately; real provider qualification, actual durable recovery, runtime and hosted activation remain NotRun.
