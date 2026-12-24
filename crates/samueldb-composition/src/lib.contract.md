---
document_id: "SDB-DOC-80312D0CA4C21BAB6A4E"
title: "Contract: crates/samueldb-composition/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-composition/src/lib.contract.md"
implementation_path: "crates/samueldb-composition/src/lib.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-80312D0CA4C21BAB6A4E-R153-01","REQ-80312D0CA4C21BAB6A4E-R153-02","REQ-80312D0CA4C21BAB6A4E-R160-01","REQ-80312D0CA4C21BAB6A4E-R161-01","REQ-80312D0CA4C21BAB6A4E-R235-01"]
test_ids: ["TEST-80312D0CA4C21BAB6A4E-DCD64EA3A6","TEST-80312D0CA4C21BAB6A4E-BDA2FF574D","TEST-80312D0CA4C21BAB6A4E-R153-01","TEST-80312D0CA4C21BAB6A4E-R153-02","TEST-80312D0CA4C21BAB6A4E-R160-01","TEST-80312D0CA4C21BAB6A4E-R161-01","TEST-80312D0CA4C21BAB6A4E-R235-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "12b43bb27e072476125b81daf4fe6331c410174e346670ea73439d002ed5cf05"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7e32f639154d001c3a0415313c51ec6ee17f7673a20b7b0ab8f99c618e29e876"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-80312D0CA4C21BAB6A4E-BDA2FF574D"],"verification":["TEST-80312D0CA4C21BAB6A4E-BDA2FF574D"]}}
paired_requirement_tests: [{"requirement":"REQ-80312D0CA4C21BAB6A4E-R153-01","test":"TEST-80312D0CA4C21BAB6A4E-R153-01","status":"NotRun"},{"requirement":"REQ-80312D0CA4C21BAB6A4E-R153-02","test":"TEST-80312D0CA4C21BAB6A4E-R153-02","status":"NotRun"},{"requirement":"REQ-80312D0CA4C21BAB6A4E-R160-01","test":"TEST-80312D0CA4C21BAB6A4E-R160-01","status":"NotRun"},{"requirement":"REQ-80312D0CA4C21BAB6A4E-R161-01","test":"TEST-80312D0CA4C21BAB6A4E-R161-01","status":"NotRun"},{"requirement":"REQ-80312D0CA4C21BAB6A4E-R235-01","test":"TEST-80312D0CA4C21BAB6A4E-R235-01","status":"NotRun"}]
---

# Contract: crates/samueldb-composition/src/lib.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: composition. [Crate design](../../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
ProfileRequest and AssembledEngine façade.

## Behavior and failure contract
Expose typed assembly and sanitized findings; retain sealed internal evidence and no mutable provider handles.

## Required verification
Export-surface check rejects newly exposed credential, provider callback, or commit authority types. Do not return success on an unsupported mode or when evidence is missing.

## Sealed profile wiring and provider boundaries (R080)

Expose stable composition requests and sanitized reports separately from privileged construction handles. Activation consumes the validated assembly evidence, rechecks configuration generation, and publishes one fully bound engine or none. Verify a report can be copied but cannot be reused as provider or activation authority.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M56-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-005), [M56-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-011), [M57-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-018), [M57-048](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-048).

Bind all admitted model providers to the one registered types and operation authority rather than constructing separate product kernels. Under a proposed optional model profile, installing a second model retains the same transaction and scope identity. Require cross-model failure to abort the candidate on shared authority; no provider result may independently mark the enclosing operation committed.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Validate requested profile, dependency/provider evidence and configuration generation before allocating an activation handle; recheck the same generation immediately before owner publication. Test one qualified volatile bundle built at G and a dormant requested durable provider. During staging advance G→G+1 without changing labels; old assembly can yield a sanitized obsolete report but activates no engine and releases owned staging once. Reassemble at G+1 and admit only explicit volatile capabilities, with zero network or durable provider starts. Report readiness, ownership and activated capability set separately.

