---
document_id: "SDB-DOC-680300A1F458C2955364"
title: "Rust contract: apps/samueldb-server/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "apps/samueldb-server/src/main.rs"
contract_level: 4
design_path: "apps/samueldb-server/src/main.contract.md"
implementation_path: "apps/samueldb-server/src/main.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-680300A1F458C2955364-813FFB0E44","REQ-680300A1F458C2955364-6D2BA34116","REQ-680300A1F458C2955364-R154-01","REQ-680300A1F458C2955364-R154-02"]
test_ids: ["TEST-680300A1F458C2955364-A2E94225D0","TEST-680300A1F458C2955364-8B424E012D","TEST-680300A1F458C2955364-462CB555EF","TEST-680300A1F458C2955364-R154-01","TEST-680300A1F458C2955364-R154-02"]
referenced_requirement_ids: ["F01","F24","F26","P099"]
prior_document_sha256: "3b2c838e27cac7125703c15066290fbf7939d62f4efa22b3f24ce6656206acca"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d1ba796c8b36a75ecde4c5c801318b47dce3e7621ed52473fa895f9d84caa167"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-680300A1F458C2955364-813FFB0E44","REQ-680300A1F458C2955364-6D2BA34116"],"dependency":["TEST-680300A1F458C2955364-462CB555EF"],"verification":["TEST-680300A1F458C2955364-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-680300A1F458C2955364-R154-01","test":"TEST-680300A1F458C2955364-R154-01","status":"NotRun"},{"requirement":"REQ-680300A1F458C2955364-R154-02","test":"TEST-680300A1F458C2955364-R154-02","status":"NotRun"}]
---

# Rust contract: apps/samueldb-server/src/main.rs

