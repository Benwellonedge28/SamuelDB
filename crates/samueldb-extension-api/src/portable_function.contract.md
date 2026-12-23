---
document_id: "SDB-DOC-1D1759F8525A188E15BB"
title: "Rust contract: crates/samueldb-extension-api/src/portable_function.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/portable_function.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/portable_function.contract.md"
implementation_path: "crates/samueldb-extension-api/src/portable_function.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1D1759F8525A188E15BB-813FFB0E44","REQ-1D1759F8525A188E15BB-6D2BA34116","REQ-1D1759F8525A188E15BB-R153-01","REQ-1D1759F8525A188E15BB-R153-02","REQ-1D1759F8525A188E15BB-R165-01","REQ-1D1759F8525A188E15BB-R193-01","REQ-1D1759F8525A188E15BB-R195-01","REQ-1D1759F8525A188E15BB-R196-01","REQ-1D1759F8525A188E15BB-R196-02","REQ-1D1759F8525A188E15BB-R233-01"]
test_ids: ["TEST-1D1759F8525A188E15BB-A2E94225D0","TEST-1D1759F8525A188E15BB-4F0E64211D","TEST-1D1759F8525A188E15BB-765BC025D7","TEST-1D1759F8525A188E15BB-R153-01","TEST-1D1759F8525A188E15BB-R153-02","TEST-1D1759F8525A188E15BB-R165-01","TEST-1D1759F8525A188E15BB-R193-01","TEST-1D1759F8525A188E15BB-R195-01","TEST-1D1759F8525A188E15BB-R196-01","TEST-1D1759F8525A188E15BB-R196-02","TEST-1D1759F8525A188E15BB-R233-01"]
referenced_requirement_ids: ["F63"]
prior_document_sha256: "ec974fdac57fe1301112918a42e9720bbd6c910ab72d8eb82560e69676d50cc8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4d7756edff283da3b397a71f2959ad35718fb500ea9fe77bcda9ece83e22710f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1D1759F8525A188E15BB-813FFB0E44","REQ-1D1759F8525A188E15BB-6D2BA34116"],"dependency":["TEST-1D1759F8525A188E15BB-765BC025D7"],"verification":["TEST-1D1759F8525A188E15BB-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-1D1759F8525A188E15BB-R153-01","test":"TEST-1D1759F8525A188E15BB-R153-01","status":"NotRun"},{"requirement":"REQ-1D1759F8525A188E15BB-R153-02","test":"TEST-1D1759F8525A188E15BB-R153-02","status":"NotRun"},{"requirement":"REQ-1D1759F8525A188E15BB-R165-01","test":"TEST-1D1759F8525A188E15BB-R165-01","status":"NotRun"},{"requirement":"REQ-1D1759F8525A188E15BB-R193-01","test":"TEST-1D1759F8525A188E15BB-R193-01","status":"NotRun"},{"requirement":"REQ-1D1759F8525A188E15BB-R195-01","test":"TEST-1D1759F8525A188E15BB-R195-01","status":"NotRun"},{"requirement":"REQ-1D1759F8525A188E15BB-R196-01","test":"TEST-1D1759F8525A188E15BB-R196-01","status":"NotRun"},{"requirement":"REQ-1D1759F8525A188E15BB-R196-02","test":"TEST-1D1759F8525A188E15BB-R196-02","status":"NotRun"},{"requirement":"REQ-1D1759F8525A188E15BB-R233-01","test":"TEST-1D1759F8525A188E15BB-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact callable graph representation, durable materialization receipt and qualified extension graph."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-extension-api/src/portable_function.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/portable_function.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** [26-universality-work-packages](../../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized signed manifest and bounded typed input → validated result or activation proposal

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check deterministic imports, Safe Rust host/runtime profile, charge resources and validate output before use

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported/Denied on missing safe runtime or unapproved capability

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Plugin attempting unauthorized effect denied with no mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Extension identity and pure execution (R081)

Pin dependency graph and numeric context before admitting invocation; do not resolve a missing dependency to a newer version with the same signature. Preserve typed materialized results, not rerun instructions for recovery. A changed artifact behind the same ID must fail before executing the restored call.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**PinPortableCall(approved caller, exact program/dependency digests, numeric context, reserved grant) → immutable admitted invocation or refusal.** Check typed arguments, verified dependencies and current grant before allocating evaluation state. If one dependency is retired, name compatibility alone cannot substitute a different digest; never rerun previously committed materialization during recovery.

## Paired interface R092 · U09

[Integration rule U09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u09) · [Counterpart](../../../crates/samueldb-extension-api/src/permission.contract.md).

**U09 consumer ← Extension Permission (crates/samueldb-extension-api/src/permission.rs).** Require exact scoped execution grant before evaluating pinned program; require current release authorization separately after private result preparation. If revoked after computation, discard result and return no value; release computation and output grants exactly once without rerun.

## Implementation acceptance R096-OPS-11

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C11.** The same pinned pure dependency revision and admitted exact input return the registered typed result. If original dependency becomes unavailable, a current same-name revision with matching signature cannot replace it without requalification. Count no evaluator dispatch under stale binding and verify cleanup does not re-execute an already committed historical result.

## End-to-end schedule R100-O08-3

[Implementation schedule O08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o08) · [Step 1](../../../crates/samueldb-extension-api/src/version.contract.md#end-to-end-schedule-r100-o08-1) · [Step 2](../../../crates/samueldb-extension-api/src/compatibility.contract.md#end-to-end-schedule-r100-o08-2). Documentary acceptance only; not executed.

**O08 · Admit exact invocation.** Match exact artifact and dependency digests, typed input context, live optional-profile permission and budget before evaluation. A compatible default successor cannot replace missing pinned dependency. Supported exact run produces one private value under publication gate; failure frees grants and neither reruns historical effects nor activates a profile.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Portable-call signoff.** In separately qualified optional fixture capture actual artifact/dependency digests and evaluator entry trace. Remove one pinned dependency while leaving a same-name replacement available; verify zero evaluator start and no fallback version. Exact matching run produces typed private result; independently verify any output grant before treating it as published evidence.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Verify exact pinned pure dependency graph, opcode/numeric context and qualified invocation grant before evaluator admission. Feed only valid typed bounded inputs; published result passes separate scope check rather than exporting host capability. A same-name newer dependency cannot replace missing old digest or trigger historical rerun under this path; refuse unsupported, unqualified or stale bindings.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Missing dependency digest or context mismatch before evaluation fails regardless of a compatible-looking latest program. Release graph and input reservations. A valid computation whose disclosure is revoked has no emitted result and cannot be rerun to reconstruct historical committed effects. Retry only freshly admitted exact dependency set under authorized scope.

## Master clause reconciliation R120 M22-003

[Pinned master clause M22-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1101-L1101) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m22-003). Reviewed-partial; design only, runtime NotRun.

Version-bind each portable call to exact artifact, approved callable interface and pinned dependencies, separating logical function identity from immutable executable revision. Snapshot/history carrying an earlier revision must not silently call current latest. If the exact approved revision is retired/unavailable, refuse new evaluation; retained materialized values do not require reexecution and are not replaced.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** PEX1 stable pinned artifacts and bounded exact invocation are optional after G1-V. Qualify exact dependency closure, numeric context and current entitlement, including stale same-name dependency refusal. Until proof, reject instead of rebinding latest or executing native. Artifact, effect or cost-context change requires a fresh exact binding and independent qualification.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Resolve exact artifact/dependency proof via admitted extension and registry/core/security boundaries; no query/storage/WAL internals to rebind a missing protected dependency or rerun historical effects. If exact qualified reference or allowed output unavailable, refuse/discard private value; never choose a same-name provider or grant alternative execution.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Pinned invocation worksheet.** Register synthetic pure function of exact typed integer inputs pinned to one artifact and dependency version. Correct bound call returns independent expected rational 1/3. Remove original dependency while another same-named compatible-looking revision remains; verify zero evaluator entry and no automatic rebinding. Store exact digest/type/budget identity and qualified projected result only.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/portable_function.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1D1759F8525A188E15BB-813FFB0E44 | 12 | requirement_group |
| REQ-1D1759F8525A188E15BB-6D2BA34116 | 17 | requirement_group |
| TEST-1D1759F8525A188E15BB-A2E94225D0 | 22 | evidence_group |
| TEST-1D1759F8525A188E15BB-4F0E64211D | 55 | evidence_group |
| TEST-1D1759F8525A188E15BB-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: **PinPortableCall(approved caller, exact program/dependency digests, numeric context, reserved grant) → immutable admitted invocation or refusal.** Check typed arguments, verified dependencies and current grant before allocating evaluation state. If one dependency is retired, name compatibility alone cannot substitute a different digest; never rerun previously committed materialization during recovery. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check deterministic imports, Safe Rust host/runtime profile, charge resources and validate output before use; existing IDs REQ-1D1759F8525A188E15BB-813FFB0E44, REQ-1D1759F8525A188E15BB-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: **Dependency/authority guard:** Resolve exact artifact/dependency proof via admitted extension and registry/core/security boundaries; no query/storage/WAL internals to rebind a missing protected dependency or rerun historical effects. If exact qualified reference or allowed output unavailable, refuse/discard private value; never choose a same-name provider or grant alternative execution.; existing IDs TEST-1D1759F8525A188E15BB-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: **Failure decisions:** Missing dependency digest or context mismatch before evaluation fails regardless of a compatible-looking latest program. Release graph and input reservations. A valid computation whose disclosure is revoked has no emitted result and cannot be rerun to reconstruct historical committed effects. Retry only freshly admitted exact dependency set under authorized scope. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: **Pinned invocation worksheet.** Register synthetic pure function of exact typed integer inputs pinned to one artifact and dependency version. Correct bound call returns independent expected rational 1/3. Remove original dependency while another same-named compatible-looking revision remains; verify zero evaluator entry and no automatic rebinding. Store exact digest/type/budget identity and qualified projected result only.; existing IDs TEST-1D1759F8525A188E15BB-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1D1759F8525A188E15BB-813FFB0E44, REQ-1D1759F8525A188E15BB-6D2BA34116 and existing verification identifiers TEST-1D1759F8525A188E15BB-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

PinPortableCall admits exact program and dependency digests, typed arguments, frozen numeric context and current reservation.

Controlling and related design paths: [permission.contract.md](permission.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [lifecycle.contract.md](lifecycle.contract.md).

### Normative behaviour and paired acceptance

**REQ-1D1759F8525A188E15BB-R153-01.** Retired dependency MUST NOT be replaced using matching name or display version.

**TEST-1D1759F8525A188E15BB-R153-01 (NotRun; verifies REQ-1D1759F8525A188E15BB-R153-01).** NotRun: Pin function F to dependency digest A; retire A and expose digest B with same name. Assert refusal before runner allocation.

**REQ-1D1759F8525A188E15BB-R153-02.** A private portable result MUST require separate current release authorization and MUST NOT rerun during committed-materialization recovery.

**TEST-1D1759F8525A188E15BB-R153-02 (NotRun; verifies REQ-1D1759F8525A188E15BB-R153-02).** NotRun: Lose reply after recorded materialization; recover original identity after grant revocation. Assert no new evaluation or second materialized effect.

### Applicability and remaining decisions

Program and dependency identity are immutable for an invocation; lifecycle owns versions and pure evaluator owns interpretation.

**Open before D4:** Exact executable materialization receipt interface and qualified dependencies remain open.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md).

**REQ-1D1759F8525A188E15BB-R165-01.** Portable-function adaptation MUST bind declared semantics, exact function version, typed argument/result contract and numeric context before execution; validate privately and recheck current authorization before releasing a result, never silently switch provider/version.

**TEST-1D1759F8525A188E15BB-R165-01 (NotRun; verifies REQ-1D1759F8525A188E15BB-R165-01).** NotRun: Prepared call binds v1 with an exact rational result; provider hands back v2 rounded decimal with matching display text; refuse without partial output or fallback.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Bind invocation to exact materialized portable definition, admitted typed arguments and numeric/cost context; private success from evaluation is not durable publication. If a materialization outcome is ambiguous, resolve original operation and version before permitting any new invocation that would rely on changed materialization.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [pure_eval.contract.md](pure_eval.contract.md) · [pure_validation.contract.md](pure_validation.contract.md).

**REQ-1D1759F8525A188E15BB-R193-01.** A same-named replacement definition cannot satisfy old invocation or resolve ambiguous materialization.

**TEST-1D1759F8525A188E15BB-R193-01 (NotRun; verifies REQ-1D1759F8525A188E15BB-R193-01).** Function F v2 is staged after uncertain v1 materialization; use of old receipt resolves v1 only, and no implicit F v2 execution or duplicate v1 commit occurs.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact callable graph representation, durable materialization receipt and qualified extension graph..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own local typed Boolean input/output adaptation only, requiring exact validated descriptor graph and admitted argument length; output bool copied after successful metered private result (no materialization, no data owner receipt). Excludes numeric/decimal/record/fold and engine/language bridge. No fallback to alternate definition.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](manifest.contract.md) · [version.contract.md](version.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [capability.contract.md](capability.contract.md) · [pure_validation.contract.md](pure_validation.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [extension.contract.md](extension.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-1D1759F8525A188E15BB-R195-01.** Adapter MUST bind actual validated graph and reject incorrect arity without an alternate function.

**TEST-1D1759F8525A188E15BB-R195-01 (NotRun; verifies REQ-1D1759F8525A188E15BB-R195-01).** Validated graph expects one bool; empty args refuses; correct one arg with valid budget returns scalar bool, not receipt.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/portable_function.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1D1759F8525A188E15BB-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/portable_function.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1D1759F8525A188E15BB-R196-01 (NotRun; verifies REQ-1D1759F8525A188E15BB-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/portable_function.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. ext0-bool-desc -> tests/integration/portable_functions.rs (relative ../../../tests/integration/portable_functions.rs).

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [portable_functions.contract.md](../../../tests/integration/portable_functions.contract.md).

**REQ-1D1759F8525A188E15BB-R196-02.** crates/samueldb-extension-api/src/portable_function.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-1D1759F8525A188E15BB-R196-02 (NotRun; verifies REQ-1D1759F8525A188E15BB-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/portable_functions.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Exact arity owner-local Boolean adaptation

**REQ-1D1759F8525A188E15BB-R233-01.** Accept only immutable checked graph with same exact arity, prepaid caller scratch and explicit visit fuel; return local Boolean, not execution authority. No numeric/record/foreign bridge or fallback.

**TEST-1D1759F8525A188E15BB-R233-01 (NotRun; verifies REQ-1D1759F8525A188E15BB-R233-01).** Argument(0) false/true matches independent truth table with fuel1; empty args refuses regardless of capacity; private named attachment under exact EXT0 unit only.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
