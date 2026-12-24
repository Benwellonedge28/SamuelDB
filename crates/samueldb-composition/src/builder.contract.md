---
document_id: "SDB-DOC-DDF2E69DC4996998190B"
title: "Contract: crates/samueldb-composition/src/builder.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/src/builder.rs"
contract_level: 4
design_path: "crates/samueldb-composition/src/builder.contract.md"
implementation_path: "crates/samueldb-composition/src/builder.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DDF2E69DC4996998190B-R153-01","REQ-DDF2E69DC4996998190B-R153-02","REQ-DDF2E69DC4996998190B-R159-01","REQ-DDF2E69DC4996998190B-R160-01","REQ-DDF2E69DC4996998190B-R235-01"]
test_ids: ["TEST-DDF2E69DC4996998190B-F8230098A7","TEST-DDF2E69DC4996998190B-BDA2FF574D","TEST-DDF2E69DC4996998190B-R153-01","TEST-DDF2E69DC4996998190B-R153-02","TEST-DDF2E69DC4996998190B-R159-01","TEST-DDF2E69DC4996998190B-R160-01","TEST-DDF2E69DC4996998190B-R235-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "11b1a5a001b82ba75c96b083feca857b8d586c3d12561cff9e392bccff9a93f9"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8848f5f58f7f5949aca105706a5bdd899cea59469ee25f777aaeb8247b7c1af7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-DDF2E69DC4996998190B-BDA2FF574D"],"verification":["TEST-DDF2E69DC4996998190B-BDA2FF574D"]}}
paired_requirement_tests: [{"requirement":"REQ-DDF2E69DC4996998190B-R153-01","test":"TEST-DDF2E69DC4996998190B-R153-01","status":"NotRun"},{"requirement":"REQ-DDF2E69DC4996998190B-R153-02","test":"TEST-DDF2E69DC4996998190B-R153-02","status":"NotRun"},{"requirement":"REQ-DDF2E69DC4996998190B-R159-01","test":"TEST-DDF2E69DC4996998190B-R159-01","status":"NotRun"},{"requirement":"REQ-DDF2E69DC4996998190B-R160-01","test":"TEST-DDF2E69DC4996998190B-R160-01","status":"NotRun"},{"requirement":"REQ-DDF2E69DC4996998190B-R235-01","test":"TEST-DDF2E69DC4996998190B-R235-01","status":"NotRun"}]
---

# Contract: crates/samueldb-composition/src/builder.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: composition. [Crate design](../../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
consume AssemblyPlan and injected engine factory.

## Behavior and failure contract
Take the plan once; bind scoped admission, invoke the qualified engine factory, validate matching readiness and release provisional resources on refusal.

## Required verification
Double-consumption and cancelled construction leave no usable handle; no automatic fallback from durable to volatile. Do not return success on an unsupported mode or when evidence is missing.

## Service drain and separate restart readiness (R078)

Require prior writer/provider release or qualified fencing before a replacement process can offer writer capability. Open expected root identity from trusted configuration, not filesystem path equality. A new recovering process reports that state while ownership is unresolved.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M56-024](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-024), [M57-032](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-032), [M57-033](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-033), [M57-035](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-035), [M57-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-038), [M57-041](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-041), [M57-044](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-044), [M57-059](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-059).

Make foundational gates explicit in the assembly plan: approved architecture and authority graph before qualification, followed by typed kernels and canonical codec proof, then catalog/transaction/storage and required safety/operational evidence. Later provider code may compile in isolation; no phase order permits admission while mandatory gates lack evidence. A passing UI or query fixture cannot substitute for exact-number, WAL or recovery gates.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AssembleCandidate accepts typed profile request and sealed provider plans. Validate explicit required-role graph with pinned editions before construction, acquire reversible leases in deterministic dependency order, and unwind in reverse on first failure. If second lease fails, preserve borrowed host resource and release first owned lease once. Do not call a distributed provider to initialize the explicit embedded direct-port target.

## Paired interface R089 · T01

[Integration rule T01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t01) · [Counterpart](../../../crates/samueldb-core/src/database.contract.md).

T01 producer for samueldb-core/src/database: return only a sealed proposed provider bundle with scope, named profile, effective policy and exact owned leases; retain failure unwind until core explicitly takes ownership. Fixture advance configuration after assembly but before open: returned bundle is stale, no listener or writer, and release each owned lease once. G1-V may use direct approved injection without this builder.