**Status:** proposed design; source not included. **Target type:** Runtime composition.  
**Source:** `apps/samueldb-server/src/main.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F24](../../../docs/implementation/features/F24.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated profile, trusted host, data root and transport grants → service lifecycle.

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Compose safe providers, recover fenced store and check capability/readiness before accepting bound requests.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or unavailable on failed safe profile/auth/qualified durability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cold startup and failed recovery prove not-ready rejects writes; no automatic plaintext remote fallback.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Do not publish readiness merely because a socket opens: require matching startup instance, recovered stores, current storage fence and transport grants. Bind failure after recovery unwinds startup resources without plaintext or weaker-profile fallback.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M29-012](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-012).

A deployment provider supplies lifecycle adapters but cannot broaden data placement or transport grants. A startup layout requiring an unavailable residency-bound storage path stays unready; no transparent placement in another region or unsafe target.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**StartBoundService(approved profile, recovered storage generation, transport grants) → ready generation or startup failure.** Acquire network resources only under admitted transport, and publish readiness after successful recovery and generation validation. If the second required bind fails after the first, close both partial startup scope and owner startup leases; no fallback to an unprotected listener.

## Paired interface R090 · D01

[Integration rule D01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d01) · [Counterpart](../../../crates/samueldb-server/src/listener.contract.md).

**D01 producer → Server Listener (crates/samueldb-server/src/listener.rs).** After recovery and profile validation, furnish startup generation, verified ready evidence and exactly scoped transport grants. If recovery is ambiguous, furnish no ready bundle and close startup resources; a live socket is not recovery proof.

## Implementation acceptance R095-OPS-03

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B03.** Synthetic startup has two required listening addresses and qualified grants; recovery plus both binds yield one ready generation. In second fixture fail the second bind: no ready generation is published and first socket plus private startup leases close. No plaintext/alternate-address fallback and no claim that failed service launch invalidates prior durable outcomes.

## End-to-end schedule R098-O02-1

[Implementation schedule O02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o02) · [Step 2](../../../crates/samueldb-server/src/listener.contract.md#end-to-end-schedule-r098-o02-2) · [Step 3](../../../crates/samueldb-observability/src/health.contract.md#end-to-end-schedule-r098-o02-3). Documentary acceptance only; not executed.

**O02 · Prepare.** For one startup generation G recover the qualified store and require two approved transport endpoints, then proceed to listener preparation; do not expose ready on recovery success alone. Interrupt after recovery and before binds and confirm generation never publishes readiness. Existing recovery facts remain distinct from startup failure.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Startup sign-off.** Record profile, exact endpoints and startup generation from actual recovery and listener owners; collect the ready transition independently of any health label. Fail the second qualified endpoint after first privately binds and require no publication under that generation and no surviving first bind lease. Prior durable recovery evidence remains unchanged despite service admission failure.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Assemble qualified EffectiveProfile and platform endpoint grants before invoking recovery through the existing server composition path. Recovery owner provides generation/fence evidence; listener and lifecycle owners consume it before publication. Missing recovery, endpoint proof or required bind blocks startup and drains staged handles, never downgrades to anonymous transport or a different store.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Failure before qualified recovery/transport readiness leaves startup generation unready. If one of multiple private binds succeeds before another refuses, close private listeners and return startup failure without downgrading bind/custody. A fresh startup must obtain its own valid generation and complete readiness proofs; it cannot reuse a partially successful old listener as authority.

## Master clause reconciliation R121 M29-012

[Pinned master clause M29-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1250-L1250) · [Reconciliation register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m29-012). Reviewed-partial; design only, runtime NotRun.

Treat a deployment provider as configuration and lifecycle preparation, never as the service readiness authority. Provider may supply bounded listeners and scoped environment evidence only under already qualified profile; recovered startup generation and exact endpoint grants still gate publication. A deployment fallback cannot substitute region, writer mode or transport protection when a required capability is missing.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Hosted service entry is not a G1-V prerequisite. Qualify only when selected hosted profile, recovered scope/fence and complete qualified listeners all pass owner-observed startup/partial-bind control. If absent, keep service readiness unpublished and close staged binds; separately qualified direct embedded use cannot be advertised as hosted network support.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** App assembles admitted config and qualified server/lifecycle inputs through public server boundary, without bypassing recovery, platform or transport ownership through direct storage/WAL or client/SDK startup. Ready publication belongs to owning server generation. If dependencies or endpoint grants fail, close staged resources and never activate substitute storage or a weaker transport.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Startup worksheet.** Qualify exact hosted startup generation using independently admitted recovery and endpoint evidence. As negative control fail the second required endpoint after first privately binds. Capture actual admitted listener set, readiness owner transition and socket accounting; no public ready state or survivor when partial setup fails. No weaker transport retry or durability inference from startup.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-680300A1F458C2955364-813FFB0E44 | 12 | requirement_group |
| REQ-680300A1F458C2955364-6D2BA34116 | 17 | requirement_group |
| TEST-680300A1F458C2955364-A2E94225D0 | 22 | evidence_group |
| TEST-680300A1F458C2955364-8B424E012D | 61 | evidence_group |
| TEST-680300A1F458C2955364-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **StartBoundService(approved profile, recovered storage generation, transport grants) → ready generation or startup failure.** Acquire network resources only under admitted transport, and publish readiness after successful recovery and generation validation. If the second required bind fails after the first, close both partial startup scope and owner startup leases; no fallback to an unprotected listener. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Compose safe providers, recover fenced store and check capability/readiness before accepting bound requests.; existing IDs REQ-680300A1F458C2955364-813FFB0E44, REQ-680300A1F458C2955364-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: **Dependency/authority guard:** App assembles admitted config and qualified server/lifecycle inputs through public server boundary, without bypassing recovery, platform or transport ownership through direct storage/WAL or client/SDK startup. Ready publication belongs to owning server generation. If dependencies or endpoint grants fail, close staged resources and never activate substitute storage or a weaker transport.; existing IDs TEST-680300A1F458C2955364-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: **Failure decisions:** Failure before qualified recovery/transport readiness leaves startup generation unready. If one of multiple private binds succeeds before another refuses, close private listeners and return startup failure without downgrading bind/custody. A fresh startup must obtain its own valid generation and complete readiness proofs; it cannot reuse a partially successful old listener as authority. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Startup worksheet.** Qualify exact hosted startup generation using independently admitted recovery and endpoint evidence. As negative control fail the second required endpoint after first privately binds. Capture actual admitted listener set, readiness owner transition and socket accounting; no public ready state or survivor when partial setup fails. No weaker transport retry or durability inference from startup.; existing IDs TEST-680300A1F458C2955364-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-680300A1F458C2955364-813FFB0E44, REQ-680300A1F458C2955364-6D2BA34116 and existing verification identifiers TEST-680300A1F458C2955364-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified profile, recovered storage generation and granted transports → staged service generation/ready or refusal.

Controlling and related design paths: [lib.contract.md](../../../crates/samueldb-server/src/lib.contract.md) · [session.contract.md](../../../crates/samueldb-server/src/session.contract.md).

### Normative behaviour and paired acceptance

**REQ-680300A1F458C2955364-R154-01.** MUST publish readiness only after qualified recovery and all required transport binds

**TEST-680300A1F458C2955364-R154-01 (NotRun; verifies REQ-680300A1F458C2955364-R154-01).** NotRun: Simulate first private listener success and second required bind failure; close partial listeners and leave generation unready, no weaker substitute.

**REQ-680300A1F458C2955364-R154-02.** MUST require a fresh validated generation after aborted startup

**TEST-680300A1F458C2955364-R154-02 (NotRun; verifies REQ-680300A1F458C2955364-R154-02).** NotRun: Restart following partial startup; refuse reuse of old listener as proof until new recovery/transport qualification succeeds.

### Applicability and remaining decisions

Server app composition, no direct storage/WAL access or independent transport policy authority.

**Open before D4:** Actual generation fencing, startup resource cleanup and readiness publication evidence remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