## Paired interface R093 · R03

[Integration rule R03](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r03) · [Counterpart](../../../crates/samueldb-composition/src/ports/mod.contract.md).

R03 composition façade paired with composition/src/ports/mod: accept inert profile/role requests and expose sanitized plan or sealed assembly result, not independently constructible activated dependency handles. Readiness belongs to adopted core lifecycle. Add a role name to an assembly request without qualified provider; output absent/unsupported only, no listener or default provider callback.

## Implementation acceptance R097-ROOT-01

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D01. Construct two inert proposals that differ only in requested transport role, with the local volatile profile admitting no transport. The valid local proposal yields an assembled candidate, still not Ready; required transport proposal refuses before acquiring any storage writer or listener. Independently verify explicitly injected G1-V works with no composition dependency. Record proposal/activated-app state separately, and verify lifetime-scoped private candidate release on failed qualification.

## End-to-end schedule R102-T01-3

[Implementation schedule T01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t01) · [Step 1](../../../crates/samueldb-core/src/capability.contract.md#end-to-end-schedule-r102-t01-1) · [Step 2](../../../crates/samueldb-core/src/prelude.contract.md#end-to-end-schedule-r102-t01-2). Documentary acceptance only; not executed.

T01 · Step 3 of 3. Accept only the current single-use qualified G1-V composition tuple. Make the original tuple stale after qualification during the negative control. The positive produces one scoped volatile instance; stale control refuses without an instance or worker leak and never substitutes a lower or different profile.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: the ProfileRequest/AssembledEngine façade fixture records resolved provider choices, owned acceptance gates and private construction cleanup separately from serving readiness. Independent exact profile oracle requests G1-V and then synthetic D1C without any qualifying durable provider. Successful G1-V assembly remains explicitly volatile; refusal must not select it for D1C or leak raw provider handles, and staged build leases drain if required profile cannot assemble.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive an explicit host ProfileRequest and the negotiation owner's exact admitted tuple before starting any qualified provider factory. Assemble approved private ports, evaluate owned build gates, then return only the AssembledEngine façade with readiness distinguished from construction. Missing required provider proof drains private leases; a synthetic D1C request never becomes a serving volatile G1-V instance.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A qualified G1-V request can produce an explicitly volatile assembled façade once private build gates pass. A D1C request without a qualifying durable provider refuses and drains its staged leases without exposing raw handles or silently selecting G1-V. Re-attempt only with a fresh complete admitted provider set for the requested profile, not on the basis of earlier private construction success.

## Master clause reconciliation R119 M18-002

[Pinned master clause M18-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L957-L957) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m18-002). Reviewed-partial; design only, runtime NotRun.

