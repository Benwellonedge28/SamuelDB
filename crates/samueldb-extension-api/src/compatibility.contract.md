---
document_id: "SDB-DOC-174AC6C6BDA2F8B1B3CF"
title: "Rust contract: crates/samueldb-extension-api/src/compatibility.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/compatibility.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/compatibility.contract.md"
implementation_path: "crates/samueldb-extension-api/src/compatibility.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-174AC6C6BDA2F8B1B3CF-813FFB0E44","REQ-174AC6C6BDA2F8B1B3CF-6D2BA34116","REQ-174AC6C6BDA2F8B1B3CF-R153-01","REQ-174AC6C6BDA2F8B1B3CF-R153-02","REQ-174AC6C6BDA2F8B1B3CF-R165-01","REQ-174AC6C6BDA2F8B1B3CF-R193-01","REQ-174AC6C6BDA2F8B1B3CF-R195-01","REQ-174AC6C6BDA2F8B1B3CF-R196-01","REQ-174AC6C6BDA2F8B1B3CF-R196-02","REQ-174AC6C6BDA2F8B1B3CF-R233-01"]
test_ids: ["TEST-174AC6C6BDA2F8B1B3CF-A2E94225D0","TEST-174AC6C6BDA2F8B1B3CF-FAA3E4B4D5","TEST-174AC6C6BDA2F8B1B3CF-D7459C4D65","TEST-174AC6C6BDA2F8B1B3CF-R153-01","TEST-174AC6C6BDA2F8B1B3CF-R153-02","TEST-174AC6C6BDA2F8B1B3CF-R165-01","TEST-174AC6C6BDA2F8B1B3CF-R193-01","TEST-174AC6C6BDA2F8B1B3CF-R195-01","TEST-174AC6C6BDA2F8B1B3CF-R196-01","TEST-174AC6C6BDA2F8B1B3CF-R196-02","TEST-174AC6C6BDA2F8B1B3CF-R233-01"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "4d0637909c082afb6165bd941611ed67a45cab02cf58bc64b94400a668efffe1"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3b649525c227d5458c99fefe27a1e9c6309e5f3f0267197371385a874d798f57"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-174AC6C6BDA2F8B1B3CF-813FFB0E44","REQ-174AC6C6BDA2F8B1B3CF-6D2BA34116"],"dependency":["TEST-174AC6C6BDA2F8B1B3CF-D7459C4D65"],"verification":["TEST-174AC6C6BDA2F8B1B3CF-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R153-01","test":"TEST-174AC6C6BDA2F8B1B3CF-R153-01","status":"NotRun"},{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R153-02","test":"TEST-174AC6C6BDA2F8B1B3CF-R153-02","status":"NotRun"},{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R165-01","test":"TEST-174AC6C6BDA2F8B1B3CF-R165-01","status":"NotRun"},{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R193-01","test":"TEST-174AC6C6BDA2F8B1B3CF-R193-01","status":"NotRun"},{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R195-01","test":"TEST-174AC6C6BDA2F8B1B3CF-R195-01","status":"NotRun"},{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R196-01","test":"TEST-174AC6C6BDA2F8B1B3CF-R196-01","status":"NotRun"},{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R196-02","test":"TEST-174AC6C6BDA2F8B1B3CF-R196-02","status":"NotRun"},{"requirement":"REQ-174AC6C6BDA2F8B1B3CF-R233-01","test":"TEST-174AC6C6BDA2F8B1B3CF-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact artifact tuple registry, representation comparison witness types and retention coverage."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-extension-api/src/compatibility.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/compatibility.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Stored type/codec revisions, proposed provider semantics and approved conformance digest → compatible mapping or explicit rejection

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check bytes and comparison/identity behavior before permitting same-version replacement; record old/new required versions and safe exact export/opaque limitations; do not loosen type semantics to enable deployment.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CodecIncompatible; DecodeUnavailable; QualificationMissing.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Candidate changes sort order for existing type without version bump; activation refused, prior retained values unaffected.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Hard extension revocation with persistent dependents (R073)

Same name/signature/version label cannot certify semantic interchangeability. Successor migration explicitly validates codec, comparator and required consumer semantics, rebuilds affected indexes where needed, and atomically publishes exact rebinding. Until then existing objects retain their pinned dependencies or fail closed.

## Extension identity and pure execution (R081)

Partition wire/readability, canonical identity/comparison and authority/effect compatibility as separately evidenced dimensions. A provider that can decode previous bytes but changes equality under the unchanged descriptor fails same-version substitution; allow only an explicitly qualified new-version migration or opaque export without falsely certifying typed equivalence.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M26-009](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m26-009).

