---
document_id: "SDB-DOC-63A38A7DF9F9E8CA960C"
title: "Rust contract: crates/samueldb-server/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/lib.contract.md"
implementation_path: "crates/samueldb-server/src/lib.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-63A38A7DF9F9E8CA960C-813FFB0E44","REQ-63A38A7DF9F9E8CA960C-6D2BA34116","REQ-63A38A7DF9F9E8CA960C-R154-01","REQ-63A38A7DF9F9E8CA960C-R154-02","REQ-63A38A7DF9F9E8CA960C-R193-01","REQ-63A38A7DF9F9E8CA960C-R195-01","REQ-63A38A7DF9F9E8CA960C-R196-01","REQ-63A38A7DF9F9E8CA960C-R196-02","REQ-63A38A7DF9F9E8CA960C-R235-01","REQ-63A38A7DF9F9E8CA960C-R236-01"]
test_ids: ["TEST-63A38A7DF9F9E8CA960C-A2E94225D0","TEST-63A38A7DF9F9E8CA960C-55116AEEF9","TEST-63A38A7DF9F9E8CA960C-66BC268FF8","TEST-63A38A7DF9F9E8CA960C-R154-01","TEST-63A38A7DF9F9E8CA960C-R154-02","TEST-63A38A7DF9F9E8CA960C-R193-01","TEST-63A38A7DF9F9E8CA960C-R195-01","TEST-63A38A7DF9F9E8CA960C-R196-01","TEST-63A38A7DF9F9E8CA960C-R196-02","TEST-63A38A7DF9F9E8CA960C-R235-01","TEST-63A38A7DF9F9E8CA960C-R236-01"]
referenced_requirement_ids: ["F21","F24","F25","F26"]
prior_document_sha256: "10b00733e1d0e03edef2a4a1e9ae26e56e83148f45ae64f03e1a9e23f0f8c46c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "340cfcbae84dcb25371b99f00f36f7799490b0e23098324b161025bbf3ecb963"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-63A38A7DF9F9E8CA960C-813FFB0E44","REQ-63A38A7DF9F9E8CA960C-6D2BA34116"],"dependency":["TEST-63A38A7DF9F9E8CA960C-66BC268FF8"],"verification":["TEST-63A38A7DF9F9E8CA960C-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-63A38A7DF9F9E8CA960C-R154-01","test":"TEST-63A38A7DF9F9E8CA960C-R154-01","status":"NotRun"},{"requirement":"REQ-63A38A7DF9F9E8CA960C-R154-02","test":"TEST-63A38A7DF9F9E8CA960C-R154-02","status":"NotRun"},{"requirement":"REQ-63A38A7DF9F9E8CA960C-R193-01","test":"TEST-63A38A7DF9F9E8CA960C-R193-01","status":"NotRun"},{"requirement":"REQ-63A38A7DF9F9E8CA960C-R195-01","test":"TEST-63A38A7DF9F9E8CA960C-R195-01","status":"NotRun"},{"requirement":"REQ-63A38A7DF9F9E8CA960C-R196-01","test":"TEST-63A38A7DF9F9E8CA960C-R196-01","status":"NotRun"},{"requirement":"REQ-63A38A7DF9F9E8CA960C-R196-02","test":"TEST-63A38A7DF9F9E8CA960C-R196-02","status":"NotRun"},{"requirement":"REQ-63A38A7DF9F9E8CA960C-R235-01","test":"TEST-63A38A7DF9F9E8CA960C-R235-01","status":"NotRun"},{"requirement":"REQ-63A38A7DF9F9E8CA960C-R236-01","test":"TEST-63A38A7DF9F9E8CA960C-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact feature-selected source graph and qualified host factory capabilities remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun."}
approved_design_scopes: ["SERVER-LIFE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-server/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/lib.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for server; bind declared sibling modules (admission, connection, listener, request, server, session, session_manager, shutdown), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Client and server authority handoff (R081)

Export composed lifecycle and scoped admission entry points only; neither import nor server construction may open public listeners before startup qualification. A crate consumer given a server configuration cannot construct a ready session or bypass request validation through re-exported internals.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CreateServiceBuilder(approved profile identity, qualified lifecycle factories) → inert builder or unsupported.** Expose only public composition boundary; recovery, listener open and publication are explicit later operations. Constructing a supported builder leaves no network and storage handles open; unsupported profile returns before factory invocation, and no path exports a way to forge a ready session.

## Paired interface R092 · U06

[Integration rule U06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u06) · [Counterpart](../../../crates/samueldb-config/src/lib.contract.md).

**U06 consumer ← Config Library (crates/samueldb-config/src/lib.rs).** Require admitted EffectiveConfig evidence compatible with exact builder factories and profile before explicit startup. Passing a redacted or old effective-view projection does not qualify builder configuration or open listeners. Release preliminary resources on rejection without switching to defaults.

## Implementation acceptance R097-OPS-33

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D33.** Building a service for a qualified profile produces an inert object and zero open listeners until explicit readiness sequence. Constructing with an unsupported protected writer profile refuses before any factory dispatch. Dropping either state releases owned setup refs and must not change existing session/transaction dispositions.

## End-to-end schedule R102-O02-1

[Implementation schedule O02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o02) · [Step 2](../../../crates/samueldb-server/src/server.contract.md#end-to-end-schedule-r102-o02-2) · [Step 3](../../../crates/samueldb-error/src/error_category.contract.md#end-to-end-schedule-r102-o02-3). Documentary acceptance only; not executed.

**O02 · Prepare lifecycle.** With qualified G1-V local-only fixture or independently admitted server profile, construct builder from explicitly admitted config but do not bind listeners at import/build. An unsupported protected writer request calls no factories. A correct builder transfers only the selected bounded lifecycle configuration through the explicit startup route.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Service façade sign-off.** Observe actual builder/factory, recovery and listener entry counts through independently controlled qualification. Inert supported composition creates no open listener/session. Missing required profile proof or protected writable demand refuses before runtime activation, no insecure fallback; public exports cannot construct a ready route directly.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Form ServiceState from qualified EffectiveProfile, recovered owner and platform/transport evidence ahead of explicit endpoint publication. Export lifecycle and scoped request interfaces, not arbitrary ready Session construction. Missing dependency leaves builder inert and unsupported; importing façade does not bind listener or start recovery, and no protected writable fallback is enabled.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported effective profile or missing lifecycle proof blocks startup before opening or publishing readiness; close partially supplied safe bootstrap resources as owner declares. An already accepted runtime request remains under its own owner on service failure. Retry through new qualified startup generation rather than forcing ready/session, changing transport protection or copying stale grants.

## Master clause reconciliation R120 M25-002

[Pinned master clause M25-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1162-L1162) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m25-002). Reviewed-partial; design only, runtime NotRun.

Separate database creation intent from service builder construction and opening an existing directory. Qualified creation requires explicit supported profile, stable fresh database identity and owner-approved target scope before publishing an open handle. Existing or ambiguously owned target refuses implicit creation or replacement; no development fallback can satisfy missing production custody or persistence evidence.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Hosted lifecycle façade is optional and not first G1-V API qualification. Startup admissibility requires actual approved EffectiveProfile, owner-custody/recovery proof and qualified endpoints; inert builder compilation proves none. Keep service startup and sessions disabled if unqualified, with no implicit protected writer or alternate transport; requalify target closure separately.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Export admitted ServiceState, Session, RequestRouter and Health without re-exporting provider internals or adding client, CLI, registry or extension-api edges. Allowed platform/config/recovery/security authorities supply startup proof through explicit composition. Missing required generation/profile blocks readiness; no import, builder or decoded message can forge live admission.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**Service façade worksheet.** Approved hosted fixture can construct inert builder using public service interfaces with zero sockets/session opens until explicit independently qualified startup. An unsupported protected writer profile or inert decoded Request cannot construct a ready Session or start factories. Record actual exports and separate builder/factory/lifecycle observations; no runtime qualification inferred from successful facade compilation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Client and server authority handoff (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Client and server authority handoff (R081) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-63A38A7DF9F9E8CA960C-813FFB0E44 | 12 | requirement_group |
| REQ-63A38A7DF9F9E8CA960C-6D2BA34116 | 17 | requirement_group |
| TEST-63A38A7DF9F9E8CA960C-A2E94225D0 | 22 | evidence_group |
| TEST-63A38A7DF9F9E8CA960C-55116AEEF9 | 55 | evidence_group |
| TEST-63A38A7DF9F9E8CA960C-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **CreateServiceBuilder(approved profile identity, qualified lifecycle factories) → inert builder or unsupported.** Expose only public composition boundary; recovery, listener open and publication are explicit later operations. Constructing a supported builder leaves no network and storage handles open; unsupported profile returns before factory invocation, and no path exports a way to forge a ready session. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for server; bind declared sibling modules (admission, connection, listener, request, server, session, session_manager, shutdown), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-63A38A7DF9F9E8CA960C-813FFB0E44, REQ-63A38A7DF9F9E8CA960C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: **Dependency/authority guard:** Export admitted ServiceState, Session, RequestRouter and Health without re-exporting provider internals or adding client, CLI, registry or extension-api edges. Allowed platform/config/recovery/security authorities supply startup proof through explicit composition. Missing required generation/profile blocks readiness; no import, builder or decoded message can forge live admission.; existing IDs TEST-63A38A7DF9F9E8CA960C-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: **Failure decisions:** Unsupported effective profile or missing lifecycle proof blocks startup before opening or publishing readiness; close partially supplied safe bootstrap resources as owner declares. An already accepted runtime request remains under its own owner on service failure. Retry through new qualified startup generation rather than forcing ready/session, changing transport protection or copying stale grants. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: **Service façade worksheet.** Approved hosted fixture can construct inert builder using public service interfaces with zero sockets/session opens until explicit independently qualified startup. An unsupported protected writer profile or inert decoded Request cannot construct a ready Session or start factories. Record actual exports and separate builder/factory/lifecycle observations; no runtime qualification inferred from successful facade compilation.; existing IDs TEST-63A38A7DF9F9E8CA960C-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-63A38A7DF9F9E8CA960C-813FFB0E44, REQ-63A38A7DF9F9E8CA960C-6D2BA34116 and existing verification identifiers TEST-63A38A7DF9F9E8CA960C-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Server façade with configured admission, listener/session and lifecycle entry points.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md).

### Normative behaviour and paired acceptance

**REQ-63A38A7DF9F9E8CA960C-R154-01.** MUST expose only documented service lifecycle and typed routing surfaces, not private provider validators or unrestricted session constructors

**TEST-63A38A7DF9F9E8CA960C-R154-01 (NotRun; verifies REQ-63A38A7DF9F9E8CA960C-R154-01).** NotRun: compile consumer against minimal server and attempt direct grant-construction import; assert unavailable

**REQ-63A38A7DF9F9E8CA960C-R154-02.** MUST avoid opening a listener or acquiring writer authority merely by importing server public library

**TEST-63A38A7DF9F9E8CA960C-R154-02 (NotRun; verifies REQ-63A38A7DF9F9E8CA960C-R154-02).** NotRun: load server crate with dormant provider config and spy on bind/acquire calls; assert zero activity

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Composition builder accepts explicit approved capability profile and dependency factories as inert configuration. Construction does not bind listener, recover storage or issue session. Startup owner validates complete profile plus actual provider evidence; unsupported factory cannot be invoked as fallback.

Readiness: targeted design refinement only. Exact feature-selected source graph and qualified host factory capabilities remain open. No activation or implementation conformance is claimed.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-63A38A7DF9F9E8CA960C-R193-01.** Server façade MUST separate inert builder creation from startup side effects and capability-bearing route publication.

**TEST-63A38A7DF9F9E8CA960C-R193-01 (NotRun; verifies REQ-63A38A7DF9F9E8CA960C-R193-01).** Build with supported-shaped but unqualified provider descriptor, observe zero listener/storage factory calls until separately requested startup, then refuse before ready publication.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact feature-selected source graph and qualified host factory capabilities remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose only fixed-size startup/session/drain reference transition; zero live builder/provider factories, auth token or network access.

Scoped only to SERVER-LIFE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [363-r054-connection-lifecycle-contract.md](../../../docs/implementation/363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**REQ-63A38A7DF9F9E8CA960C-R195-01.** Server fixture facade MUST not publish Ready capability from pure state.

**TEST-63A38A7DF9F9E8CA960C-R195-01 (NotRun; verifies REQ-63A38A7DF9F9E8CA960C-R195-01).** SL0-01 ReadyCandidate cannot accept real listener or owner request.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-server/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SERVER-LIFE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-63A38A7DF9F9E8CA960C-R196-01.** Preserve exact approved role crates/samueldb-server/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-63A38A7DF9F9E8CA960C-R196-01 (NotRun; verifies REQ-63A38A7DF9F9E8CA960C-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-server/src/lib.contract.md membership and scope SERVER-LIFE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Expose actual typed LocalService over Core-owned admitted DatabaseHandle and narrow StartLocal/ReadLocal/Shutdown, consuming opaque handles without re-exporting raw tokens or concrete provider. No listener/session modules or user-facing real W1.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [368-r054-first-server-handoff.md](../../../docs/implementation/368-r054-first-server-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [main.contract.md](../../../apps/samueldb-server/src/main.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-63A38A7DF9F9E8CA960C-R196-02.** Local service facet MUST not allow unadmitted constructors or mock authority.

**TEST-63A38A7DF9F9E8CA960C-R196-02 (NotRun; verifies REQ-63A38A7DF9F9E8CA960C-R196-02).** SL1-01/05 actual typed owner handle path; raw unqualified fake handle impossible; no listener export.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-63A38A7DF9F9E8CA960C-R235-01: Only nine exact local SERVER-LIFE0 roles, zero edges and no server runtime.

TEST-63A38A7DF9F9E8CA960C-R235-01: Three native fixed-scalar lifecycle tests and private state fabrication compile-negative. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.


## Revision 236 — Selected local implementation

Exact five-role local service facet: library, server, request, admission, shutdown. Original fixture retains all nine roles only under its original selector. Local service exported independently; mixed selectors refuse.

**REQ-63A38A7DF9F9E8CA960C-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-63A38A7DF9F9E8CA960C-R236-01 (NotRun contractual register; verifies REQ-63A38A7DF9F9E8CA960C-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.
