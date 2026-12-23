---
document_id: "SDB-DOC-2E63EAE526B7D8AFB01E"
title: "Rust contract: crates/samueldb-cli/src/commands/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/mod.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/mod.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/mod.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2E63EAE526B7D8AFB01E-813FFB0E44","REQ-2E63EAE526B7D8AFB01E-6D2BA34116","REQ-2E63EAE526B7D8AFB01E-R154-01","REQ-2E63EAE526B7D8AFB01E-R154-02","REQ-2E63EAE526B7D8AFB01E-R193-01","REQ-2E63EAE526B7D8AFB01E-R195-01","REQ-2E63EAE526B7D8AFB01E-R196-01","REQ-2E63EAE526B7D8AFB01E-R196-02","REQ-2E63EAE526B7D8AFB01E-R235-01"]
test_ids: ["TEST-2E63EAE526B7D8AFB01E-A2E94225D0","TEST-2E63EAE526B7D8AFB01E-1559B87472","TEST-2E63EAE526B7D8AFB01E-988B5DEC8E","TEST-2E63EAE526B7D8AFB01E-R154-01","TEST-2E63EAE526B7D8AFB01E-R154-02","TEST-2E63EAE526B7D8AFB01E-R193-01","TEST-2E63EAE526B7D8AFB01E-R195-01","TEST-2E63EAE526B7D8AFB01E-R196-01","TEST-2E63EAE526B7D8AFB01E-R196-02","TEST-2E63EAE526B7D8AFB01E-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "e6224c471f68f647359db1905440ff65b15a08888e77df3ff9889d80300df8dc"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c2f3a99b0cf200f7ba8903a80e1e6be4f90cec45f9a46b7ede4e70ecd7cad33a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2E63EAE526B7D8AFB01E-813FFB0E44","REQ-2E63EAE526B7D8AFB01E-6D2BA34116"],"dependency":["TEST-2E63EAE526B7D8AFB01E-988B5DEC8E"],"verification":["TEST-2E63EAE526B7D8AFB01E-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-2E63EAE526B7D8AFB01E-R154-01","test":"TEST-2E63EAE526B7D8AFB01E-R154-01","status":"NotRun"},{"requirement":"REQ-2E63EAE526B7D8AFB01E-R154-02","test":"TEST-2E63EAE526B7D8AFB01E-R154-02","status":"NotRun"},{"requirement":"REQ-2E63EAE526B7D8AFB01E-R193-01","test":"TEST-2E63EAE526B7D8AFB01E-R193-01","status":"NotRun"},{"requirement":"REQ-2E63EAE526B7D8AFB01E-R195-01","test":"TEST-2E63EAE526B7D8AFB01E-R195-01","status":"NotRun"},{"requirement":"REQ-2E63EAE526B7D8AFB01E-R196-01","test":"TEST-2E63EAE526B7D8AFB01E-R196-01","status":"NotRun"},{"requirement":"REQ-2E63EAE526B7D8AFB01E-R196-02","test":"TEST-2E63EAE526B7D8AFB01E-R196-02","status":"NotRun"},{"requirement":"REQ-2E63EAE526B7D8AFB01E-R235-01","test":"TEST-2E63EAE526B7D8AFB01E-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact per-profile command grammar and feature-to-group table."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/mod.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for cli; bind declared sibling modules (backup, cluster, database, diagnostics, query, restore, schema, status, user), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Resolve documented aliases to exactly one versioned command and declared mode before preview and semantic identity calculation. Reject colliding registrations and unknown mutations instead of routing them to a generic administrative fallback.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M25-001](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m25-001), [M28-001](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m28-001).

Maintain an explicitly enumerated command catalog with preview/read/apply modes, each with its owner and allowed output version. Catalog listing neither grants access nor starts optional providers. Unknown extension command remains unavailable; never route by arbitrary process name or shell.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**NormalizeCommand(requested spelling, mode, versioned registered definitions) → inert command key or invalid input.** Resolve only registered alias equivalences, then require the mode declared for the canonical key. An Inspect alias hashes to the same prepared command as its canonical spelling; asking that alias for an undeclared Apply returns refusal before owner lookup or resource reservation.

## Paired interface R090 · D03

[Integration rule D03](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d03) · [Counterpart](../../../../apps/samueldb-admin/src/main.contract.md).

**D03 producer → Admin Application (apps/samueldb-admin/src/main.rs).** Normalize registered command alias and requested mode into inert command identity and exact owner requirement; return no lease on an unregistered Apply variant. Valid alias equals canonical identity and cannot elevate mode.

