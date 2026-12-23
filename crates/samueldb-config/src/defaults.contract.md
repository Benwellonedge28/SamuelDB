---
document_id: "SDB-DOC-CD1B59D8ECB6649516CD"
title: "Rust contract: crates/samueldb-config/src/defaults.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-config/src/defaults.rs"
contract_level: 4
design_path: "crates/samueldb-config/src/defaults.contract.md"
implementation_path: "crates/samueldb-config/src/defaults.rs"
parent_contract: "docs/implementation/crates/config.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CD1B59D8ECB6649516CD-813FFB0E44","REQ-CD1B59D8ECB6649516CD-6D2BA34116","REQ-CD1B59D8ECB6649516CD-R153-01","REQ-CD1B59D8ECB6649516CD-R153-02","REQ-CD1B59D8ECB6649516CD-R165-01","REQ-CD1B59D8ECB6649516CD-R193-01","REQ-CD1B59D8ECB6649516CD-R194-01","REQ-CD1B59D8ECB6649516CD-R195-01","REQ-CD1B59D8ECB6649516CD-R195-02"]
test_ids: ["TEST-CD1B59D8ECB6649516CD-A2E94225D0","TEST-CD1B59D8ECB6649516CD-BD8C88C062","TEST-CD1B59D8ECB6649516CD-3C46EDE415","TEST-CD1B59D8ECB6649516CD-R153-01","TEST-CD1B59D8ECB6649516CD-R153-02","TEST-CD1B59D8ECB6649516CD-R165-01","TEST-CD1B59D8ECB6649516CD-R193-01","TEST-CD1B59D8ECB6649516CD-R194-01","TEST-CD1B59D8ECB6649516CD-R195-01","TEST-CD1B59D8ECB6649516CD-R195-02"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "140f5602546ffa26e1a41a9642acf3a5a3869398c4fbf5b3bb4b2781c6872d79"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "50c305b21af197fd79348980b08eb4645730dadcfd5efa64b0863adccf504ce9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-CD1B59D8ECB6649516CD-813FFB0E44","REQ-CD1B59D8ECB6649516CD-6D2BA34116"],"dependency":["TEST-CD1B59D8ECB6649516CD-3C46EDE415"],"verification":["TEST-CD1B59D8ECB6649516CD-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-CD1B59D8ECB6649516CD-R153-01","test":"TEST-CD1B59D8ECB6649516CD-R153-01","status":"NotRun"},{"requirement":"REQ-CD1B59D8ECB6649516CD-R153-02","test":"TEST-CD1B59D8ECB6649516CD-R153-02","status":"NotRun"},{"requirement":"REQ-CD1B59D8ECB6649516CD-R165-01","test":"TEST-CD1B59D8ECB6649516CD-R165-01","status":"NotRun"},{"requirement":"REQ-CD1B59D8ECB6649516CD-R193-01","test":"TEST-CD1B59D8ECB6649516CD-R193-01","status":"NotRun"},{"requirement":"REQ-CD1B59D8ECB6649516CD-R194-01","test":"TEST-CD1B59D8ECB6649516CD-R194-01","status":"NotRun"},{"requirement":"REQ-CD1B59D8ECB6649516CD-R195-01","test":"TEST-CD1B59D8ECB6649516CD-R195-01","status":"NotRun"},{"requirement":"REQ-CD1B59D8ECB6649516CD-R195-02","test":"TEST-CD1B59D8ECB6649516CD-R195-02","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact default registry, revision evolution semantics and activation authorization."}
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["CFG0-BUDGET-INSPECT: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-config/src/defaults.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-config/src/defaults.rs` · **Owner:** [config authority](../../../docs/implementation/crates/config.md) · **Origin:** Pinned blueprint.  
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

## Effective configuration and governed telemetry (R080)

Defaults provide typed seeds only, not approval, listener authority, trust roots or a plaintext fallback. A production profile lacking required TLS evidence does not inherit a development bind.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**SeedProfile(named build-supported profile, approved default revision, explicit test acknowledgement where needed) → typed inert defaults or refusal.** Validate every required field and preserve seed source labels before returning the candidate to config validation. Embedded development seed has no listener; absent production bind evidence cannot borrow loopback development defaults. No credential lookup, listener or provider activation during seeding.

## Paired interface R091 · K04

[Integration rule K04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k04) · [Counterpart](../../../crates/samueldb-client/src/client.contract.md).

**K04 producer → Client Profile Selection (crates/samueldb-client/src/client.rs).** Supply inert DefaultProfileSeed identifying named supported mode and per-field origins. A G1-V seed has no endpoint or durability claim; missing production settings never inject default external transport. Dispose staging on unsupported profile.

## Implementation acceptance R095-OPS-09

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B09.** Materialize embedded development defaults with network disabled and identity pinned to its shipped profile revision; candidate extraction acquires no service handles. Production config intentionally omits required transport authorization; validator cannot inherit a development-only loopback/test credential to make it ready. Confirm zero promoted snapshots and no credential lookup.

## End-to-end schedule R100-O01-1

[Implementation schedule O01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o01) · [Step 2](../../../crates/samueldb-config/src/loader.contract.md#end-to-end-schedule-r100-o01-2) · [Step 3](../../../crates/samueldb-config/src/lib.contract.md#end-to-end-schedule-r100-o01-3). Documentary acceptance only; not executed.

**O01 · Seed.** Select explicit embedded G1-V defaults with listener disabled and volatile mode, pinning the seed revision. Absent production credentials must not substitute an embedded or insecure profile. Seed retrieval performs no service operations and releases temporary field builders.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Profile seed sign-off.** Bind actual default revision and selected embedded development G1-V profile, independently observing provider counters during seed selection. Missing production credential or bind grant cannot import development defaults as deployment proof. On refusal prove zero credential retrieval, listener/writer creation and active-epoch advance, even if the seed parsed successfully.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Derive an inert typed seed from the explicitly selected build-supported profile revision. Give seed metadata to config composition, not admission authority. Required production bind, transport or custody proof remains externally approved and validated; absent evidence refuses rather than using embedded development values or opening network/storage during default selection.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported profile seed or missing mandatory production authority yields no startup-ready proof and no runtime leases; dispose inert construction state. A valid embedded development seed remains valid only for that admitted profile, never compensating for failed production bind or trust. Retry with explicitly approved target profile and real evidence instead of aliasing to another mode.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/01-profiles-and-defaults.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Default construction shall preserve source class for every output field and distinguish explicit disabling from unresolved required approval. A test seed may set an absent network provider deliberately; that absence is not evidence of permitted production transport. Read-inert seed must never consult credentials or open resources to infer profile success.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Explicit bounded volatile seed aligns with first G1-V and must be proven free of ambient credential/listener/storage startup in its qualified closure. Production, W1 and durable profile defaults do not substitute for explicit qualification. Required field absent means unavailable; no reinterpreting local development settings as hosted security proof.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Use compile-supported profile/default descriptors and allowed config resource/registry/core interfaces, not direct filesystem, deployment service or security key owner authority to seed defaults. Seed must be inert and marked by approved profile revision. Missing required credentials/settings refuses later profile admission; never pull ambient secrets or start a fallback network route.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Compare actual generated explicitly selected G1-V seed to fixture expectation of volatile-only local behavior; use independent no-credential-read/no-transport/no-filesystem-store counter from owner path. Attempt production configuration absent required approvals and verify no development fallback. Record exact seed revision and resolved profile behavior rather than assuming default structure equals runtime qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CD1B59D8ECB6649516CD-813FFB0E44 | 12 | requirement_group |
| REQ-CD1B59D8ECB6649516CD-6D2BA34116 | 17 | requirement_group |
| TEST-CD1B59D8ECB6649516CD-A2E94225D0 | 22 | evidence_group |
| TEST-CD1B59D8ECB6649516CD-BD8C88C062 | 55 | evidence_group |
| TEST-CD1B59D8ECB6649516CD-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/config.md](../../../docs/implementation/crates/config.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **SeedProfile(named build-supported profile, approved default revision, explicit test acknowledgement where needed) → typed inert defaults or refusal.** Validate every required field and preserve seed source labels before returning the candidate to config validation. Embedded development seed has no listener; absent production bind evidence cannot borrow loopback development defaults. No credential lookup, listener or provider activation during seeding. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Resolve named precedence and validate safety before applying future admission; do not silently mutate live semantics; existing IDs REQ-CD1B59D8ECB6649516CD-813FFB0E44, REQ-CD1B59D8ECB6649516CD-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: **Dependency guard:** Use compile-supported profile/default descriptors and allowed config resource/registry/core interfaces, not direct filesystem, deployment service or security key owner authority to seed defaults. Seed must be inert and marked by approved profile revision. Missing required credentials/settings refuses later profile admission; never pull ambient secrets or start a fallback network route.; existing IDs TEST-CD1B59D8ECB6649516CD-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: **Failure decisions:** Unsupported profile seed or missing mandatory production authority yields no startup-ready proof and no runtime leases; dispose inert construction state. A valid embedded development seed remains valid only for that admitted profile, never compensating for failed production bind or trust. Retry with explicitly approved target profile and real evidence instead of aliasing to another mode. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R131; L96: **First-build evidence:** Compare actual generated explicitly selected G1-V seed to fixture expectation of volatile-only local behavior; use independent no-credential-read/no-transport/no-filesystem-store counter from owner path. Attempt production configuration absent required approvals and verify no development fallback. Record exact seed revision and resolved profile behavior rather than assuming default structure equals runtime qualification.; existing IDs TEST-CD1B59D8ECB6649516CD-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-CD1B59D8ECB6649516CD-813FFB0E44, REQ-CD1B59D8ECB6649516CD-6D2BA34116 and existing verification identifiers TEST-CD1B59D8ECB6649516CD-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Named approved profile and default revision -> inert typed defaults preserving explicit provenance or Unsupported.

Controlling and related design paths: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md).

### Normative behaviour and paired acceptance

**REQ-CD1B59D8ECB6649516CD-R153-01.** Default generation MUST not fill in a required unknown profile capability with an inferred supported value.

**TEST-CD1B59D8ECB6649516CD-R153-01 (NotRun; verifies REQ-CD1B59D8ECB6649516CD-R153-01).** NotRun: Request unregistered profile with otherwise familiar fields, verify no fallback profile/default snapshot is emitted.

**REQ-CD1B59D8ECB6649516CD-R153-02.** Default generation MUST not treat a development volatile setting as a production durability grant.

**TEST-CD1B59D8ECB6649516CD-R153-02 (NotRun; verifies REQ-CD1B59D8ECB6649516CD-R153-02).** NotRun: Supply development acknowledgment absent for volatile test seed; require refusal rather than authorizing a durable or production mode.

### Applicability and remaining decisions

Seed defaults are not live configuration publication or capability qualification.

**Open before D4:** Exact approved default field/revision registry and activation tests remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Defaults describe only the explicitly requested admitted profile and known optional absences. A plain embedded mode3 request never enables archive-id1, protected, W1, remote or provider substitution through defaults. Inert default catalog entries need separate selected graph; configuration loader is not a permission constructor.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [75-d1c-implementation-gates.md](../../../docs/implementation/75-d1c-implementation-gates.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md).

**REQ-CD1B59D8ECB6649516CD-R165-01.** MUST preserve explicit requested profile and never populate unsupported optional roles automatically.

**TEST-CD1B59D8ECB6649516CD-R165-01 (NotRun; verifies REQ-CD1B59D8ECB6649516CD-R165-01).** Proposed NotRun: abstract plain mode3 defaults are combined with an unselected protected flag; refuse unsupported addition without changing current default record.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Resolve defaults by explicit pinned profile and revision; a missing optional value may use an authorized default, but a requested unknown profile has no default substitution. Record applied default source for audit without exposing raw secrets or inferring privileged capability.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-CD1B59D8ECB6649516CD-R193-01.** Default expansion must be stable for the pinned registry revision and cannot widen optional profile authority.

**TEST-CD1B59D8ECB6649516CD-R193-01 (NotRun; verifies REQ-CD1B59D8ECB6649516CD-R193-01).** Candidate specifies unknown profile with otherwise valid defaults; no fallback to development and no effective configuration. Same missing field under older approved registry keeps its original default on replay.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact default registry, revision evolution semantics and activation authorization..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

### CFG0BudgetR1 inert seed registry

Own constant table: (EmbeddedDev, CFG0BudgetR1) yields ordered pair DataMemoryBytes=67108864 and ActiveOperationMemoryBytes=16777216, origin Seed for both, no host fact. Profile and registry selectors are distinct closed enums with Unsupported alternatives. Compare both before touching override/host inputs; typed UnsupportedSelector if either unknown. No inference from zero overrides, host capacity, name or another version, and no env/config/credential/registry access. Local function Seed(ProfileSelector,RegistrySelector) -> inert two-field seed | local refusal. Fixed scalar slots, no allocation or conversion/provider. Runtime profiles or third fields excluded; no serialized/public discriminator.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [config.contract.md](config.contract.md).

**REQ-CD1B59D8ECB6649516CD-R194-01.** Seed MUST be exact, ordered and deterministic; refuse non-selected basis before override processing.

**TEST-CD1B59D8ECB6649516CD-R194-01 (NotRun; verifies REQ-CD1B59D8ECB6649516CD-R194-01).** CFG0-D01 (proposed): exact defaults and Seed labels for EmbeddedDev/CFG0BudgetR1; Unsupported selector with malformed layer still rejects UnsupportedSelector first. Repeat fixture twice; no external calls or byte count changes.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-config/src/defaults.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): CFG0-BUDGET-INSPECT. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [config.contract.md](config.contract.md).

