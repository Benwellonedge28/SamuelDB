---
document_id: "SDB-DOC-CCA6399810B538061029"
title: "Rust contract: crates/samueldb-cli/src/commands/schema.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/schema.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/schema.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/schema.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CCA6399810B538061029-813FFB0E44","REQ-CCA6399810B538061029-6D2BA34116","REQ-CCA6399810B538061029-R154-01","REQ-CCA6399810B538061029-R154-02","REQ-CCA6399810B538061029-R193-01","REQ-CCA6399810B538061029-R195-01","REQ-CCA6399810B538061029-R196-01","REQ-CCA6399810B538061029-R196-02","REQ-CCA6399810B538061029-R235-01"]
test_ids: ["TEST-CCA6399810B538061029-A2E94225D0","TEST-CCA6399810B538061029-8B424E012D","TEST-CCA6399810B538061029-988B5DEC8E","TEST-CCA6399810B538061029-R154-01","TEST-CCA6399810B538061029-R154-02","TEST-CCA6399810B538061029-R193-01","TEST-CCA6399810B538061029-R195-01","TEST-CCA6399810B538061029-R196-01","TEST-CCA6399810B538061029-R196-02","TEST-CCA6399810B538061029-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "fa964b186cec2eac9aaa3568bc9bfbfcde2ae3757384094c9da5f2710af6f39a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "df184e17df9ae2e72271e2d048747f696085cf6bfd3f393b195d2da2d6bb42f8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-CCA6399810B538061029-813FFB0E44","REQ-CCA6399810B538061029-6D2BA34116"],"dependency":["TEST-CCA6399810B538061029-988B5DEC8E"],"verification":["TEST-CCA6399810B538061029-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-CCA6399810B538061029-R154-01","test":"TEST-CCA6399810B538061029-R154-01","status":"NotRun"},{"requirement":"REQ-CCA6399810B538061029-R154-02","test":"TEST-CCA6399810B538061029-R154-02","status":"NotRun"},{"requirement":"REQ-CCA6399810B538061029-R193-01","test":"TEST-CCA6399810B538061029-R193-01","status":"NotRun"},{"requirement":"REQ-CCA6399810B538061029-R195-01","test":"TEST-CCA6399810B538061029-R195-01","status":"NotRun"},{"requirement":"REQ-CCA6399810B538061029-R196-01","test":"TEST-CCA6399810B538061029-R196-01","status":"NotRun"},{"requirement":"REQ-CCA6399810B538061029-R196-02","test":"TEST-CCA6399810B538061029-R196-02","status":"NotRun"},{"requirement":"REQ-CCA6399810B538061029-R235-01","test":"TEST-CCA6399810B538061029-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact migration request and revision binding schema plus owner migration qualification."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/schema.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/schema.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped typed schema diff, target profile/tenant and expected catalog version → read-only review plan or confirmed schema migration receipt

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preview before effect, bind normalized diff and target to digest, revalidate current scope/epoch at submit, use public transaction/migration API, report actual commit or unresolved outcome.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StalePlan; UnsupportedMigration; ScopeDenied; OutcomeUnknown.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Preview nullable column and cancel: unchanged catalog/WAL; target digest mismatch on submission refuses before write.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Forward the typed diff digest, source catalog revision and target scope exactly as approved. A concurrent compatible change still makes the preview stale; never rebase silently or apply a prefix.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M25-007](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m25-007).

Require the schema owner to validate drop/rename effects on stable IDs and referencing objects; preview projects authorized impact only. A rename displayed as identical to a destructive replacement is not authorization: submitting a replacement digest under a rename preview refuses.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CompareAndSubmitSchema(canonical plan digest, approval, live catalog revision) → owner receipt or refusal.** Check normalized plan and expected catalog revision before owner dispatch, and close previews before posting operation. A matching add-field candidate can commit; a concurrent intervening schema change refuses stale preview instead of transparently regenerating approval.

## Paired interface R092 · U03

[Integration rule U03](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u03) · [Counterpart](../../../../apps/samueldb-admin/src/workflow_runner.contract.md).

**U03 producer → Admin Workflow Runner (apps/samueldb-admin/src/workflow_runner.rs).** Give an authorized workflow only the inert normalized schema-step tuple (target, expected schema revision, exact diff digest and original operation identity) and checked owner disposition where present. Do not send approval through a display preview. A revised diff must not reuse its previous exact digest approval.