The initial explicitly selected G1-V embedded mode exposes only a scoped in-process owner. Do not initialize listeners, persistent file/WAL storage, or a hidden driver service while constructing the local handle. An embedded binary does not automatically support every later embedded format; failure to qualify the requested profile refuses before activation.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V assembly must prove explicit in-process volatile configuration, private build-gate cleanup and no listeners, files/WAL or hidden transport initialization. A D1C request without its qualified durable provider cannot serve as G1-V. Block any improper activation, retire private leases and retry only with a fresh complete provider/profile proof; do not report readiness merely from successful construction.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Wire exact approved interface crates plus core/config/registry/platform/security/resource/error, with concrete storage/server/provider selection at the host. Adding a direct physical implementation or server startup dependency to composition hides ownership and risks accidental profile activation. Return scoped refusal if the host can't inject a qualified matching port set.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-W02: Use the proposed façade to negotiate valid host wiring and independently instrument catalog/transaction publication ownership. Wiring creates no transaction decision and does not add a second authority reference for the same operation. Retain explicit call-boundary trace and verify facade discovery alone never opens production state.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L22: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L46: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R110 | Review section |
| Data model | L9: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L24: Implementation handoff R088 | Review section |
| Concurrency | L40: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L52: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L60: Failure decisions R115 | Review section |
| Serialization | L70: literal candidate | Review context |
| Compatibility | L72: Release qualification relevance R124 | Review section |
| Observability | L48: Implementation sign-off evidence R107 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L36: Implementation acceptance R097-ROOT-01 | Review section |
| Traceability | L18: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-80312D0CA4C21BAB6A4E-DCD64EA3A6 | 48 | evidence_group |
| TEST-80312D0CA4C21BAB6A4E-BDA2FF574D | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R088; L29: Validate requested profile, dependency/provider evidence and configuration generation before allocating an activation handle; recheck the same generation immediately before owner publication. Test one qualified volatile bundle built at G and a dormant requested durable provider. During staging advance G→G+1 without changing labels; old assembly can yield a sanitized obsolete report but activates no engine and releases owned staging once. Reassemble at G+1 and admit only explicit volatile capabil […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L79–84, Dependency and authority boundary R128; L83: Wire exact approved interface crates plus core/config/registry/platform/security/resource/error, with concrete storage/server/provider selection at the host. Adding a direct physical implementation or server startup dependency to composition hides ownership and risks accidental profile activation. Return scoped refusal if the host can't inject a qualified matching port set.; existing IDs TEST-80312D0CA4C21BAB6A4E-BDA2FF574D | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R115; L65: A qualified G1-V request can produce an explicitly volatile assembled façade once private build gates pass. A D1C request without a qualifying durable provider refuses and drains its staged leases without exposing raw handles or silently selecting G1-V. Re-attempt only with a fresh complete admitted provider set for the requested profile, not on the basis of earlier private construction success. | Review applicability and completeness |
| Acceptance evidence | L85–91, Implementation evidence packet R134; L89: R134-W02: Use the proposed façade to negotiate valid host wiring and independently instrument catalog/transaction publication ownership. Wiring creates no transaction decision and does not add a second authority reference for the same operation. Retain explicit call-boundary trace and verify facade discovery alone never opens production state.; existing IDs TEST-80312D0CA4C21BAB6A4E-BDA2FF574D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed profile request and sealed owner-issued port evidence -> sanitized assembly facade and opaque candidate engine.

Controlling and related design paths: [composition.md](../../../docs/implementation/crates/composition.md) · [builder.contract.md](builder.contract.md) · [mod.contract.md](profile/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-80312D0CA4C21BAB6A4E-R153-01.** Public assembly facade MUST keep mutable provider details and credential callbacks out of exported handles.

**TEST-80312D0CA4C21BAB6A4E-R153-01 (NotRun; verifies REQ-80312D0CA4C21BAB6A4E-R153-01).** NotRun: Inspect an assembled facade with a synthetic provider secret callback; verify compile-time public surface cannot access it.

**REQ-80312D0CA4C21BAB6A4E-R153-02.** Facade MUST require matching active generation at activation, independent of previously satisfactory configuration.

**TEST-80312D0CA4C21BAB6A4E-R153-02 (NotRun; verifies REQ-80312D0CA4C21BAB6A4E-R153-02).** NotRun: Create a qualified candidate at generation 8 then advance registry to 9; public activation refuses and ordinary readiness remains false.

### Applicability and remaining decisions

Facade does not duplicate registry, storage, policy or transaction authority.

**Open before D4:** Rust exports and exact activation-handle semantics need build verification.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

The proposed D1C-ID1 feature is `d1c-id1` (defaults off) for each selected owner and host. Native build host and target are x86_64-unknown-linux-gnu, edition 2021 and resolver 2 as the existing first-cell basis; proposed compiler version 1.89.0 for the safe File::try_lock API boundary, not a qualified toolchain. Actual compiler digest, std/target/linker identities, lock and selected unit evidence remain NotRun. Isolate invocations from `g1-v`: never enable both profile features or all-features, no unreviewed external packages, toolchain/lock/linker/build inputs, proc macros, build scripts, FFI, or default features. The exact internal normal/test graph below is a complete candidate internal selection, not a complete qualified Cargo closure. SHA-256 required by the ID1 canonical request digest has no selected external safe implementation package yet; hold external integrity dependency selection and activation until exact owner package, source identity, Safe Rust dependency closure and independent algorithm vectors are reviewed. Do not implement bespoke cryptography or assume provider qualification. G1-V zero external selection is unchanged. Exact selected normal and test closures are independently checked. A clean fresh mode-3 candidate only; mode 1 remains golden-only and mode 2 retains all bytes and fixture meanings. No implicit conversion or fallback. G1-V exact graph and its prior fixture declarations remain unchanged.

Select only existing module paths: builder.rs, ports/mod.rs, ports/provider_set.rs, profile/mod.rs, profile/negotiation.rs, readiness.rs via src/lib.rs. Composition imports core, registry, platform, storage-api, security, resource, error only. Profile intent, inert port selection, factory injection and matched readiness remain its scope. No config/index adapter, direct native backend, WAL, checkpoint, recovery or transaction implementation import; public host injects sealed owner adapters. Reports never confer mutation authority.

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `builder.rs`, `lib.rs`, `ports/mod.rs`, `ports/provider_set.rs`, `profile/mod.rs`, `profile/negotiation.rs`, `readiness.rs`. Exclude from this cell: none within this src owner tree. Role: Abstract composition and qualified role-set assembly; no concrete provider or business effect authority. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md) · [builder.contract.md](builder.contract.md) · [mod.contract.md](ports/mod.contract.md) · [provider_set.contract.md](ports/provider_set.contract.md) · [mod.contract.md](profile/mod.contract.md) · [negotiation.contract.md](profile/negotiation.contract.md) · [readiness.contract.md](readiness.contract.md).

**REQ-80312D0CA4C21BAB6A4E-R160-01.** MUST admit only these six existing composition modules for D1C-ID1, preserve owner authority through injected ports and reject concrete durable implementation imports.

**TEST-80312D0CA4C21BAB6A4E-R160-01 (NotRun; verifies REQ-80312D0CA4C21BAB6A4E-R160-01).** Proposed NotRun: attempt to introduce a direct composition→recovery import or expose a mutable WAL provider handle; reject module/edge and surface admission.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Preserve exact R160 D1C-ID1 composition module/edge register and G1-V selection. For this mode3-only candidate the root-selected proposed rustc 1.97.1 replaces 1.89.0 to satisfy the exact independently reviewed compute-sha256 0.0.4 integrity dependency rust-version 1.97; no direct composition dependency or crypto authority. Root/encoding owner govern the external candidate, compiler digests and actual locked dependency/selected target/link evidence remain NotRun. This correction is selected design metadata only, not successful compilation.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [mod.contract.md](ports/mod.contract.md) · [lib.contract.md](../../samueldb-encoding/src/lib.contract.md).

**REQ-80312D0CA4C21BAB6A4E-R161-01.** MUST compare composition actual selected D1C-ID1 build identity against the corrected root candidate without altering G1-V or importing the digest package directly.

**TEST-80312D0CA4C21BAB6A4E-R161-01 (NotRun; verifies REQ-80312D0CA4C21BAB6A4E-R161-01).** Proposed NotRun: attach old rustc1.89.0 build metadata to a mode3 composition record, or add a direct digest dependency to composition; refuse qualification. Preserve unchanged G1-V selection.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — D1C exact inert composition façade

**REQ-80312D0CA4C21BAB6A4E-R235-01.** Select seven existing roles under d1c-id1 and approved exact seven normal owner edges only; typed preflight over fresh Registry/BootstrapAuthority and Core context, no provider handle, lease, factory, activation, ordinary readiness or crypto. Preserve actual owner scope.

**TEST-80312D0CA4C21BAB6A4E-R235-01 (NotRun; verifies REQ-80312D0CA4C21BAB6A4E-R235-01).** Actual Registry and Core typed context fixture, foreign same-label root and stale bootstrap retirement refusal, zero pending/adopted counts.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