Produce a table of evidence for retained codecs, canonical semantics and executable interface generations rather than a single compatible flag. If an old codec remains readable but the corresponding comparator is no longer qualified, the upgrade may expose opaque inspection only where separately permitted, never typed index reuse.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ClassifyUpgrade(existing required codec/comparator revisions, candidate exact evidence, affected dependencies) → dimensioned compatibility evidence.** Compare all dependencies before granting migration eligibility. New runtime decoding old payload but sorting distinct exact keys as equal does not qualify for same-version replacement or index reuse; opaque handling remains separately authorized.

## Paired interface R092 · U08

[Integration rule U08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u08) · [Counterpart](../../../crates/samueldb-extension-api/src/version.contract.md).

**U08 consumer ← Extension Version (crates/samueldb-extension-api/src/version.rs).** Consume supported tuple evidence as necessary but not sufficient: check canonical comparison and retained dependency obligations before recommending compatibility. A qualified decode tuple that changes key equality refuses same-version replacement. Retire private comparison fixtures on rejection and do not enable a migration automatically.

## Implementation acceptance R096-OPS-09

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C09.** Evaluate two controlled candidate replacements: one preserves exact prior codec and comparator results over canonical fixture corpus; one decodes same bytes but makes two previously unequal keys compare equal. Only first can supply compatible evidence under that revision. Neither case activates provider or updates stored index metadata; dispose comparator/codecs used only to validate.

## End-to-end schedule R100-O08-2

[Implementation schedule O08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o08) · [Step 1](../../../crates/samueldb-extension-api/src/version.contract.md#end-to-end-schedule-r100-o08-1) · [Step 3](../../../crates/samueldb-extension-api/src/portable_function.contract.md#end-to-end-schedule-r100-o08-3). Documentary acceptance only; not executed.

**O08 · Check retained semantics.** Require exact context and compare type/equality and deterministic operation evidence for any claimed replacement. Candidate decodes old values but changes comparison is incompatible for reuse; release test resources and leave prior active binding unchanged. Positive compatibility does not authorize invocation.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Provider compatibility sign-off.** Bind preceding and candidate artifact/type/comparator versions and run externally compared canonical/equality fixtures. Candidate may decode prior bytes but alter equality: negative must show separate failed semantic dimension and zero activation, even if ordinary decode passes. Retain only scoped fixture evidence after test resource cleanup.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Start with exact existing descriptor and qualified candidate artifact/semantic conformance evidence; compare codec readability, exact equality/order and retained dependency obligations independently. Send inert compatibility evidence to lifecycle/migration owner, not active runtime handle. Changed semantics under unchanged name/version blocks reuse; only separately qualified migration or permitted opaque handling can proceed.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Successful decoding with changed canonical equality/comparator fails typed same-version reuse; close compatibility proof resources and leave live binding untouched. Failure in a qualified migration attempt does not fall back to opaque bytes as a typed result. Retry only explicit qualified version migration or separately permitted opaque inspection, never replacement activation through test success.

## Master clause reconciliation R117 M22-006

[Pinned master clause M22-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1104-L1104) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m22-006). Reviewed-partial; design only, runtime NotRun.

