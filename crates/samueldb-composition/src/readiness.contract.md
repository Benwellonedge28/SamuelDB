---
document_id: "SDB-DOC-A368C68A251B616DD47C"
title: "Contract: crates/samueldb-composition/src/readiness.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/src/readiness.rs"
contract_level: 4
design_path: "crates/samueldb-composition/src/readiness.contract.md"
implementation_path: "crates/samueldb-composition/src/readiness.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A368C68A251B616DD47C-R153-01","REQ-A368C68A251B616DD47C-R153-02","REQ-A368C68A251B616DD47C-R159-01","REQ-A368C68A251B616DD47C-R160-01","REQ-A368C68A251B616DD47C-R235-01"]
test_ids: ["TEST-A368C68A251B616DD47C-1FF35D9FB2","TEST-A368C68A251B616DD47C-BDA2FF574D","TEST-A368C68A251B616DD47C-R153-01","TEST-A368C68A251B616DD47C-R153-02","TEST-A368C68A251B616DD47C-R159-01","TEST-A368C68A251B616DD47C-R160-01","TEST-A368C68A251B616DD47C-R235-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "8f513ee5ff47d7b5d05d698e04316736b7e7b7bfa99d45690760a479465a077d"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae571db97e76b5519ba0ad7a8b0015133aa98eb41e0d14e7d0f1990cf7913020"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-A368C68A251B616DD47C-BDA2FF574D"],"verification":["TEST-A368C68A251B616DD47C-BDA2FF574D"]}}
paired_requirement_tests: [{"requirement":"REQ-A368C68A251B616DD47C-R153-01","test":"TEST-A368C68A251B616DD47C-R153-01","status":"NotRun"},{"requirement":"REQ-A368C68A251B616DD47C-R153-02","test":"TEST-A368C68A251B616DD47C-R153-02","status":"NotRun"},{"requirement":"REQ-A368C68A251B616DD47C-R159-01","test":"TEST-A368C68A251B616DD47C-R159-01","status":"NotRun"},{"requirement":"REQ-A368C68A251B616DD47C-R160-01","test":"TEST-A368C68A251B616DD47C-R160-01","status":"NotRun"},{"requirement":"REQ-A368C68A251B616DD47C-R235-01","test":"TEST-A368C68A251B616DD47C-R235-01","status":"NotRun"}]
---

# Contract: crates/samueldb-composition/src/readiness.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: composition. [Crate design](../../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
verify readiness receipts.

## Behavior and failure contract
Bind receipt to plan, store/profile, policy and provider/registry epoch; distinguish Starting, Ready, Fenced and NeedsRecovery without converting outcome uncertainty into abort.

## Required verification
Mismatched store or stale fence refuses readiness; foreground read-only health exposes no required write capability. Do not return success on an unsupported mode or when evidence is missing.

## Service drain and separate restart readiness (R078)

Clear serving-ready as the authoritative drain generation becomes visible. Liveness may remain responsive. No cached pre-drain probe can restore readiness. Restart uses independently verified recovery/configuration, durable provider lease and new-generation probes.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M57-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-015), [M57-044](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-044).

Ready is keyed to one exact build, target, dependency and effective profile tuple plus mandatory runtime evidence of that tuple. Healthy, compiles, inspectable and recovered are distinct observations. Remove a required fault or safety report after preparing an obsolete candidate; readiness cannot publish from its cached success or silently reclassify it as another profile.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: assembled target identity and all required profile-specific evidence. Output: qualified readiness observation for only that named startup generation. Evaluate liveness separately; require coherent epoch before publishing. A successful G1-V acceptance run cannot qualify D1C, and an individually verified backward reader cannot qualify the composite writer. Test stale generation update after caller changed provider and reject old readiness even if every status flag reads healthy.

## Paired interface R089 · T13

[Integration rule T13](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t13) · [Counterpart](../../../crates/samueldb-core/src/lifecycle.contract.md).

T13 consumer of samueldb-core/src/lifecycle: publish only current scoped activation evidence matching lifecycle generation and named qualification tuple. Treat liveness, provider health and application readiness as independent observations. Refuse late success from G under G+1 even when labels match; continue cleanup only for resources owned by that obsolete attempt.