## Implementation acceptance R097-OPS-01

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D01.** Register Inspect with one alias and no Apply variant. Canonical Inspect and alias yield the same command identity and no writer borrow; alias plus Apply refuses with zero dispatch. Inject a second definition using the alias and require catalog validation failure without losing the previous valid catalog.

## End-to-end schedule R102-O01-1

[Implementation schedule O01](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o01) · [Step 2](../../../../crates/samueldb-cli/src/commands/database.contract.md#end-to-end-schedule-r102-o01-2) · [Step 3](../../../../crates/samueldb-cli/src/lib.contract.md#end-to-end-schedule-r102-o01-3). Documentary acceptance only; not executed.

**O01 · Normalize inspection.** Resolve a registered database-info alias to the canonical Inspect command ID under the declared command version, retaining requested target identity as data. Same alias paired with Apply yields no command and no owner lookup. Positive branch holds only inert command shape and no writer grant.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Command alias sign-off.** Compare registered inert canonical identifier and alias resolution under the declared command version using owner lookup/dispatch counters. Add undeclared Apply mode to the same recognized alias: pre-dispatch refusal, no provider lookup or writer acquisition. Independently verify the original Inspect alias still resolves without altering the command catalog.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Establish the versioned Command catalog and qualified mode allowlist before normalizing names or aliases. Send the exact inert command identity and required mode to app/CLI admission; no alias admits an owner action by itself. Ambiguous/missing mapping or unsupported mode stops before owner selection, with no shell execution or generic admin fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unknown alias or valid alias paired with undeclared mode fails before owner lookup, creating no grant, staging or effect. An invalid catalog revision cannot replace the last valid catalog. Caller may retry only against exact supported command/version; never treat rejected lookup as route to shell, another command or a writer.

## Master clause reconciliation R119 M27-012

[Pinned master clause M27-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1213-L1213) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m27-012). Reviewed-partial; design only, runtime NotRun.

The versioned CLI command catalog must bind each supported spelling to one canonical operation identity and declared mode, never derive effect from a command prefix. Resolve aliases while the command is inert and check current profile before admitting its owner request. An unknown write-like name cannot route to generic execution or a fallback shell, and a catalog listing grants neither dispatch nor administration.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** CLI catalog is separate from G1-V native API. Qualify exact version/mode and existing owner route, including unknown alias or unsupported effect rejection before owner lookup. Unqualified optional commands remain inert/unavailable; command enumeration cannot activate them. Changed alias/operation semantics require independent negative and dispatch controls before advertising support.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Catalog uses approved Command/profile descriptions and allowed CLI config/core/client seams, not direct provider registry or runtime language loading to resolve aliases. Inert command identity is not dispatch permission. A missing version/mode stops before owner scope allocation, and never becomes fallback shell or provider discovery.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Command resolution worksheet.** Register one inspect ID with one alias in a controlled CLI command manifest, and compare both canonical and aliased requests to an independent expected operation digest. Pass an undeclared Apply mode to same alias and require zero factory/owner lookup. Retain versioned manifest ID and invocation/dispatch counts; passing pure normalization is no administration or writer qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2E63EAE526B7D8AFB01E-813FFB0E44 | 12 | requirement_group |
| REQ-2E63EAE526B7D8AFB01E-6D2BA34116 | 17 | requirement_group |
| TEST-2E63EAE526B7D8AFB01E-A2E94225D0 | 22 | evidence_group |
| TEST-2E63EAE526B7D8AFB01E-1559B87472 | 61 | evidence_group |
| TEST-2E63EAE526B7D8AFB01E-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: **NormalizeCommand(requested spelling, mode, versioned registered definitions) → inert command key or invalid input.** Resolve only registered alias equivalences, then require the mode declared for the canonical key. An Inspect alias hashes to the same prepared command as its canonical spelling; asking that alias for an undeclared Apply returns refusal before owner lookup or resource reservation. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for cli; bind declared sibling modules (backup, cluster, database, diagnostics, query, restore, schema, status, user), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-2E63EAE526B7D8AFB01E-813FFB0E44, REQ-2E63EAE526B7D8AFB01E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: **Dependency/authority guard:** Catalog uses approved Command/profile descriptions and allowed CLI config/core/client seams, not direct provider registry or runtime language loading to resolve aliases. Inert command identity is not dispatch permission. A missing version/mode stops before owner scope allocation, and never becomes fallback shell or provider discovery.; existing IDs TEST-2E63EAE526B7D8AFB01E-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: **Failure decisions:** Unknown alias or valid alias paired with undeclared mode fails before owner lookup, creating no grant, staging or effect. An invalid catalog revision cannot replace the last valid catalog. Caller may retry only against exact supported command/version; never treat rejected lookup as route to shell, another command or a writer. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: **Command resolution worksheet.** Register one inspect ID with one alias in a controlled CLI command manifest, and compare both canonical and aliased requests to an independent expected operation digest. Pass an undeclared Apply mode to same alias and require zero factory/owner lookup. Retain versioned manifest ID and invocation/dispatch counts; passing pure normalization is no administration or writer qualification.; existing IDs TEST-2E63EAE526B7D8AFB01E-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2E63EAE526B7D8AFB01E-813FFB0E44, REQ-2E63EAE526B7D8AFB01E-6D2BA34116 and existing verification identifiers TEST-2E63EAE526B7D8AFB01E-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Owned command namespace, feature-qualified sibling modules and explicit dispatch, not owner effects.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-2E63EAE526B7D8AFB01E-R154-01.** MUST export the declared command groups only, without broad access to storage or private validators

