---
document_id: "SDB-DOC-9631A3921B98AD4F22A9"
title: "Contract: crates/samueldb-composition/src/ports/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/src/ports/mod.rs"
contract_level: 4
design_path: "crates/samueldb-composition/src/ports/mod.contract.md"
implementation_path: "crates/samueldb-composition/src/ports/mod.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9631A3921B98AD4F22A9-R153-01","REQ-9631A3921B98AD4F22A9-R153-02","REQ-9631A3921B98AD4F22A9-R160-01","REQ-9631A3921B98AD4F22A9-R235-01"]
test_ids: ["TEST-9631A3921B98AD4F22A9-C1C70FE99F","TEST-9631A3921B98AD4F22A9-EE18F1FF61","TEST-9631A3921B98AD4F22A9-R153-01","TEST-9631A3921B98AD4F22A9-R153-02","TEST-9631A3921B98AD4F22A9-R160-01","TEST-9631A3921B98AD4F22A9-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "b1bfbadd2886255533160dd193e38664ef84b3550081f95d59aff3b08fe7b99b"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dcf39a7d1c4e3e7a15826714582fa44f87869ea72eac4f9e82d577b86cecfbeb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-9631A3921B98AD4F22A9-EE18F1FF61"],"verification":["TEST-9631A3921B98AD4F22A9-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-9631A3921B98AD4F22A9-R153-01","test":"TEST-9631A3921B98AD4F22A9-R153-01","status":"NotRun"},{"requirement":"REQ-9631A3921B98AD4F22A9-R153-02","test":"TEST-9631A3921B98AD4F22A9-R153-02","status":"NotRun"},{"requirement":"REQ-9631A3921B98AD4F22A9-R160-01","test":"TEST-9631A3921B98AD4F22A9-R160-01","status":"NotRun"},{"requirement":"REQ-9631A3921B98AD4F22A9-R235-01","test":"TEST-9631A3921B98AD4F22A9-R235-01","status":"NotRun"}]
---

# Contract: crates/samueldb-composition/src/ports/mod.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: composition. [Crate design](../../../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
private port adapter namespace.

## Behavior and failure contract
Group composition-only adapters; inject existing core, storage, index and policy ports without recreating or broadening their contracts.

## Required verification
Public API does not export a second storage or policy trait authority. Do not return success on an unsupported mode or when evidence is missing.

## Sealed profile wiring and provider boundaries (R080)

Export role-specific interfaces without advertising a provider merely because its trait exists. Optional roles left unbound remain explicitly absent, and an absent transport role cannot borrow an unrelated host capability as authorization. Verify adding a role name changes no profile’s effective capability result without qualified binding.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

PortRequest accepts exact role, owning scope and build-qualified sealed provider evidence. Return an opaque adopted interface only for the validated role; a descriptor reporting an operation is not itself that operation. Fixture a metadata-only port cannot call a mutable storage or external transport method even when the provider implements both behind private configuration.

## Paired interface R093 · R03

[Integration rule R03](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r03) · [Counterpart](../../../../crates/samueldb-composition/src/lib.contract.md).

R03 role binder paired with composition/src/lib: compare requested role identity, scope, target and evidence before returning sealed provider bundle. Keep raw unverifiable provider entries private and ensure public inspection of assembly does not provide equivalent authority. A storage qualifier cannot mint transport authority simply because same provider is physically capable of both. Preserve explicit direct G1-V route without composition as a required prerequisite.

## Implementation acceptance R097-ROOT-02

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D02. Inject one provider whose descriptor lists inspect and stage but approve only its inspection role for scope A. The inspected handle returns authorized typed metadata; attempting to stage via that handle produces no mutable call or additional grant. New writer role fails without separate qualified activation, even if identical artifact backs both roles. Record verified role and provider generation, no owner escalation on public conversion.

## End-to-end schedule R102-S02-3

[Implementation schedule S02](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s02) · [Step 1](../../../../crates/samueldb-platform/src/memory.contract.md#end-to-end-schedule-r102-s02-1) · [Step 2](../../../../crates/samueldb-platform/src/memory_provider.contract.md#end-to-end-schedule-r102-s02-2). Documentary acceptance only; not executed.

S02 composition phase 3: register existing memory port only after checking requested profile and exact provider proof. Control G1-V uses qualified volatile handle, with cleanup observed once; request synthetic durable D1C with only that memory provider and enough bytes still refuses before effect. Late activation callback from cancelled allocation cannot install a port or alter current route. Retire only the aborted candidate's owned reservation; no alternate path or new provider interface.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: test private adapter injection with matching approved core/storage/index/policy ports, then substitute a provider from another qualified instance offering equal labels. Independent graft-attempt trace checks identity, policy scope and effect count before any delegated call. Grafting stale/wrong-scope handles, wrapping a weak port to impersonate stronger authority or changing live route during failed assembly blocks sign-off; clean only rejected private adapters.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Accept core, storage, index and policy adapters only from their owning qualified instances with stamps matching the exact composition identity and scope. Check private injected roles before any delegated call, then deliver only admitted service ports to the assembled engine. Wrong-instance identity, stale policy or weaker capabilities stop the graft without touching the live route or fabricating a stronger wrapper.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A complete injected set with exact qualified owner, instance and policy scope may reach private engine assembly. Equal-labeled mismatched instances, stale policy or weaker authority refuse before delegation and leave the live route unchanged. Drain only rejected private adapters; retry with a fresh consistent set rather than wrapping a weak port or transplanting a trusted handle.

## Master clause reconciliation R120 M38-016

[Pinned master clause M38-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2454-L2454) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m38-016). Reviewed-partial; design only, runtime NotRun.