## Implementation acceptance R094-ROOT-04

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-04. Prepare successful required qualification evidence for configuration generation 17 and hold activation before its final compare. Change the injected configuration to generation 18 without changing visible names; old callback yields an obsolete report, not Ready. Revalidate exact later tuple and assert only that startup generation can publish readiness. Under synthetic D1C repeat with missing required directory sync evidence: health can still be visible, but durable Ready never publishes.

## End-to-end schedule R099-T01-3

[Implementation schedule T01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t01) · [Step 1](../../../crates/samueldb-platform/src/capabilities.contract.md#end-to-end-schedule-r099-t01-1) · [Step 2](../../../crates/samueldb-composition/src/profile/negotiation.contract.md#end-to-end-schedule-r099-t01-2). Documentary acceptance only; not executed.

T01 · Step 3 of 3. With independently admitted H2 and exact current recovered writer evidence, verify ordinary Ready under matching generation. Rotate provider generation during suspended activation: old evidence fails, health may stay observable but readiness must not publish or start network. Embedded synthetic D1C remains local, and recovery/qualification outputs are not protected or distributed activation.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R099-T01 capture the last independently verified provider/owner tuple immediately before adoption, then invalidate it. Compare final externally visible readiness with actual service admission counters: negative has no new instance and no listener; the stable synthetic D1C control is local-only. A live process with a cached Ready status under the old generation blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume engine initialization or recovery evidence and the currently approved provider/profile tuple. Revalidate scope immediately before adoption, then return the narrow readiness disposition without directly launching listeners or assigning writers. Racy stale generation, unknown durable state or incomplete proof blocks publication even when process health or discovery looks good.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Matching engine state and current qualified tuple may publish the scoped readiness disposition; a missing eligibility stage or moved epoch prevents adoption even if the process is healthy. For an uncertain durable recovery retain authoritatively required protections and do not report empty/fresh Ready. Cleanup private candidates only, then re-evaluate exact evidence under current qualification, without starting listeners or a substitute instance.

## Master clause reconciliation R119 M19-052

[Pinned master clause M19-052](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1043-L1043) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m19-052). Reviewed-partial; design only, runtime NotRun.

Ready must name the exact profile and current qualifying proof; volatile, synthetic durable, read-only verification, and distributed readiness are not interchangeable. If recovery or membership evidence is unresolved, report only the safe observed disposition, never infer the next deployment tier from health or qualified hardware. Publication of readiness opens no unrelated operation.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

For G1-V report only volatile instance readiness from the verified current epoch/engine tuple and bounded authorized scope. Separately qualified D1C requires its own durable recovery evidence; a healthy process is not proof. An old callback opening a listener, different writer or capability on readiness blocks release, rather than simply downgrading the report.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Readiness consumes the scoped results of the existing core engine and approved provider/configuration ports. It must not import a concrete recovery/WAL implementation to derive status, own the listener, or synthesize permitted write state. Return only the matching volatile or verified durable disposition and leave a stale candidate unadopted.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-W07: Hold one matching build and profile record fixed but remove its required provider suitability evidence right before selection. Separate the expected ready design shape from actual runtime admission. Retain independently issued proof references and the rejected decision; descriptions, configured availability and successful unrelated builds cannot replace evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L58: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L40: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R108 | Review section |
| Data model | L88: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L24: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L76: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L34: literal candidate | Review context |
| Security | L58: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L60: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L72: Release qualification relevance R122 | Review section |
| Observability | L48: Implementation sign-off evidence R103 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L36: Implementation acceptance R094-ROOT-04 | Review section |
| Traceability | L18: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-A368C68A251B616DD47C-1FF35D9FB2 | 48 | evidence_group |
| TEST-A368C68A251B616DD47C-BDA2FF574D | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R085; L29: Inputs: assembled target identity and all required profile-specific evidence. Output: qualified readiness observation for only that named startup generation. Evaluate liveness separately; require coherent epoch before publishing. A successful G1-V acceptance run cannot qualify D1C, and an individually verified backward reader cannot qualify the composite writer. Test stale generation update after caller changed provider and reject old readiness even if every status flag reads healthy. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L79–84, Dependency and authority boundary R126; L83: Readiness consumes the scoped results of the existing core engine and approved provider/configuration ports. It must not import a concrete recovery/WAL implementation to derive status, own the listener, or synthesize permitted write state. Return only the matching volatile or verified durable disposition and leave a stale candidate unadopted.; existing IDs TEST-A368C68A251B616DD47C-BDA2FF574D | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R113; L65: Matching engine state and current qualified tuple may publish the scoped readiness disposition; a missing eligibility stage or moved epoch prevents adoption even if the process is healthy. For an uncertain durable recovery retain authoritatively required protections and do not report empty/fresh Ready. Cleanup private candidates only, then re-evaluate exact evidence under current qualification, without starting listeners or a substitute instance. | Review applicability and completeness |
| Acceptance evidence | L85–91, Implementation evidence packet R134; L89: R134-W07: Hold one matching build and profile record fixed but remove its required provider suitability evidence right before selection. Separate the expected ready design shape from actual runtime admission. Retain independently issued proof references and the rejected decision; descriptions, configured availability and successful unrelated builds cannot replace evidence.; existing IDs TEST-A368C68A251B616DD47C-BDA2FF574D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Assembled target and plan/profile-specific recovery, provider, scope and policy receipts -> generation-bound readiness observation.