**TEST-2E63EAE526B7D8AFB01E-R154-01 (NotRun; verifies REQ-2E63EAE526B7D8AFB01E-R154-01).** NotRun: compile against minimal CLI and attempt importing an internal database provider through commands namespace; assert inaccessible

**REQ-2E63EAE526B7D8AFB01E-R154-02.** MUST prevent importing the command namespace from accessing configured targets or activating unavailable feature routes

**TEST-2E63EAE526B7D8AFB01E-R154-02 (NotRun; verifies REQ-2E63EAE526B7D8AFB01E-R154-02).** NotRun: load command namespace with backup unavailable and spy on network/filesystem; assert no I/O and unsupported backup feature

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use a closed command dispatch inventory consisting of the declared sibling groups. Parse a recognized group separately from its availability under the selected feature and effective profile. Retain the command-group identifier in a typed refusal, but never resolve an unavailable group by forwarding arbitrary input to another namespace.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [lib.contract.md](../lib.contract.md) · [main.contract.md](../main.contract.md).

**REQ-2E63EAE526B7D8AFB01E-R193-01.** A recognized disabled group must be refused before constructing its owner request.

**TEST-2E63EAE526B7D8AFB01E-R193-01 (NotRun; verifies REQ-2E63EAE526B7D8AFB01E-R193-01).** Build a hypothetical profile without restore: backup still resolves to backup; restore resolves to unavailable and has zero restore or database owner calls; an unknown group is a parse refusal.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact per-profile command grammar and feature-to-group table..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own closed Group enum and checked token dispatch. Fixed nine tags listed in owner contract; length/arity before comparison. First unsupported group stops before verb; exact describe second token required. Match group exhaustively and invoke only its static const descriptor factory. Do not expose provider/mutable validators or external command routing.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-2E63EAE526B7D8AFB01E-R195-01.** Dispatch MUST perform deterministic whole-token classification before invoking exactly one catalog leaf.

**TEST-2E63EAE526B7D8AFB01E-R195-01 (NotRun; verifies REQ-2E63EAE526B7D8AFB01E-R195-01).** Run ["restore","describe"] ⇒ RestoreWorkflow; ["RESTORE","describe"] ⇒ UnknownGroup; ["restore","describe","x"] ⇒ WrongArity; ["restore","apply"] ⇒ UnsupportedVerb. All invalid cases call no leaf.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2E63EAE526B7D8AFB01E-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2E63EAE526B7D8AFB01E-R196-01 (NotRun; verifies REQ-2E63EAE526B7D8AFB01E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/mod.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

For CLI1 only, native argv adapter provides two validated UTF-8 tokens to unchanged CLI0 parser; commands/mod retains arity/group/verb precedence and never inspects executable name, filesystem or raw rejected token.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-2E63EAE526B7D8AFB01E-R196-02.** CLI1 inherited commands/mod role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-2E63EAE526B7D8AFB01E-R196-02 (NotRun; verifies REQ-2E63EAE526B7D8AFB01E-R196-02).** CLI1-INHERIT-commands-mod: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Closed two-token exact catalogue routing

**REQ-2E63EAE526B7D8AFB01E-R235-01.** Validate arity first; first token exact lowercase group, max registry byte length, then exact describe verb byte length; refuse unknown group before verb. Exhaustively dispatch only static leaf descriptor. No aliases, paths, callbacks or operation.

**TEST-2E63EAE526B7D8AFB01E-R235-01 (NotRun; verifies REQ-2E63EAE526B7D8AFB01E-R235-01).** Wrong arity outranks unknown group; unknown group outranks verb; case mismatch and apply refuse.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