Compatibility metadata shall identify producer and consumer generations separately and record which dimension qualified: decode, canonical value, comparator/equality, execution effect or resource policy. A replacement may be transport-readable without being safe for search/key reuse. Keep that partial result explicit rather than advertising same-version substitution or silently migrating persistent data.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional extension/codec compatibility evidence is not G1-V requirement and does not enable candidate activation or migration by itself. Requalify per exact artifact/interface, exact equality/ordering and retained-dependency guarantees; decode success with changed comparator fails. Unsupported dimensions remain unadvertised; no in-place replacement or automatic typed reuse.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Compare versioned registry/types and qualified core/owner evidence, without direct encoding, storage or catalog mutation edges to inspect/rewrite payloads. Return dimensioned inert compatibility result to authorized lifecycle/migration caller. Unproved comparator/codec semantics prevent reuse; decode success neither activates alternate provider nor bypasses ext artifact review.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Extension replacement worksheet.** Existing approved fixture type has two distinct canonical keys; candidate decoder returns both valid values but comparator merges their equality. Independent typed oracle must fail same-version persistent/ordered reuse despite decode success. Correct reference candidate can qualify declared compatibility dimension only. Retain exact tuple/dimension checks and active-generation unchanged, without executing unauthorized providers.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/compatibility.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L33: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-extension-api/src/compatibility.rs | Review section |
| Observability | L65: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-174AC6C6BDA2F8B1B3CF-813FFB0E44 | 12 | requirement_group |
| REQ-174AC6C6BDA2F8B1B3CF-6D2BA34116 | 17 | requirement_group |
| TEST-174AC6C6BDA2F8B1B3CF-A2E94225D0 | 22 | evidence_group |
| TEST-174AC6C6BDA2F8B1B3CF-FAA3E4B4D5 | 65 | evidence_group |
| TEST-174AC6C6BDA2F8B1B3CF-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: **ClassifyUpgrade(existing required codec/comparator revisions, candidate exact evidence, affected dependencies) → dimensioned compatibility evidence.** Compare all dependencies before granting migration eligibility. New runtime decoding old payload but sorting distinct exact keys as equal does not qualify for same-version replacement or index reuse; opaque handling remains separately authorized. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check bytes and comparison/identity behavior before permitting same-version replacement; record old/new required versions and safe exact export/opaque limitations; do not loosen type semantics to enable deployment.; existing IDs REQ-174AC6C6BDA2F8B1B3CF-813FFB0E44, REQ-174AC6C6BDA2F8B1B3CF-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R127; L100: **Dependency/authority guard:** Compare versioned registry/types and qualified core/owner evidence, without direct encoding, storage or catalog mutation edges to inspect/rewrite payloads. Return dimensioned inert compatibility result to authorized lifecycle/migration caller. Unproved comparator/codec semantics prevent reuse; decode success neither activates alternate provider nor bypasses ext artifact review.; existing IDs TEST-174AC6C6BDA2F8B1B3CF-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: **Failure decisions:** Successful decoding with changed canonical equality/comparator fails typed same-version reuse; close compatibility proof resources and leave live binding untouched. Failure in a qualified migration attempt does not fall back to opaque bytes as a typed result. Retry only explicit qualified version migration or separately permitted opaque inspection, never replacement activation through test success. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: **Extension replacement worksheet.** Existing approved fixture type has two distinct canonical keys; candidate decoder returns both valid values but comparator merges their equality. Independent typed oracle must fail same-version persistent/ordered reuse despite decode success. Correct reference candidate can qualify declared compatibility dimension only. Retain exact tuple/dimension checks and active-generation unchanged, without executing unauthorized providers.; existing IDs TEST-174AC6C6BDA2F8B1B3CF-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-174AC6C6BDA2F8B1B3CF-813FFB0E44, REQ-174AC6C6BDA2F8B1B3CF-6D2BA34116 and existing verification identifiers TEST-174AC6C6BDA2F8B1B3CF-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ClassifyUpgrade consumes exact versions, candidate conformance evidence and affected dependencies; yields dimensioned compatibility or refusal.

Controlling and related design paths: [version.contract.md](version.contract.md) · [lifecycle.contract.md](lifecycle.contract.md).

### Normative behaviour and paired acceptance

**REQ-174AC6C6BDA2F8B1B3CF-R153-01.** Same-version replacement MUST preserve existing comparison and identity semantics in addition to decode compatibility.

