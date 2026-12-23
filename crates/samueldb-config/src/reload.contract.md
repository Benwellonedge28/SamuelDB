---
document_id: "SDB-DOC-646B7F04C9137AE13EC5"
title: "Rust contract: crates/samueldb-config/src/reload.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-config/src/reload.rs"
contract_level: 4
design_path: "crates/samueldb-config/src/reload.contract.md"
implementation_path: "crates/samueldb-config/src/reload.rs"
parent_contract: "docs/implementation/crates/config.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-646B7F04C9137AE13EC5-813FFB0E44","REQ-646B7F04C9137AE13EC5-6D2BA34116","REQ-646B7F04C9137AE13EC5-R152-01","REQ-646B7F04C9137AE13EC5-R152-02","REQ-646B7F04C9137AE13EC5-R193-01","REQ-646B7F04C9137AE13EC5-R195-01","REQ-646B7F04C9137AE13EC5-R196-01"]
test_ids: ["TEST-646B7F04C9137AE13EC5-A2E94225D0","TEST-646B7F04C9137AE13EC5-045C4D0ACB","TEST-646B7F04C9137AE13EC5-988B5DEC8E","TEST-646B7F04C9137AE13EC5-R152-01","TEST-646B7F04C9137AE13EC5-R152-02","TEST-646B7F04C9137AE13EC5-R193-01","TEST-646B7F04C9137AE13EC5-R195-01","TEST-646B7F04C9137AE13EC5-R196-01"]
referenced_requirement_ids: ["F02","P099"]
prior_document_sha256: "e8649b585accec31c49be547fb2f6f65fefcac14f4b8058ab1c3d91227179856"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8ec9ac780d94c279c3ed46cfa3d992e183c628294780aba8629dd2d2d98b183c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-646B7F04C9137AE13EC5-813FFB0E44","REQ-646B7F04C9137AE13EC5-6D2BA34116"],"dependency":["TEST-646B7F04C9137AE13EC5-988B5DEC8E"],"verification":["TEST-646B7F04C9137AE13EC5-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-646B7F04C9137AE13EC5-R152-01","test":"TEST-646B7F04C9137AE13EC5-R152-01","status":"NotRun"},{"requirement":"REQ-646B7F04C9137AE13EC5-R152-02","test":"TEST-646B7F04C9137AE13EC5-R152-02","status":"NotRun"},{"requirement":"REQ-646B7F04C9137AE13EC5-R193-01","test":"TEST-646B7F04C9137AE13EC5-R193-01","status":"NotRun"},{"requirement":"REQ-646B7F04C9137AE13EC5-R195-01","test":"TEST-646B7F04C9137AE13EC5-R195-01","status":"NotRun"},{"requirement":"REQ-646B7F04C9137AE13EC5-R196-01","test":"TEST-646B7F04C9137AE13EC5-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact immutable snapshot and generation representation, publication/resolve interface."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["CFG1-FIXTURE-TRANSITION: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-config/src/reload.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-config/src/reload.rs` · **Owner:** [config authority](../../../docs/implementation/crates/config.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Profile and explicit typed overrides → effective configuration epoch

This file operates inside the config boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve named precedence and validate safety before applying future admission; do not silently mutate live semantics

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidConfig or UnsafeProfile, keep prior approved state

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reload with unknown required entry does not change active provider
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Service drain and separate restart readiness (R078)

Serialize configuration activation and drain visibility: changes already active retain their generation, while ordinary new reloads after drain refuse. Next generation proves its own admission, authority and probes. Stale reload callback cannot reactivate draining service.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M26-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m26-001), [M51-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m51-009).

Classify candidate reload as live-safe admission change, owner-mediated staged transition, or unsupported. A format-breaking request is never a live config reload: refuse normal activation unless a separately qualified migration path and authoritative version transition exist. In-flight requests remain pinned or end through explicit owner disposition.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**PublishConfig(active generation, validated proposal, transition classification) → atomic effective generation or refusal.** Resolve complete immutable candidate first and compare expected generation atomically at publication. Two candidates checked at E: first accepted candidate publishes one successor; second is stale and must be revalidated. Active admission leases retain original pinned config; no hidden runtime migration.

## Paired interface R089 · O03

[Integration rule O03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o03) · [Counterpart](../../../crates/samueldb-config/src/validation.contract.md).

**O03 consumer ← config Validation (crates/samueldb-config/src/validation.rs).** Check candidate identity and proof, then require live-safe classification and compare expected epoch atomically at publication. One E-based candidate may advance E; a second checked at E must revalidate and cannot use the first proof. Runtime leases remain pinned; drop staging without mutating the current generation when stale.

## Implementation acceptance R094-OPS-03

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CFG-A03.** Take candidate A and B with identical expected active generation 11. A wins publication to the next generation; B is stale even when its values equal A. Verify exactly one owner CAS success and one old-generation lease still bound to 11 until explicitly dropped, not silently retargeted; refused candidate resource count returns to pre-run baseline.

## End-to-end schedule R098-O01-3

[Implementation schedule O01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o01) · [Step 1](../../../crates/samueldb-config/src/config.contract.md#end-to-end-schedule-r098-o01-1) · [Step 2](../../../crates/samueldb-config/src/validation.contract.md#end-to-end-schedule-r098-o01-2). Documentary acceptance only; not executed.

**O01 · Publish.** Compare expected generation and exact proofs; let A publish once and interleave B after A's CAS. B refuses stale without altering active config or scope already pinned at generation 5. Readiness report identifies new active generation, not B; all losing candidate leases close, and the old pinned lease retires only on caller release.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Reload signoff.** Observe active generation before publication, the owner CAS record, and a separately held older admission snapshot. Race two valid predecessor-bound candidates; verify one winning published generation, losing candidate's resources released, unchanged old snapshot during pin, and repeat validation required rather than replay rebase. UI reload success alone is insufficient.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Obtain complete validated EffectiveProfile proof tied to exact candidate and expected ConfigEpoch; classify transition against current profile before comparing and publishing once through config owner. Return immutable successor snapshot only after owner publication. Stale proof or unsupported live transition leaves active config/pins unchanged; do not convert a migration into live reload or choose another provider.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** If candidate validation/proof mismatches before publication, reject with no epoch change and drop staging; retry only by fresh validation under current prerequisites. If valid candidate loses owner CAS, keep winner and pinned old readers, retire losing refs and never rebase quietly. If outcome delivery fails after owner publication, inspect live authorized generation rather than repeat publication.

## Master clause reconciliation R120 M25-015

[Pinned master clause M25-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1175-L1175) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m25-015). Reviewed-partial; design only, runtime NotRun.

An upgrade request naming changed persistent format, provider semantics or policy cannot be published as an ordinary live-safe config reload. Require exact existing deployment generation, classified transition and admitted owning upgrade path before asking for activation. Unknown compatibility leaves prior profile intact; a successfully parsed or staged deployment proposal is not an approved upgrade or a rollback guarantee.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Static admitted EffectiveProfile suffices for first local G1-V candidate; live config reload must have its own qualified owner CAS and epoch/pin behavior. Evidence must show racing candidates, stable prior admissions and explicit transition refusal. Absent proof, reject live reload and preserve current admission state; no implied in-place durable/provider upgrade.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Config may compare qualified registry, resource and core evidence when publishing EffectiveProfile epoch; no direct server/service restart, catalog migration or storage rewrite dependency. Reload cannot stand in for qualified format transition. Stale or unsupported candidate refuses before compare-and-publication and leaves current configuration/admission leases intact.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Effective generation worksheet.** Validate A/B against same predecessor and hold one admitted read snapshot while publishing A. Independent CAS/reader trace confirms exactly one generation advance and old snapshot behavior until release; stale B cannot reset predecessor or modify active values. Retain approved generation/refcount schedule and cleanup. Successful parsing of both candidates qualifies neither automatic reload nor migration.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R112 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-646B7F04C9137AE13EC5-813FFB0E44 | 12 | requirement_group |
| REQ-646B7F04C9137AE13EC5-6D2BA34116 | 17 | requirement_group |
| TEST-646B7F04C9137AE13EC5-A2E94225D0 | 22 | evidence_group |
| TEST-646B7F04C9137AE13EC5-045C4D0ACB | 61 | evidence_group |
| TEST-646B7F04C9137AE13EC5-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/config.md](../../../docs/implementation/crates/config.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: **PublishConfig(active generation, validated proposal, transition classification) → atomic effective generation or refusal.** Resolve complete immutable candidate first and compare expected generation atomically at publication. Two candidates checked at E: first accepted candidate publishes one successor; second is stale and must be revalidated. Active admission leases retain original pinned config; no hidden runtime migration. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Resolve named precedence and validate safety before applying future admission; do not silently mutate live semantics; existing IDs REQ-646B7F04C9137AE13EC5-813FFB0E44, REQ-646B7F04C9137AE13EC5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: **Dependency/authority guard:** Config may compare qualified registry, resource and core evidence when publishing EffectiveProfile epoch; no direct server/service restart, catalog migration or storage rewrite dependency. Reload cannot stand in for qualified format transition. Stale or unsupported candidate refuses before compare-and-publication and leaves current configuration/admission leases intact.; existing IDs TEST-646B7F04C9137AE13EC5-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R112; L78: **Failure decisions:** If candidate validation/proof mismatches before publication, reject with no epoch change and drop staging; retry only by fresh validation under current prerequisites. If valid candidate loses owner CAS, keep winner and pinned old readers, retire losing refs and never rebase quietly. If outcome delivery fails after owner publication, inspect live authorized generation rather than repeat publication. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: **Effective generation worksheet.** Validate A/B against same predecessor and hold one admitted read snapshot while publishing A. Independent CAS/reader trace confirms exactly one generation advance and old snapshot behavior until release; stale B cannot reset predecessor or modify active values. Retain approved generation/refcount schedule and cleanup. Successful parsing of both candidates qualifies neither automatic reload nor migration.; existing IDs TEST-646B7F04C9137AE13EC5-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-646B7F04C9137AE13EC5-813FFB0E44, REQ-646B7F04C9137AE13EC5-6D2BA34116 and existing verification identifiers TEST-646B7F04C9137AE13EC5-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Publish proposed effective configuration only after same-candidate validation, exact expected effective epoch and active lifecycle state are checked at the publication boundary. This updates configuration admission, not storage format or provider activation.

Related controlling paths: [validation.contract.md](validation.contract.md) · [config.md](../../../docs/implementation/crates/config.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md).


**REQ-646B7F04C9137AE13EC5-R152-01.** The reload publisher MUST treat an owner-mediated transition as staged even if its proposed setting values equal a known valid live-safe configuration; only the matching validation disposition and generation may authorize publication.

**TEST-646B7F04C9137AE13EC5-R152-01 (NotRun; verifies REQ-646B7F04C9137AE13EC5-R152-01).** NotRun: validate candidate X as live-safe, then submit candidate Y with the same resolved field values but a different transition classification and proof identity; publication count remains zero for Y and active generation stays unchanged.

**REQ-646B7F04C9137AE13EC5-R152-02.** The reload publisher MUST preserve any still-referenced old epoch until its admitted leases drain, and a refused or cancelled candidate MUST release only its own staging reservations.

**TEST-646B7F04C9137AE13EC5-R152-02 (NotRun; verifies REQ-646B7F04C9137AE13EC5-R152-02).** NotRun: retain an admission at epoch 14, cancel a staging proposal after validation, then publish separately validated successor 15; verify the admitted epoch-14 context is unchanged and cancelled candidate reservations are returned independently.

**Applicability:** Configuration reload decides eligibility for future admissions; physical format conversion and lifecycle activation are not reload-owned. A config proof is neither a storage recovery result nor a writer lease.

**Open before D4:** Exact Rust signature, immutable snapshot layout and concurrent owner publication proof remain implementation evidence requirements; no active runtime support claimed.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Treat the validated next snapshot as immutable pending state carrying expected active generation. Publication changes only the owner generation binding after current proof and admissibility agree; losers release their own staged resources and must not reclaim old readers' snapshot ownership. Explicit outcome resolution precedes a second publication after lost reply.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-646B7F04C9137AE13EC5-R193-01.** Concurrent equal-valued reloads remain distinct candidates with one winning expected generation.

**TEST-646B7F04C9137AE13EC5-R193-01 (NotRun; verifies REQ-646B7F04C9137AE13EC5-R193-01).** Candidate X and Y both based on G and yield equal fields; X wins, Y sees stale G, new readers get X, pinned old readers keep G, and Y cleanup never deletes X.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact immutable snapshot and generation representation, publication/resolve interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CFG1-FIXTURE-TRANSITION selected local contract

Own synchronous fixture transition Plan and Apply (private non-clone plan, exact borrowed fixture-instance marker, predecessor generation and report, new complete CFG0 report). Planning pure, no mutation. Apply exclusive &mut state, exact marker provenance via safe pointer equality of simultaneously borrowed distinct non-ZST marker, then compare generation+previous report and checked increment; only then replace fixed scalar report. No clone or reusable effect token; consumed plan only. Refuse stale/foreign/overflow without mutation, prior copied report remains historical. No live ConfigEpoch or external effect.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [loader.contract.md](loader.contract.md) · [lib.contract.md](lib.contract.md) · [config.contract.md](config.contract.md) · [defaults.contract.md](defaults.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-646B7F04C9137AE13EC5-R195-01.** Apply MUST consume exact plan and mutate fixture state only once for matching predecessor, with no alias by equal facts.

**TEST-646B7F04C9137AE13EC5-R195-01 (NotRun; verifies REQ-646B7F04C9137AE13EC5-R195-01).** State A generation7 and same-valued B different live markers; plan for A rejected by B; two plans for A from generation7: first ⇒8, second stale, unchanged 8; state at u64::MAX rejects overflow, no new state.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-config/src/reload.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CFG1-FIXTURE-TRANSITION. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-646B7F04C9137AE13EC5-R196-01.** Preserve exact approved role crates/samueldb-config/src/reload.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-646B7F04C9137AE13EC5-R196-01 (NotRun; verifies REQ-646B7F04C9137AE13EC5-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-config/src/reload.contract.md membership and scope CFG1-FIXTURE-TRANSITION with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 — One-shot sterile transition

**REQ-646B7F04C9137AE13EC5-R233-CFG-01.** Initialize only from checked complete Both fixture inspection, no partial projected report. Private state retains borrowed nonzero-sized marker established by exclusive constructor lifetime; privately planned immutable new report and exact predecessor report/generation, marker equality uses safe core::ptr::eq. Apply consumes original plan, checks marker and predecessor and checked successor before replacing scalar report once. No generation or runtime authority. Scope remains the previously approved CFG0-BUDGET-INSPECT and/or CFG1-FIXTURE-TRANSITION exact local candidate only. No actual repository Cargo activation or deployment qualification.

**TEST-646B7F04C9137AE13EC5-R233-CFG-01 (NotRun in design; verifies REQ-646B7F04C9137AE13EC5-R233-CFG-01).** Same-valued distinct state marker refusal, stale two plans, prior immutable copied report, overflow and missing cap/bad syntax unchanged, compile-negative forge/duplicate borrow/reuse and incomplete initial projection refusal. Standalone isolated exact source and feature build evidence recorded separately from this design.