Composition binds existing authorities through scoped interfaces rather than reimplementing policy, storage, type or transaction semantics at the deployment boundary. Incompatible/missing owner proof keeps the candidate unopened. A local convenience adapter may pass approved evidence onward, never create alternate durable closures, implicit fallbacks or hidden global policies.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

At first G1-V integration, prove the volatile adapter hands proofs only through the existing owner ports and has no reverse dependency on a concrete server, matched durable provider or alternate registry. A fake ready stub or unverified adapter must remain isolated; requalify the actual selected tuple before exposing a runnable target.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use only the declared core, config, registry, platform, storage-api, index-api, security, resource and error dependencies for assembly. Concrete storage engines, WAL and server remain outside this module; the host injects implementations. A proposed direct edge or made-up provider status blocks activation and requires review, not a fallback or duplicate policy owner.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-W03: Give the approved binder an authoritative typed port set and an otherwise identical set whose policy port carries incompatible scope. External port compatibility worksheet predicts success only for the correct pairing and no install upon incompatibility. Record typed port/service identity rather than availability flags.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L22: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L64: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R110 | Review section |
| Data model | L22: literal candidate | Review context |
| Interfaces | L1: Contract: crates/samueldb-composition/src/ports/mod.rs | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R087 | Review section |
| Concurrency | L34: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L40: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L54: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R107 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R097-ROOT-02 | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-9631A3921B98AD4F22A9-C1C70FE99F | 42 | evidence_group |
| TEST-9631A3921B98AD4F22A9-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: PortRequest accepts exact role, owning scope and build-qualified sealed provider evidence. Return an opaque adopted interface only for the validated role; a descriptor reporting an operation is not itself that operation. Fixture a metadata-only port cannot call a mutable storage or external transport method even when the provider implements both behind private configuration. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R126; L77: Use only the declared core, config, registry, platform, storage-api, index-api, security, resource and error dependencies for assembly. Concrete storage engines, WAL and server remain outside this module; the host injects implementations. A proposed direct edge or made-up provider status blocks activation and requires review, not a fallback or duplicate policy owner.; existing IDs TEST-9631A3921B98AD4F22A9-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R115; L59: A complete injected set with exact qualified owner, instance and policy scope may reach private engine assembly. Equal-labeled mismatched instances, stale policy or weaker authority refuse before delegation and leave the live route unchanged. Drain only rejected private adapters; retry with a fresh consistent set rather than wrapping a weak port or transplanting a trusted handle. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R134; L83: R134-W03: Give the approved binder an authoritative typed port set and an otherwise identical set whose policy port carries incompatible scope. External port compatibility worksheet predicts success only for the correct pairing and no install upon incompatibility. Record typed port/service identity rather than availability flags.; existing IDs TEST-9631A3921B98AD4F22A9-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Role and owning scope with qualified sealed adapter evidence -> opaque adopted owner port in private composition namespace.

Controlling and related design paths: [composition.md](../../../../docs/implementation/crates/composition.md) · [provider_set.contract.md](provider_set.contract.md) · [builder.contract.md](../builder.contract.md).

### Normative behaviour and paired acceptance

**REQ-9631A3921B98AD4F22A9-R153-01.** Port adapter MUST reject a qualified port of the wrong authority role even if its handle is valid.

**TEST-9631A3921B98AD4F22A9-R153-01 (NotRun; verifies REQ-9631A3921B98AD4F22A9-R153-01).** NotRun: Submit qualified index query port for storage write role; construction returns refusal before invocation.

**REQ-9631A3921B98AD4F22A9-R153-02.** Port adapter MUST preserve owner-defined interface without widening capabilities through a composition wrapper.

**TEST-9631A3921B98AD4F22A9-R153-02 (NotRun; verifies REQ-9631A3921B98AD4F22A9-R153-02).** NotRun: Probe an adopted read-only storage role for exposed mutation method; no callable path appears.

### Applicability and remaining decisions

Composition connects existing authorities; no new storage or policy trait.

**Open before D4:** Actual adapter type boundaries and visibility require compile-time checks.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

For this selected cell only provider_set is admitted beneath ports/mod. Retain Core and storage-api owner interfaces, registry/platform evidence, security scope and resource budgets; no configured index port or direct physical/WAL/checkpoint/recovery owner. Host owns concrete factory injection. Optional roles neither borrowed nor synthesized.

Controlling design references: [lib.contract.md](../lib.contract.md) · [provider_set.contract.md](provider_set.contract.md) · [Cargo.toml.contract.md](../../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../../examples/embedded/Cargo.toml.contract.md).

**REQ-9631A3921B98AD4F22A9-R160-01.** MUST expose only selected abstract port roles without new direct dependencies or a mutable concrete provider.

**TEST-9631A3921B98AD4F22A9-R160-01 (NotRun; verifies REQ-9631A3921B98AD4F22A9-R160-01).** Proposed NotRun: supply a metadata-only role plus an unselected index adapter; selected port set refuses index activation while leaving metadata distinct.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — Private provider correspondence boundary

**REQ-9631A3921B98AD4F22A9-R235-01.** Only existing selected provider set module, no provider implementation, no widened handle/role. Match exact current owner offer and inert media review; actual provider adoption remains Core/Registry.

**TEST-9631A3921B98AD4F22A9-R235-01 (NotRun; verifies REQ-9631A3921B98AD4F22A9-R235-01).** Wrong requested profile/role, mismatched media rejected before any actual invocation.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