**TEST-174AC6C6BDA2F8B1B3CF-R153-01 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R153-01).** NotRun: Candidate decodes two exact distinct keys but compares them equal; assert reject replacement and prohibit index reuse.

**REQ-174AC6C6BDA2F8B1B3CF-R153-02.** Compatibility MUST account for retained dependencies requiring the old codec before declaring safe retirement.

**TEST-174AC6C6BDA2F8B1B3CF-R153-02 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R153-02).** NotRun: Candidate supports new codec only while a retained object requires old version; assert no retirement eligibility and no silent reinterpretation.

### Applicability and remaining decisions

Opaque handling remains separately authorized and is not proof of value conformance.

**Open before D4:** Comparison oracle and retention dependency evidence need implementation confirmation.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md).

**REQ-174AC6C6BDA2F8B1B3CF-R165-01.** Compatibility MUST compare equality, ordering, canonical byte identity and lossless reverse availability separately for each actually used representation, and classify an opaque retained value as non-queryable if semantics are unavailable.

**TEST-174AC6C6BDA2F8B1B3CF-R165-01 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R165-01).** NotRun: Replacement byte-round-trips invoice-like typed value but reverses ordering of two known typed values; native ordered semantics remain unqualified and opaque preservation does not admit query.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Represent compatibility evidence as a relation between exact source and destination artifact tuples and used representation contracts, with permitted interpretation/transformation directions recorded independently. A merely readable opaque representation grants no equality, sorting, reverse migration or retire-old-codec authority.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [lifecycle.contract.md](lifecycle.contract.md) · [version.contract.md](version.contract.md).

**REQ-174AC6C6BDA2F8B1B3CF-R193-01.** Compatibility in one direction or dimension cannot authorize an unverified inverse or semantic relation.

**TEST-174AC6C6BDA2F8B1B3CF-R193-01 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R193-01).** A→B decodes opaque historical data but neither equality parity nor B→A conversion has evidence; inspect succeeds only for the qualified dimension and retirement remains blocked.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact artifact tuple registry, representation comparison witness types and retention coverage..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own private compatibility classifier for two exact effect-free descriptors: SameScope only when complete tuple, arg count, node count match, else incompatible; equal shape does not establish graph identity, signed origin, actual bytes, lossless codec or invocation equivalence. No migration or retirement.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](manifest.contract.md) · [version.contract.md](version.contract.md) · [capability.contract.md](capability.contract.md) · [pure_validation.contract.md](pure_validation.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [portable_function.contract.md](portable_function.contract.md) · [extension.contract.md](extension.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-174AC6C6BDA2F8B1B3CF-R195-01.** Descriptor-shape match MUST not certify content equivalence.

**TEST-174AC6C6BDA2F8B1B3CF-R195-01 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R195-01).** Two graphs same length and interface but different const values ⇒ SameScope only, no same-program claim; different arg count ⇒ incompatible.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/compatibility.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-174AC6C6BDA2F8B1B3CF-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/compatibility.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-174AC6C6BDA2F8B1B3CF-R196-01 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/compatibility.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. ext0-bool-desc -> tests/compatibility/extension_versions.rs (relative ../../../tests/compatibility/extension_versions.rs).

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [extension_versions.contract.md](../../../tests/compatibility/extension_versions.contract.md).

**REQ-174AC6C6BDA2F8B1B3CF-R196-02.** crates/samueldb-extension-api/src/compatibility.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-174AC6C6BDA2F8B1B3CF-R196-02 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/compatibility/extension_versions.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Complete descriptor-scope comparison

**REQ-174AC6C6BDA2F8B1B3CF-R233-01.** Validate eligible version, effects and nonempty descriptor shape; compare complete inert tuple/counts only. SameScope is not code identity or callable compatibility and cannot approve migration or activation.

**TEST-174AC6C6BDA2F8B1B3CF-R233-01 (NotRun; verifies REQ-174AC6C6BDA2F8B1B3CF-R233-01).** Two single-node Const(false/true) programs have same descriptor scope but distinct results. Different arity incompatible; version/effect mismatch refuses. Only private exact attachment under EXT0 tests.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