## Implementation acceptance R094-OPS-04

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CLI-A01.** Preview adding field stable ID F with approved exact diff digest D at revision R. Applying D to R can yield one owner commit. Replacing the semantic diff with drop-and-add under the same display name or using R+1 after independent change yields zero modifying dispatches. The review preview itself consumes no writer resources.

## End-to-end schedule R101-O01-1

[Implementation schedule O01](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o01) · [Step 2](../../../../apps/samueldb-admin/src/workflow_runner.contract.md#end-to-end-schedule-r101-o01-2) · [Step 3](../../../../crates/samueldb-security/src/audit.contract.md#end-to-end-schedule-r101-o01-3). Documentary acceptance only; not executed.

**O01 · Prepare owner proposal.** At catalog revision 9, encode approved inert stable-ID schema change for target T and operation token K. A preview offers exact normalized change digest; no writer acquired. Changed diff or wrong database identity refuses before workflow dispatch and discards preview lease.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Schema proposal sign-off.** Record scoped target and canonical preview/change digest; independently inspect owner catalog revision and decision receipt before/after the approved run. Replay proposed diff at advanced revision and require zero new commit attempts or catalog effects. Preview and persisted approval are inert until checked owner submission.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Normalize stable-ID typed diff through the existing core/migration owner path and create an inert Preview bound to target and expected revision. Obtain separate exact approval, then submit to the owning migration/catalog transaction path through admitted interfaces. If target or revision mismatches, neither CLI nor adapter may rebase and apply; only owner evidence is projected as decision.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Stale preview digest/expected catalog revision refuses before owner apply and releases preview evidence; obtain a new current plan and authorization rather than rebase. If approved owner submission loses response, preserve original operation tuple for authorized resolution; no retry with updated diff or new key merely because catalog moved or output failed.

## Master clause reconciliation R118 M25-007

[Pinned master clause M25-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1167-L1167) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m25-007). Reviewed-partial; design only, runtime NotRun.

Schema management review shall distinguish rename that preserves identity, replacement that introduces a different stable ID, and layout migration with rollback constraints. Identical display shape is not enough for semantic approval or automatic rebase. Apply uses canonical change digest and owner predecessor revision; unresolved decision must be looked up by original identity instead of rerunning a reconstructed plan.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** A first local G1-V typed schema creation path does not qualify optional CLI schema migration/alteration. Require exact target/stable-ID normalized proposal, current catalog CAS and stale-preview no-effect controls. Leave apply disabled where unsupported while optionally exposing separately qualified inert previews. A changed schema effect or profile requires requalification, not a silent rebase.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** CLI may call migration/core/client under existing crate edges; may not add direct catalog or transaction dependency to publish schema state. Its preview owns inert projected diff only. Absent an admitted owner migration route, refuse Apply or expose supported preview; do not bypass via local metadata writes, even if current CLI version understands the diff.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Schema effect worksheet.** A separately qualified schema-change fixture previews exact stable field ID F at revision R; approved same digest can reach owner CAS once. Variant changes revision or changes diff to replace F rather than rename; compare independently to required zero mutation dispatch. Record actual catalog pre/post and receipt scope; keep printed preview distinct from approval and commit.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L1: Rust contract: crates/samueldb-cli/src/commands/schema.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L59: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CCA6399810B538061029-813FFB0E44 | 12 | requirement_group |
| REQ-CCA6399810B538061029-6D2BA34116 | 17 | requirement_group |
| TEST-CCA6399810B538061029-A2E94225D0 | 22 | evidence_group |
| TEST-CCA6399810B538061029-8B424E012D | 61 | evidence_group |
| TEST-CCA6399810B538061029-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **CompareAndSubmitSchema(canonical plan digest, approval, live catalog revision) → owner receipt or refusal.** Check normalized plan and expected catalog revision before owner dispatch, and close previews before posting operation. A matching add-field candidate can commit; a concurrent intervening schema change refuses stale preview instead of transparently regenerating approval. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Preview before effect, bind normalized diff and target to digest, revalidate current scope/epoch at submit, use public transaction/migration API, report actual commit or unresolved outcome.; existing IDs REQ-CCA6399810B538061029-813FFB0E44, REQ-CCA6399810B538061029-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R126; L96: **Dependency guard:** CLI may call migration/core/client under existing crate edges; may not add direct catalog or transaction dependency to publish schema state. Its preview owns inert projected diff only. Absent an admitted owner migration route, refuse Apply or expose supported preview; do not bypass via local metadata writes, even if current CLI version understands the diff.; existing IDs TEST-CCA6399810B538061029-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: **Failure decisions:** Stale preview digest/expected catalog revision refuses before owner apply and releases preview evidence; obtain a new current plan and authorization rather than rebase. If approved owner submission loses response, preserve original operation tuple for authorized resolution; no retry with updated diff or new key merely because catalog moved or output failed. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: **Schema effect worksheet.** A separately qualified schema-change fixture previews exact stable field ID F at revision R; approved same digest can reach owner CAS once. Variant changes revision or changes diff to replace F rather than rename; compare independently to required zero mutation dispatch. Record actual catalog pre/post and receipt scope; keep printed preview distinct from approval and commit.; existing IDs TEST-CCA6399810B538061029-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-CCA6399810B538061029-813FFB0E44, REQ-CCA6399810B538061029-6D2BA34116 and existing verification identifiers TEST-CCA6399810B538061029-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped normalized schema diff preview and separate authority-backed submission.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-CCA6399810B538061029-R154-01.** MUST bind proposed schema digest to target scope and catalog version; refuse mismatched digest or stale generation

