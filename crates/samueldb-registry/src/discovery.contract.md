---
document_id: "SDB-DOC-8EFCD39D48104631579A"
title: "Rust contract: crates/samueldb-registry/src/discovery.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/discovery.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/discovery.contract.md"
implementation_path: "crates/samueldb-registry/src/discovery.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8EFCD39D48104631579A-813FFB0E44","REQ-8EFCD39D48104631579A-6D2BA34116","REQ-8EFCD39D48104631579A-R149-01","REQ-8EFCD39D48104631579A-R149-02","REQ-8EFCD39D48104631579A-R193-01","REQ-8EFCD39D48104631579A-R196-01","REQ-8EFCD39D48104631579A-R197-01"]
test_ids: ["TEST-8EFCD39D48104631579A-A2E94225D0","TEST-8EFCD39D48104631579A-55116AEEF9","TEST-8EFCD39D48104631579A-66BC268FF8","TEST-8EFCD39D48104631579A-R149-01","TEST-8EFCD39D48104631579A-R149-02","TEST-8EFCD39D48104631579A-R193-01","TEST-8EFCD39D48104631579A-R196-01","TEST-8EFCD39D48104631579A-R197-01"]
referenced_requirement_ids: ["F01","F53"]
prior_document_sha256: "20b0dbe068b0f496328c513c701969bbd53095e7da75c333ab5e942cb6844a67"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "61be8540e357b8666b399d521c17c50f487a9bd0b6d77be5dc0b09752f4ff1ad"
paired_requirement_tests: [{"requirement":"REQ-8EFCD39D48104631579A-R149-01","test":"TEST-8EFCD39D48104631579A-R149-01","status":"NotRun"},{"requirement":"REQ-8EFCD39D48104631579A-R149-02","test":"TEST-8EFCD39D48104631579A-R149-02","status":"NotRun"},{"requirement":"REQ-8EFCD39D48104631579A-R193-01","test":"TEST-8EFCD39D48104631579A-R193-01","status":"NotRun"},{"requirement":"REQ-8EFCD39D48104631579A-R196-01","test":"TEST-8EFCD39D48104631579A-R196-01","status":"NotRun"},{"requirement":"REQ-8EFCD39D48104631579A-R197-01","test":"TEST-8EFCD39D48104631579A-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact discovery identity/origin proof and freshness policy."}
r196_review: {"disposition":"REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["REG0-OBSERVATION: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-registry/src/discovery.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/discovery.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded peer/provider observation and verified identity context → inert discovery observation or refusal.

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Normalize observed descriptors under the current discovery context. Before returning an inert observation, check source identity, observation epoch and budget. Discovery does not stage snapshots or logs, fence existing owners, issue write capability or commit topology.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject stale, unauthenticated or out-of-budget observations without staging topology or exposing ownership evidence.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A discovered untrusted node never votes or accepts writes
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Emit proposals or observations, not membership decisions. Require verified identity and observed epoch; a peer at a reused network address cannot inherit committed authority or old fencing rights.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CollectCandidate(origin descriptor, versioned enrollment context, bounded discovery input) → inert candidate or refusal.** Separate observation from owner trust and registration. Duplicate public name under distinct authenticated origins cannot promote the later record; an observed address is not a capability port or authorization to connect.

## Paired interface R089 · O12

[Integration rule O12](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o12) · [Counterpart](../../../crates/samueldb-cli/src/commands/cluster.contract.md).

**O12 producer → CLI Cluster command (crates/samueldb-cli/src/commands/cluster.rs).** Project optional scoped discovery observations to topology inspection only; first authenticate observation origin and constrain staleness and output scope. Same address with different peer identity is an independent observation and confers no membership. Release inspection lease on refusal; do not route observation directly to apply.

## Implementation acceptance R096-OPS-18

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C18.** Observe two peers sharing a locator but different verified origins and observed generations. Return separate inert observations as allowed; unverified second claimant never inherits the first's active binding. Fixture instrumentation shows zero candidate activation, topology fencing and write-capability acquisitions even when observation succeeds.

## End-to-end schedule R100-O04-1

[Implementation schedule O04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o04) · [Step 2](../../../crates/samueldb-registry/src/negotiation.contract.md#end-to-end-schedule-r100-o04-2) · [Step 3](../../../crates/samueldb-registry/src/registry.contract.md#end-to-end-schedule-r100-o04-3). Documentary acceptance only; not executed.

**O04 · Observe.** Collect inert eligible descriptor evidence for origin A under approved observation profile. Same locator used by origin B does not merge identities or qualify it. Dispose discovery refs without staging registration or borrowing a port.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Discovery sign-off.** Record two observations with same display locator but distinct origin/epoch, and independently inspect authority/membership and live provider generation before and after. Only current trusted observation appears permitted scope; no snapshot staging, vote, write grant or activation occurs. A UI showing “recognized” cannot establish owner trust or assignment.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Gather bounded scoped observations and verified origins into inert candidate metadata, not membership or active provider state. Return exact observed generation and identity to qualification/inspection only. An address or display name cannot grant tenancy, staging, active code or writer authority; unresolved/unauthenticated discovery refuses before registration and creates no transport fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Stale or unverified origin may not produce trusted observation, and matching locator cannot transfer a current qualification or topology vote. Release evidence/sample handles without staging state. Retry only with fresh bounded verification from explicitly admitted source; an already printed inert discovery record is not a registration ticket or permission to connect.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/registry.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

An observed provider origin must record approved provenance and observed generation independently from its locator. Discovery metadata supports inert inspection or qualified staging proposal, not registration or activation. If conflicting origin reuse cannot be verified, preserve nondisclosing ambiguity/refusal; do not probe by opening executable port or extend an old scope to the new locator.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Optional bounded provider discovery may qualify independently as inert metadata and is not required for direct G1-V with explicitly supplied provider. Verify origin/generation evidence, same-locator different-origin refusal and zero registration/activation calls. If absent, keep discovery disabled; no ambient scan, address-based trust or runtime provider substitution.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** The allowed resource/error dependencies support bounded inert observations only; no cluster, platform networking or active provider dependency to scan, enroll or stage snapshots. Missing verified origin denotes unqualified/stale candidate. Same display locator cannot acquire a port, topology authority or prior provider identity.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**Inert discovery worksheet.** Two synthetic origins O1 and O2 report identical display locator with independently verified identities/generations. Expected scoped view keeps them distinct; unverified admission or stale origin contributes no trusted candidate qualification. Instrument actual topology, registration and runtime factory counters and require zero stage/activation/vote or writer calls. Retain safe observation provenance and cleanup counts without publishing hidden origins.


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
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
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
| REQ-8EFCD39D48104631579A-813FFB0E44 | 12 | requirement_group |
| REQ-8EFCD39D48104631579A-6D2BA34116 | 17 | requirement_group |
| TEST-8EFCD39D48104631579A-A2E94225D0 | 22 | evidence_group |
| TEST-8EFCD39D48104631579A-55116AEEF9 | 55 | evidence_group |
| TEST-8EFCD39D48104631579A-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Bounded caller-supplied provider/peer observations and verified origin/epoch context → inert qualified observation or refusal. Registry consumes only inert identity and descriptor evidence, not ambient transport scanning or enrollment authority.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [descriptor.contract.md](descriptor.contract.md) · [registration.contract.md](registration.contract.md) · [registry.contract.md](registry.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md).

### Normative behaviour and paired verification

**REQ-8EFCD39D48104631579A-R149-01.** MUST check verified origin and current observation context before emitting a trusted discovery record; address/name equality is not stable identity or placement authority. Preserve independently scoped observations when one locator is reused, rather than transferring old fencing, trust or enrollment.

**TEST-8EFCD39D48104631579A-R149-01 (NotRun; verifies REQ-8EFCD39D48104631579A-R149-01).** At observation epoch 11 provide two synthetic origins O1/O2 with identical printable locator L and distinct verified IDs. Each admitted observation remains distinct under its own origin context. O2 with no verified identity and an expired epoch refuses even though L previously belonged to O1; active bindings, membership and fencing records stay unchanged.

**REQ-8EFCD39D48104631579A-R149-02.** MUST bound discovery input and projection using its supplied grant and release temporary observations/evidence handles on cancellation or refusal. A valid observation is not a staged plan, port loan, membership decision or permission to connect; no automatic transport fallback.

**TEST-8EFCD39D48104631579A-R149-02 (NotRun; verifies REQ-8EFCD39D48104631579A-R149-02).** Under a finite two-candidate grant feed a third observation requiring additional unapproved capacity and then cancel before output. Refuse the out-of-grant item or stop according to qualified collection policy, release temporary holds, expose no unverified candidate as active, and show independent counters: zero network connects, enrollments, snapshot staging or factory starts.

### Applicability and open decisions

G1-V is in-process with injected qualified handles; peer discovery and network services stay disabled. The observation contract is conditional on separately approved discovery profiles. Cluster/transport owners retain topology and networking effects.

**Open before D4:** Exact discovery scopes, origin proof/epoch sources, resource policy and permitted projection decisions require owner-specific review; no network scanning, enrollment or runtime profile activation has been performed.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Produce discovery observation scoped by verifier origin, observed locator, exact candidate identity and observation generation/expiry basis. Repeated locator may hold distinct evidence, with unavailable verification not treated as trusted. No discovery result acquires channel, membership or placement capability.

Controlling design references: [registry.md](../../../docs/implementation/crates/registry.md) · [network.contract.md](../../samueldb-platform/src/network.contract.md) · [audit.contract.md](../../samueldb-security/src/audit.contract.md).

**REQ-8EFCD39D48104631579A-R193-01.** Locator reuse does not transfer verified identity or trust.

**TEST-8EFCD39D48104631579A-R193-01 (NotRun; verifies REQ-8EFCD39D48104631579A-R193-01).** Previously trusted A at locator L is replaced by unverified B; new discovery observation cannot inherit A trust or enroll B; no network or write capability from observation.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact discovery identity/origin proof and freshness policy..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exact context and scoped observation normalization. Reject zero issuer/scope/candidate; compare issuer/scope/generation, require positive independently supplied origin fact, then observed<=current<=valid_through. Preserve separate candidate identity at reused opaque locator and timestamps; no automatic enrollment/connection, no cryptographic verification or clock. Output private normalized observation only.

Controlling design references: [registry.md](../../../docs/implementation/crates/registry.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md).

**REQ-8EFCD39D48104631579A-R196-01.** REG0 discovery MUST reject stale/foreign/unverified observation and preserve candidate identity independently of locator.

**TEST-8EFCD39D48104631579A-R196-01 (NotRun; verifies REQ-8EFCD39D48104631579A-R196-01).** REG0-D: observed5 valid10 current8 exact context returns inert candidate A; same locator candidate B separately returned; generation mismatch or origin missing refuses; current11 expired, no channel or membership action.

**Design handoff disposition:** REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-registry/src/discovery.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): REG0-OBSERVATION. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [registry.md](../../../docs/implementation/crates/registry.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8EFCD39D48104631579A-R197-01.** Preserve exact approved role crates/samueldb-registry/src/discovery.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8EFCD39D48104631579A-R197-01 (NotRun; verifies REQ-8EFCD39D48104631579A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-registry/src/discovery.contract.md membership and scope REG0-OBSERVATION with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Selected isolated implementation candidate

REG0 passive normalization validates nonzero identities and exact scope/issuer/generation, independently supplied origin fact and inclusive observed/current/valid_through interval. Distinct candidate at reused locator remains distinct. Two selected tests including 216 exact interval cases, strict Clippy, zero edges and mixed-selector refusal passed. No origin verification, connection, provider descriptor registration or membership.

Actual candidate evidence is recorded separately. All earlier approved roles and full production NotRun status are preserved. The scratch selector and build evidence remain separately recorded, not active workspace or runtime admission.