## Implementation acceptance R095-ROOT-06

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-06. Inject two named dependent owned ports A and B and one borrowed clock. Make A acquisition succeed and B fail. Error path closes A once in reverse dependency order without closing borrowed clock; no Ready or listener activity. Good path both fulfill owned grants and sealed assembly transfers ownership only after current generation comparison.

## End-to-end schedule R101-T01-3

[Implementation schedule T01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t01) · [Step 1](../../../crates/samueldb-core/src/version.contract.md#end-to-end-schedule-r101-t01-1) · [Step 2](../../../crates/samueldb-composition/src/profile/mod.contract.md#end-to-end-schedule-r101-t01-2). Documentary acceptance only; not executed.

T01 · Step 3 of 3. Start one factory with the valid bound plan; pause before adoption and revoke the bound generation in the negative variant. Ready remains false, grants/stage are released exactly once, and an old callback cannot open service. Exact current control admits only the local volatile handle; durable and network operations remain closed.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T01 use counted production factory entry and actual provisional ownership; consume the plan once, revoke qualifying generation before adoption and replay its callback. Refused control yields no live instance, surviving grants or network/writer open. Valid current control creates exactly one local volatile instance and acquiring it does not prove any durable capability.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume the validated profile plan plus its sealed provider set, resolve current scope and resources, and invoke the admitted factory once. Keep initialization output private until readiness accepts the matching generation; hand only the scoped active object to its consumer. A factory or check failure releases only provisional resources and must not construct another profile.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

When the one-use plan and provider generation both remain current, the builder may instantiate one private candidate and await readiness validation. A generation mismatch before factory invocation opens nothing; a mismatch after private initialization disposes only that candidate and its grants. A failed or consumed plan cannot be rerun; negotiate and re-admit a new explicit plan rather than reusing borrowed ports.

## Master clause reconciliation R119 M18-001

[Pinned master clause M18-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L955-L955) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m18-001). Reviewed-partial; design only, runtime NotRun.

Treat deployment complexity as explicitly selected composition, not fallback or incremental privilege expansion of one open handle. Freeze the exact provider-set and named-profile proof before single-use construction; adoption rechecks current generation. An unsupported optional service or stale plan never causes the builder to attach a different engine or silently upgrade a volatile instance.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V release requires one exact validated current plan with a single factory invocation and scoped cleanup on failed adoption. Never substitute a separately qualified D1C candidate, server profile or hidden provider. Keeping the private candidate unopened after stale proof is the allowed stopped behavior, not proof of another target's readiness.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the declared core/config/platform/registry and resource/security/storage-interface seams, with concrete providers supplied by the host. Composition must not directly import storage-native or server implementations or instantiate a substitute engine on failure. A canceled/stale single-use plan releases its own resources and cannot claim readiness.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-W01: Build a local volatile candidate with the complete separately admitted port set, then remove one required port. A handcrafted route plan requires the complete arrangement without network or durability and zero successful publication for missing ports. Register hook counts and cleanup of partially acquired grants; no quiet default provider substitution.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L34: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L58: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R108 | Review section |
| Data model | L22: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L24: Implementation handoff R087 | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L22: literal candidate | Review context |
| Resource safety | L28: literal candidate | Review context |
| Security | L34: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L60: Failure decisions R113 | Review section |
| Serialization | L22: literal candidate | Review context |
| Compatibility | L72: Release qualification relevance R122 | Review section |
| Observability | L48: Implementation sign-off evidence R106 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L36: Implementation acceptance R095-ROOT-06 | Review section |
| Traceability | L18: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DDF2E69DC4996998190B-F8230098A7 | 48 | evidence_group |
| TEST-DDF2E69DC4996998190B-BDA2FF574D | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R087; L29: AssembleCandidate accepts typed profile request and sealed provider plans. Validate explicit required-role graph with pinned editions before construction, acquire reversible leases in deterministic dependency order, and unwind in reverse on first failure. If second lease fails, preserve borrowed host resource and release first owned lease once. Do not call a distributed provider to initialize the explicit embedded direct-port target. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L79–84, Dependency and authority boundary R127; L83: Use the declared core/config/platform/registry and resource/security/storage-interface seams, with concrete providers supplied by the host. Composition must not directly import storage-native or server implementations or instantiate a substitute engine on failure. A canceled/stale single-use plan releases its own resources and cannot claim readiness.; existing IDs TEST-DDF2E69DC4996998190B-BDA2FF574D | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R113; L65: When the one-use plan and provider generation both remain current, the builder may instantiate one private candidate and await readiness validation. A generation mismatch before factory invocation opens nothing; a mismatch after private initialization disposes only that candidate and its grants. A failed or consumed plan cannot be rerun; negotiate and re-admit a new explicit plan rather than reusing borrowed ports. | Review applicability and completeness |
| Acceptance evidence | L85–91, Implementation evidence packet R134; L89: R134-W01: Build a local volatile candidate with the complete separately admitted port set, then remove one required port. A handcrafted route plan requires the complete arrangement without network or durability and zero successful publication for missing ports. Register hook counts and cleanup of partially acquired grants; no quiet default provider substitution.; existing IDs TEST-DDF2E69DC4996998190B-BDA2FF574D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Sealed single-use AssemblyPlan plus qualified injected engine factory -> provisional assembled engine or typed refusal, bound to admitted scope.