**REQ-CD1B59D8ECB6649516CD-R195-01.** Preserve the approved role boundary for CFG0-BUDGET-INSPECT; do not use its documented handoff to widen the component or assert execution.

**TEST-CD1B59D8ECB6649516CD-R195-01 (NotRun; verifies REQ-CD1B59D8ECB6649516CD-R195-01).** RV195-APPROVAL-defaults.contract.md: verify this exact role against Rev194 scope membership CFG0-BUDGET-INSPECT; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 195 — Candidate design closure

CFG1 retains exact local CFG0BudgetR1 registry defaults without parser supplying omitted values. Complete empty fixture text yields empty deployment map; only defaults owns inherited 67108864/16777216 seed. No reload mutation changes registry seed.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [loader.contract.md](loader.contract.md) · [reload.contract.md](reload.contract.md).

**REQ-CD1B59D8ECB6649516CD-R195-02.** Defaults MUST remain exact and independent of fixture state or source syntax.

**TEST-CD1B59D8ECB6649516CD-R195-02 (NotRun; verifies REQ-CD1B59D8ECB6649516CD-R195-02).** Empty complete CFG1 text inherits Seed 64MiB/16MiB at suitable caps; after local fixture transition defaults still same; explicit zero never replaced by seed.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 233 — Fixed local fixture seeds

**REQ-CD1B59D8ECB6649516CD-R233-CFG-01.** Only exact EmbeddedDev with Cfg0BudgetR1 yields fixed 64MiB/16MiB seed; unsupported selector refuses before inspection of any other inputs. No runtime registry, environment, fallback, secret, or dynamic profile. CFG1 empty source leaves seed ownership here. Scope remains the previously approved CFG0-BUDGET-INSPECT and/or CFG1-FIXTURE-TRANSITION exact local candidate only. No actual repository Cargo activation or deployment qualification.

**TEST-CD1B59D8ECB6649516CD-R233-CFG-01 (NotRun in design; verifies REQ-CD1B59D8ECB6649516CD-R233-CFG-01).** Exact seed bytes, both unsupported selectors refuse, zero preserved and no other profiles. Standalone isolated exact source and feature build evidence recorded separately from this design.