**TEST-CCA6399810B538061029-R154-01 (NotRun; verifies REQ-CCA6399810B538061029-R154-01).** NotRun: preview adding field on catalog version 5 then modify requested nullability at submission; assert no migration initiated

**REQ-CCA6399810B538061029-R154-02.** MUST preserve cancellation of preview separately from committed migration or ambiguous delivery

**TEST-CCA6399810B538061029-R154-02 (NotRun; verifies REQ-CCA6399810B538061029-R154-02).** NotRun: cancel after viewing schema preview and compare catalog and WAL digest; assert no owner mutation

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep a preview record containing expected catalog revision, affected object IDs and exact candidate identity under the selected target. A fresh authorized Apply references that immutable preview but cannot adopt a later catalog revision silently. A concurrent revision change invalidates the pending proposal without changing its candidate content.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [workflow_runner.contract.md](../../../../apps/samueldb-admin/src/workflow_runner.contract.md) · [user.contract.md](user.contract.md).

**REQ-CCA6399810B538061029-R193-01.** A preview must never be automatically rebuilt to satisfy stale Apply.

**TEST-CCA6399810B538061029-R193-01 (NotRun; verifies REQ-CCA6399810B538061029-R193-01).** Preview candidate renaming object A at generation 17; another operation changes its alias and advances generation; applying old preview refuses and preserves original object ID, without mutating another object sharing the new alias.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact migration request and revision binding schema plus owner migration qualification..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator schema, exact ordered mode enum list [Inspect, Preview, Apply, Resolve], capability category SchemaChange, executable=false. For successful catalog parse of schema describe return that descriptor; no external inputs beyond the already parsed group. Preview is not an Apply, and no catalog version binding from parser. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-CCA6399810B538061029-R195-01.** The schema static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-CCA6399810B538061029-R195-01 (NotRun; verifies REQ-CCA6399810B538061029-R195-01).** Fixture schema describe returns [Inspect, Preview, Apply, Resolve] and SchemaChange; executable=false; schema apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/schema.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-CCA6399810B538061029-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/schema.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-CCA6399810B538061029-R196-01 (NotRun; verifies REQ-CCA6399810B538061029-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/schema.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing schema group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-CCA6399810B538061029-R196-02.** CLI1 inherited commands/schema role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-CCA6399810B538061029-R196-02 (NotRun; verifies REQ-CCA6399810B538061029-R196-02).** CLI1-INHERIT-commands-schema: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static schema catalogue descriptor

**REQ-CCA6399810B538061029-R235-01.** Only the selected closed schema group maps to SchemaChange and exact ordered Inspect/Preview/Apply/Resolve mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-CCA6399810B538061029-R235-01 (NotRun; verifies REQ-CCA6399810B538061029-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including schema, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