Controlling and related design paths: [composition.md](../../../docs/implementation/crates/composition.md) · [provider_set.contract.md](ports/provider_set.contract.md) · [readiness.contract.md](readiness.contract.md).

### Normative behaviour and paired acceptance

**REQ-DDF2E69DC4996998190B-R153-01.** Builder MUST consume plan only once even when first construction is cancelled after provisional adoption.

**TEST-DDF2E69DC4996998190B-R153-01 (NotRun; verifies REQ-DDF2E69DC4996998190B-R153-01).** NotRun: Cancel first construction after acquiring an owned provisional reservation, retry with the same token; reject replay and verify first reservation returned once.

**REQ-DDF2E69DC4996998190B-R153-02.** Builder MUST refuse mismatched factory realization even when the realized product advertises all requested labels.

**TEST-DDF2E69DC4996998190B-R153-02 (NotRun; verifies REQ-DDF2E69DC4996998190B-R153-02).** NotRun: Pass sealed durable plan for store A; factory returns store B matching labels; refuse before ordinary readiness and never substitute volatile.

### Applicability and remaining decisions

Construction does not establish logical commit or grant writer proof; core owns lifecycle.

**Open before D4:** Concrete factory return interface and cancellation cleanup evidence remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

A D1C assembly plan refers to the exact independently selected D1C cell and matching qualified role tuple. Plan consumption cannot turn a detached descriptor or G1-V offer into durable activation; use existing owner interfaces, no new dependency.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-DDF2E69DC4996998190B-R159-01.** MUST retain mode and cell identity across plan consumption and fail closed on mismatch.

**TEST-DDF2E69DC4996998190B-R159-01 (NotRun; verifies REQ-DDF2E69DC4996998190B-R159-01).** Proposed NotRun: yield a synthetic mode-2 plan bearing a G1-V cell identity; builder returns refusal without opening a provider.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Consume one D1C-ID1 plan through existing factory port only. Require exact selected cell, explicit mode 3 and currently qualified scope; no fallback to mode 2 or G1-V, no configuration parser or direct owner implementation imports. The factory supplies owner results; incomplete recovery/allocation proof keeps plan unready, not locally repaired. Release only actually owned provisional resources on refusal.

Controlling design references: [provider_set.contract.md](ports/provider_set.contract.md) · [readiness.contract.md](readiness.contract.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md).

**REQ-DDF2E69DC4996998190B-R160-01.** MUST keep D1C-ID1 mode and authority binding intact across plan consumption and never infer successful durable assembly from earlier modes.

**TEST-DDF2E69DC4996998190B-R160-01 (NotRun; verifies REQ-DDF2E69DC4996998190B-R160-01).** Proposed NotRun: a current mode-3 plan receives inert factory metadata describing mode 2; refuse publication and preserve original mode.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — Single consumed exact composition preflight

**REQ-DDF2E69DC4996998190B-R235-01.** PreparedAssembly retains exact Core context, ProfileRequest and provider correspondence. Consume once against fresh same Registry root or BootstrapAuthority view; compare request/config generation, exact current offer and media scope before yielding Core validated context. No actual factory, recovery, adoption or ordinary serving.

**TEST-DDF2E69DC4996998190B-R235-01 (NotRun; verifies REQ-DDF2E69DC4996998190B-R235-01).** Changed config revision, same-label foreign root, retired bootstrap generation and wrong media refusal; valid consumed context has exact descriptor; no registry lease acquired.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