Controlling and related design paths: [composition.md](../../../docs/implementation/crates/composition.md) · [builder.contract.md](builder.contract.md) · [provider_set.contract.md](ports/provider_set.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

### Normative behaviour and paired acceptance

**REQ-A368C68A251B616DD47C-R153-01.** Readiness MUST distinguish administrative liveness from ordinary request readiness when required evidence is missing.

**TEST-A368C68A251B616DD47C-R153-01 (NotRun; verifies REQ-A368C68A251B616DD47C-R153-01).** NotRun: Start health surface before recovery receipt arrives; health may report Starting but ordinary read/write admission stays denied.

**REQ-A368C68A251B616DD47C-R153-02.** Readiness MUST refuse an otherwise qualified receipt with stale writer-fence identity and MUST preserve in-flight outcome uncertainty.

**TEST-A368C68A251B616DD47C-R153-02 (NotRun; verifies REQ-A368C68A251B616DD47C-R153-02).** NotRun: Invalidate writer receipt during an admitted unresolved commit; fence new ordinary requests while transaction owner remains responsible for original outcome.

### Applicability and remaining decisions

Readiness checks do not commit, recover, or mint a fence.

**Open before D4:** Concrete receipt shape, probe semantics and generation-change tests remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

A durable readiness report binds the exact mode-2 cell, current admitted scope/incarnation, coherent owner recovery/publication evidence and provider dossier; reports do not become authority. Any unavailable mandatory recovery/durability evidence keeps D1C non-ready.

Controlling design references: [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-A368C68A251B616DD47C-R159-01.** MUST keep assembled, recovering and durable Ready separate and require current matched owner evidence.

**TEST-A368C68A251B616DD47C-R159-01 (NotRun; verifies REQ-A368C68A251B616DD47C-R159-01).** Proposed NotRun: an assembled synthetic candidate has valid codec results but lacks recovery evidence; report non-ready without creating a durable handle.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Readiness is only an observation of current exact D1C-ID1 owner evidence: named mode 3, selected cell, provider scope, coherent recovery and verified allocation continuity/high-water evidence from owning ports. A mode-2 recovery result or a detached allocation count does not qualify. Unknown/absent evidence remains recovering or fenced; no local ID reconstructing or authority synthesis.

Controlling design references: [builder.contract.md](builder.contract.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [75-d1c-implementation-gates.md](../../../docs/implementation/75-d1c-implementation-gates.md).

**REQ-A368C68A251B616DD47C-R160-01.** MUST require current matching owner evidence for both logical and allocation-only history before reporting D1C-ID1 Ready.

**TEST-A368C68A251B616DD47C-R160-01 (NotRun; verifies REQ-A368C68A251B616DD47C-R160-01).** Proposed NotRun: provide a coherent logical receipt observation with allocation coverage missing at the same scope; report non-ready even if all ordinary data counts match.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — Preflight reporting explicitly non-ready

**REQ-A368C68A251B616DD47C-R235-01.** Distinguish PreflightMatched and Unavailable sanitized metadata. Ordinary readiness always false in candidate preflight; only actual later Core owner lifecycle and coherent provider recovery can expose serving readiness. No effect, receipt or authority.

**TEST-A368C68A251B616DD47C-R235-01 (NotRun; verifies REQ-A368C68A251B616DD47C-R235-01).** Successful preflight report remains false; no pending/adopted lease gained.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
