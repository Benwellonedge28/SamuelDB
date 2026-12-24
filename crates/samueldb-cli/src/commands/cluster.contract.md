---
document_id: "SDB-DOC-5582536D4B6568C3C789"
title: "Rust contract: crates/samueldb-cli/src/commands/cluster.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/cluster.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/cluster.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/cluster.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5582536D4B6568C3C789-813FFB0E44","REQ-5582536D4B6568C3C789-6D2BA34116","REQ-5582536D4B6568C3C789-R154-01","REQ-5582536D4B6568C3C789-R154-02","REQ-5582536D4B6568C3C789-R193-01","REQ-5582536D4B6568C3C789-R195-01","REQ-5582536D4B6568C3C789-R196-01","REQ-5582536D4B6568C3C789-R196-02","REQ-5582536D4B6568C3C789-R235-01"]
test_ids: ["TEST-5582536D4B6568C3C789-A2E94225D0","TEST-5582536D4B6568C3C789-55116AEEF9","TEST-5582536D4B6568C3C789-66BC268FF8","TEST-5582536D4B6568C3C789-R154-01","TEST-5582536D4B6568C3C789-R154-02","TEST-5582536D4B6568C3C789-R193-01","TEST-5582536D4B6568C3C789-R195-01","TEST-5582536D4B6568C3C789-R196-01","TEST-5582536D4B6568C3C789-R196-02","TEST-5582536D4B6568C3C789-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58"]
prior_document_sha256: "8918a7cab7f62a600c67c1b6111e134d5bd1b26f184ee7233a112c2bcce23b7e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2af7508335dbfcf33c6232215f95b2188f4656f9eb736a9545f3a10cb514e50f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5582536D4B6568C3C789-813FFB0E44","REQ-5582536D4B6568C3C789-6D2BA34116"],"dependency":["TEST-5582536D4B6568C3C789-66BC268FF8"],"verification":["TEST-5582536D4B6568C3C789-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-5582536D4B6568C3C789-R154-01","test":"TEST-5582536D4B6568C3C789-R154-01","status":"NotRun"},{"requirement":"REQ-5582536D4B6568C3C789-R154-02","test":"TEST-5582536D4B6568C3C789-R154-02","status":"NotRun"},{"requirement":"REQ-5582536D4B6568C3C789-R193-01","test":"TEST-5582536D4B6568C3C789-R193-01","status":"NotRun"},{"requirement":"REQ-5582536D4B6568C3C789-R195-01","test":"TEST-5582536D4B6568C3C789-R195-01","status":"NotRun"},{"requirement":"REQ-5582536D4B6568C3C789-R196-01","test":"TEST-5582536D4B6568C3C789-R196-01","status":"NotRun"},{"requirement":"REQ-5582536D4B6568C3C789-R196-02","test":"TEST-5582536D4B6568C3C789-R196-02","status":"NotRun"},{"requirement":"REQ-5582536D4B6568C3C789-R235-01","test":"TEST-5582536D4B6568C3C789-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact topology proposal schema, durable resolution API and qualified cluster epoch authority."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/cluster.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/cluster.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified observed topology, exact operator-approved proposal and expected owner epoch → scoped proposal submission or resolution of its authoritative outcome.

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate inspect and preview from apply, check target identities and approved proposal before dispatch, then route exact operation to cluster authority. Only cluster authority stages topology/snapshot/log state or publishes a new epoch; the CLI renders its approved outcome or unresolved status.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse mismatched scope or stale proposal before dispatch. Project owner-reported fencing or residency failures without substituting a new proposal; unresolved delivery is not an abort.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A discovered untrusted node never votes or accepts writes
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Distinguish observed, proposed and committed membership. Bind Apply to proposal identity, group epoch and target identities; unresolved after timeout requires resolution. Never rebase an approved epoch E proposal automatically to E+1.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ApplyTopologyProposal(approved immutable proposal, expected epoch, scoped authority) → verified result or unresolved.** Check approved membership and target IDs at dispatch, route through cluster authority, and distinguish staged from committed result. A valid unchanged proposal may return its receipt; stale epoch does not rebase. Release observation leases even when original decision still needs lookup.

## Paired interface R089 · O12

[Integration rule O12](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o12) · [Counterpart](../../../../crates/samueldb-registry/src/discovery.contract.md).

**O12 consumer ← Registry Discovery (crates/samueldb-registry/src/discovery.rs).** Treat discovery output as inert inspection evidence. Only a separately authorized proposal with exact target identities and expected epoch can be submitted to cluster authority. An observation-only result keeps membership unchanged; if owner disposition is lost after approved submission, resolve the same proposal rather than retrying as a new topology generation.

## Implementation acceptance R096-OPS-03

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C03.** An applicable optional cluster fixture observes peer P at group epoch 6 and submits an independently approved exact proposal under epoch 6. Owning authority may return one matching receipt. Hold the same observation while owner advances to 7: old approval cannot be rebased, and merely discovering P cannot stage membership. Release topology view without changing writer authority.

## End-to-end schedule R102-O03-2

[Implementation schedule O03](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o03) · [Step 1](../../../../crates/samueldb-registry/src/lib.contract.md#end-to-end-schedule-r102-o03-1) · [Step 3](../../../../crates/samueldb-error/src/lib.contract.md#end-to-end-schedule-r102-o03-3). Documentary acceptance only; not executed.

**O03 · Submit separate proposal.** Validate exact approved topology proposal against target identities and expected owner epoch; observation view alone can never submit a change. Matching qualified owner result may produce one original receipt. If owner advances epoch before apply, require conflict/refusal and release preview refs without implicit rebase or node activation.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Topology command sign-off.** For separately qualified cluster fixture, record inert discovery and approved proposal separately, then independently read authoritative membership generation before and after exact owner submission. Advance owner generation before applying stale proposal: CLI dispatches no replacement or fallback; membership and approvals do not rebase. Command render/exit alone cannot attest activation.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Read scoped topology observation through the already qualified owner route; keep it distinct from exact approved proposal. Bind expected epoch/target before calling cluster authority through existing client/core boundaries, not a direct registry-driven activation. Missing owner/fencing evidence or stale approval prevents submission or yields scoped uncertain disposition after dispatch, never silent proposal rebuild.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Stale expected membership epoch or unsigned/unauthorized proposal fails before approved owner submission, with no topology activation and released observation scope. If approved submission has unresolved outcome, resolve exact proposal identity through cluster authority; observation refresh cannot tell whether it committed and does not authorize rebasing onto a new epoch.

## Master clause reconciliation R119 M25-012

[Pinned master clause M25-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1172-L1172) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m25-012). Reviewed-partial; design only, runtime NotRun.

A cluster management interface shall distinguish observation, scoped exact proposal, owner-confirmed activation and uncertain delivery. An address reuse or favorable health report cannot assign membership; anchor apply to immutable target IDs, explicit approval and expected group epoch. Owner absence or stale approval refuses rather than switching group or silently reconciling proposed changes.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional cluster operations are not implied by W1 client/server interoperability or D1C locality. Qualify live topology/proposal owner authorization, committed membership evidence and stale/no-owner dispatch control before exposing Apply. Else permit only independently qualified scoped inspection, not speculative staging, stale proposal rebasing or automatic topology activation.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Route qualified topology proposal through the existing client/core owner interface. CLI must not import cluster, replication or registry implementation to mutate membership, stage logs or choose the new epoch. A known owner decision can be projected; unsupported route or stale proposal refuses without local topology changes or inferred success.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**Cluster administration worksheet.** In controlled independently qualified optional cluster fixture, preview exact proposal and expected epoch E, then send matching approved proposal to the actual cluster owner. Compare CLI output to independently recorded owner disposition and membership generation. Advance group to E+1 before stale apply control: zero new owner membership effects from the CLI, no rebase or discovery-triggered activation. Save proposal digest, owner evidence and released view leases.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5582536D4B6568C3C789-813FFB0E44 | 12 | requirement_group |
| REQ-5582536D4B6568C3C789-6D2BA34116 | 17 | requirement_group |
| TEST-5582536D4B6568C3C789-A2E94225D0 | 22 | evidence_group |
| TEST-5582536D4B6568C3C789-55116AEEF9 | 55 | evidence_group |
| TEST-5582536D4B6568C3C789-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **ApplyTopologyProposal(approved immutable proposal, expected epoch, scoped authority) → verified result or unresolved.** Check approved membership and target IDs at dispatch, route through cluster authority, and distinguish staged from committed result. A valid unchanged proposal may return its receipt; stale epoch does not rebase. Release observation leases even when original decision still needs lookup. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate inspect and preview from apply, check target identities and approved proposal before dispatch, then route exact operation to cluster authority. Only cluster authority stages topology/snapshot/log state or publishes a new epoch; the CLI renders its approved outcome or unresolved status.; existing IDs REQ-5582536D4B6568C3C789-813FFB0E44, REQ-5582536D4B6568C3C789-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: **Dependency/authority guard:** Route qualified topology proposal through the existing client/core owner interface. CLI must not import cluster, replication or registry implementation to mutate membership, stage logs or choose the new epoch. A known owner decision can be projected; unsupported route or stale proposal refuses without local topology changes or inferred success.; existing IDs TEST-5582536D4B6568C3C789-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** Stale expected membership epoch or unsigned/unauthorized proposal fails before approved owner submission, with no topology activation and released observation scope. If approved submission has unresolved outcome, resolve exact proposal identity through cluster authority; observation refresh cannot tell whether it committed and does not authorize rebasing onto a new epoch. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: **Cluster administration worksheet.** In controlled independently qualified optional cluster fixture, preview exact proposal and expected epoch E, then send matching approved proposal to the actual cluster owner. Compare CLI output to independently recorded owner disposition and membership generation. Advance group to E+1 before stale apply control: zero new owner membership effects from the CLI, no rebase or discovery-triggered activation. Save proposal digest, owner evidence and released view  […]; existing IDs TEST-5582536D4B6568C3C789-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5582536D4B6568C3C789-813FFB0E44, REQ-5582536D4B6568C3C789-6D2BA34116 and existing verification identifiers TEST-5582536D4B6568C3C789-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inspect/preview and approved topology request adapter, no membership or epoch authority.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-5582536D4B6568C3C789-R154-01.** MUST bind the approved topology proposal and expected owner epoch exactly; do not silently rebase after a changed topology

**TEST-5582536D4B6568C3C789-R154-01 (NotRun; verifies REQ-5582536D4B6568C3C789-R154-01).** NotRun: preview removal at epoch 8, advance authority to 9, then submit and assert stale proposal refusal without membership modification

**REQ-5582536D4B6568C3C789-R154-02.** MUST preserve unresolved delivery separately from authoritative abort or topology change

**TEST-5582536D4B6568C3C789-R154-02 (NotRun; verifies REQ-5582536D4B6568C3C789-R154-02).** NotRun: lose reply after cluster authority accepts request; inspect unresolved result and no automatic substitute topology proposal

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind preview to a target topology identity and enumerated requested change at one expected epoch; an Apply then carries that exact proposal identity and separate current authorization. Report a later inspection of a matching topology separately from the effect's receipt; coincidence is not causality.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [mod.contract.md](mod.contract.md) · [status.contract.md](status.contract.md).

**REQ-5582536D4B6568C3C789-R193-01.** Topology equality on a later inspection cannot resolve an ambiguous Apply.

**TEST-5582536D4B6568C3C789-R193-01 (NotRun; verifies REQ-5582536D4B6568C3C789-R193-01).** Submit proposal P at epoch 9, lose reply, then inspect epoch 10 with matching desired membership but no P receipt; require unresolved P and zero substitute Apply.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact topology proposal schema, durable resolution API and qualified cluster epoch authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator cluster, exact ordered mode enum list [Inspect, Preview, Apply, Resolve], capability category TopologyProposal, executable=false. For successful catalog parse of cluster describe return that descriptor; no external inputs beyond the already parsed group. Apply names a proposed future operation only; no topology generation or rebase. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-5582536D4B6568C3C789-R195-01.** The cluster static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-5582536D4B6568C3C789-R195-01 (NotRun; verifies REQ-5582536D4B6568C3C789-R195-01).** Fixture cluster describe returns [Inspect, Preview, Apply, Resolve] and TopologyProposal; executable=false; cluster apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/cluster.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-5582536D4B6568C3C789-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/cluster.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-5582536D4B6568C3C789-R196-01 (NotRun; verifies REQ-5582536D4B6568C3C789-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/cluster.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing cluster group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [backup.contract.md](backup.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-5582536D4B6568C3C789-R196-02.** CLI1 inherited commands/cluster role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-5582536D4B6568C3C789-R196-02 (NotRun; verifies REQ-5582536D4B6568C3C789-R196-02).** CLI1-INHERIT-commands-cluster: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static cluster catalogue descriptor

**REQ-5582536D4B6568C3C789-R235-01.** Only the selected closed cluster group maps to TopologyProposal and exact ordered Inspect/Preview/Apply/Resolve mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-5582536D4B6568C3C789-R235-01 (NotRun; verifies REQ-5582536D4B6568C3C789-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including cluster, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
