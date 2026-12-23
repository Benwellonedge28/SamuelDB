---
document_id: "SDB-DOC-E7DE66A8B6EA680234CA"
title: "Rust contract: crates/samueldb-cli/src/commands/query.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/query.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/query.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/query.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E7DE66A8B6EA680234CA-813FFB0E44","REQ-E7DE66A8B6EA680234CA-6D2BA34116","REQ-E7DE66A8B6EA680234CA-R154-01","REQ-E7DE66A8B6EA680234CA-R154-02","REQ-E7DE66A8B6EA680234CA-R193-01","REQ-E7DE66A8B6EA680234CA-R195-01","REQ-E7DE66A8B6EA680234CA-R196-01","REQ-E7DE66A8B6EA680234CA-R196-02","REQ-E7DE66A8B6EA680234CA-R235-01"]
test_ids: ["TEST-E7DE66A8B6EA680234CA-A2E94225D0","TEST-E7DE66A8B6EA680234CA-054E306228","TEST-E7DE66A8B6EA680234CA-462CB555EF","TEST-E7DE66A8B6EA680234CA-R154-01","TEST-E7DE66A8B6EA680234CA-R154-02","TEST-E7DE66A8B6EA680234CA-R193-01","TEST-E7DE66A8B6EA680234CA-R195-01","TEST-E7DE66A8B6EA680234CA-R196-01","TEST-E7DE66A8B6EA680234CA-R196-02","TEST-E7DE66A8B6EA680234CA-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "d64b497689a61639b121ed43d4da01f77437aefbad39de19fae03f6b2fb91bda"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "65195af5d68ff5851293b071de2b26b074a00dd5352babd2bc8c11c5d538ebbe"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E7DE66A8B6EA680234CA-813FFB0E44","REQ-E7DE66A8B6EA680234CA-6D2BA34116"],"dependency":["TEST-E7DE66A8B6EA680234CA-462CB555EF"],"verification":["TEST-E7DE66A8B6EA680234CA-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-E7DE66A8B6EA680234CA-R154-01","test":"TEST-E7DE66A8B6EA680234CA-R154-01","status":"NotRun"},{"requirement":"REQ-E7DE66A8B6EA680234CA-R154-02","test":"TEST-E7DE66A8B6EA680234CA-R154-02","status":"NotRun"},{"requirement":"REQ-E7DE66A8B6EA680234CA-R193-01","test":"TEST-E7DE66A8B6EA680234CA-R193-01","status":"NotRun"},{"requirement":"REQ-E7DE66A8B6EA680234CA-R195-01","test":"TEST-E7DE66A8B6EA680234CA-R195-01","status":"NotRun"},{"requirement":"REQ-E7DE66A8B6EA680234CA-R196-01","test":"TEST-E7DE66A8B6EA680234CA-R196-01","status":"NotRun"},{"requirement":"REQ-E7DE66A8B6EA680234CA-R196-02","test":"TEST-E7DE66A8B6EA680234CA-R196-02","status":"NotRun"},{"requirement":"REQ-E7DE66A8B6EA680234CA-R235-01","test":"TEST-E7DE66A8B6EA680234CA-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Command lowering grammar, selected query adapter/profile qualification and bounded result delivery format."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/query.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/query.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed plan/criteria, permission context and snapshot → scoped bounded rows or derived candidates

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind policy+comparator first, use exact or declared approximation and supported ordering; indexes refine not authoritative

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Bounded frames and exact transport grants (R079)

Broken stdout or local pipe is not successful completion of the read. Stop requesting data, close cursor, preserve original failure and any independently verified operation evidence without replacing it with cancellation.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M27-011](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m27-011).

SQL dispatch requires explicitly qualified dialect and complete valid parse before preparing execution. In a read-only SQL0 profile, valid first SELECT followed by a trailing UPDATE refuses the entire request; never truncate at the first statement or substitute SDL semantics.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**RunFiniteQuery(bound query, qualified frontend/profile, output grant, owner lease) → typed complete result or terminal noncompletion.** Check language/profile and remaining output work before dispatch. Keep owner cursor pinned until a verified terminal result and close it once on sink failure. A bounded query with two visible rows emits both under its approved result envelope; a pipe failure after the first cannot qualify a successful one-row result.

## Paired interface R092 · U01

[Integration rule U01](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u01) · [Counterpart](../../../../crates/samueldb-cli/src/commands/status.contract.md).

**U01 producer → CLI Status (crates/samueldb-cli/src/commands/status.rs).** Return exact QueryCompletion, including owner terminal observation and independent sink state. Close owner cursor on short output and do not turn the received prefix into a complete result. A finite exact report that reaches terminal owner evidence but fails flush is still a local delivery failure.

## Implementation acceptance R096-OPS-06

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C06.** Execute a qualified finite SQL0 read with exact EOF, current scope, and explicit budget, returning one complete result. Append an unsupported later statement or remove permission to a required projected field: both refuse before first row is emitted, without speculative prefix or fallback frontend. Dispose any cursor and private output reservation after output failure.

## End-to-end schedule R098-O08-3

[Implementation schedule O08](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o08) · [Step 1](../../../../crates/samueldb-governance/src/residency.contract.md#end-to-end-schedule-r098-o08-1) · [Step 2](../../../../crates/samueldb-client/src/foreign_source.contract.md#end-to-end-schedule-r098-o08-2). Documentary acceptance only; not executed.

**O08 · Gate result.** Publish exact finite output only after authoritative completion evidence for all required source batches and current output eligibility. Approved same-cut positive returns complete two-batch result; interrupted source variant emits explicit noncompletion, not first-batch success. Release output, spill and snapshot references; no operations targeted at source mutation.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Finite federated output sign-off.** Compare successful two-batch source-cut trace at the qualified connector with independently captured terminal CLI bytes. Interrupt between batches and require explicit incomplete/refusal, no ordinary complete result and released source/output/spill handles; having displayed the valid first batch cannot establish exact closure. Negative endpoint trace must show zero source writes.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Select qualified core/client query route and exact frontend/output projection before taking any read cursor. The admitting owner pins snapshot and source-coverage requirements; CLI consumes only governed result batches and terminal evidence. Incomplete source coverage, unsupported dialect or lost output disqualifies complete finite result; do not execute fallback text or rerun toward another cut.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported declared dialect or denied mandatory projection refuses before admitting query; release input bounds and do not invent another language choice. If qualified source closes after first batch with incomplete evidence, terminate as noncompletion, close source/snapshot/spill refs, and do not present the prefix as exact result. Retry only with explicitly bound fresh valid read or retained cut where qualified.

## Master clause reconciliation R119 M27-011

[Pinned master clause M27-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1212-L1212) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m27-011). Reviewed-partial; design only, runtime NotRun.

SQL frontend selection shall be explicit and exact to an independently admitted dialect profile and complete parse. In read-only SQL0, a valid SELECT prefix followed by a mutation or unsupported clause must refuse the whole input before dispatch. Unsupported SQL is not SDL or generic execution; streaming/federation guarantees must be separately captured, not inherited from grammar validation.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional finite CLI queries require exact chosen frontend and output profile qualified independently; SQL0 read route is not inherited from G1-V or SDL. Require EOF/refusal fixture, governed projection and owner completion evidence. Missing dialect or federated coverage leaves exact full result unsupported; no prefix success or implicit frontend substitution.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** CLI sends qualified query through client/core rather than direct query/language crate compilation or model/storage interpretation. It owns output projection and cannot replace a stopped owner cursor with local SQL/SDL evaluation. Missing dialect, exact coverage or result witness refuses/completion unavailable instead of partial success or alternative execution.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Finite query worksheet.** Run separately qualified SQL0 fixture with authorized typed primary key 9007199254740993 and one admitted read-only statement. Append unsupported trailing mutation in negative case; independently check zero execution for invalid complete input rather than valid prefix dispatch. Artifact includes exact dialect/profile, public typed result, scoped owner invocation and lease cleanup on result/sink failure.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-016

**Cli query numeric.**

- **Input and exact expected result:** Only if SQL0 is separately qualified for exact Integer predicate/selection, compare 9007199254740993 with 9007199254740992 as distinct adjacent values. Existing dev/local typed G1-V fixture values alone do not qualify SQL entry.
- **Scope, failure and reviewer evidence:** Unsupported dialect, malformed tail or budget exhaustion must not execute a valid prefix or report complete exact rows. Keep oracle expected ordering/equality and actual owner admissions separate from formatted output success.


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
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E7DE66A8B6EA680234CA-813FFB0E44 | 12 | requirement_group |
| REQ-E7DE66A8B6EA680234CA-6D2BA34116 | 17 | requirement_group |
| TEST-E7DE66A8B6EA680234CA-A2E94225D0 | 22 | evidence_group |
| TEST-E7DE66A8B6EA680234CA-054E306228 | 61 | evidence_group |
| TEST-E7DE66A8B6EA680234CA-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: **RunFiniteQuery(bound query, qualified frontend/profile, output grant, owner lease) → typed complete result or terminal noncompletion.** Check language/profile and remaining output work before dispatch. Keep owner cursor pinned until a verified terminal result and close it once on sink failure. A bounded query with two visible rows emits both under its approved result envelope; a pipe failure after the first cannot qualify a successful one-row result. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind policy+comparator first, use exact or declared approximation and supported ordering; indexes refine not authoritative; existing IDs REQ-E7DE66A8B6EA680234CA-813FFB0E44, REQ-E7DE66A8B6EA680234CA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: **Dependency/authority guard:** CLI sends qualified query through client/core rather than direct query/language crate compilation or model/storage interpretation. It owns output projection and cannot replace a stopped owner cursor with local SQL/SDL evaluation. Missing dialect, exact coverage or result witness refuses/completion unavailable instead of partial success or alternative execution.; existing IDs TEST-E7DE66A8B6EA680234CA-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: **Failure decisions:** Unsupported declared dialect or denied mandatory projection refuses before admitting query; release input bounds and do not invent another language choice. If qualified source closes after first batch with incomplete evidence, terminate as noncompletion, close source/snapshot/spill refs, and do not present the prefix as exact result. Retry only with explicitly bound fresh valid read or retained cut where qualified. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R134; L102: **Finite query worksheet.** Run separately qualified SQL0 fixture with authorized typed primary key 9007199254740993 and one admitted read-only statement. Append unsupported trailing mutation in negative case; independently check zero execution for invalid complete input rather than valid prefix dispatch. Artifact includes exact dialect/profile, public typed result, scoped owner invocation and lease cleanup on result/sink failure.; existing IDs TEST-E7DE66A8B6EA680234CA-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E7DE66A8B6EA680234CA-813FFB0E44, REQ-E7DE66A8B6EA680234CA-6D2BA34116 and existing verification identifiers TEST-E7DE66A8B6EA680234CA-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized query criteria and snapshot to bounded rows/terminal result projected by CLI.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-E7DE66A8B6EA680234CA-R154-01.** MUST preserve selected exact comparator and qualified approximation semantics; do not run a weaker predicate after unsupported profile

**TEST-E7DE66A8B6EA680234CA-R154-01 (NotRun; verifies REQ-E7DE66A8B6EA680234CA-R154-01).** NotRun: request an exact metric unsupported by selected target; assert CLI does not dispatch approximate variant

**REQ-E7DE66A8B6EA680234CA-R154-02.** MUST retain cancellation or incomplete terminal state even when some rows were emitted, without presenting successful complete query

**TEST-E7DE66A8B6EA680234CA-R154-02 (NotRun; verifies REQ-E7DE66A8B6EA680234CA-R154-02).** NotRun: emit two scoped rows then simulate cancellation before terminal status; assert no complete-success exit for partial result

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Resolve command syntax into one requested query profile and capture the authorized output mode before execution. A result receipt from that profile may be rendered only with its own completeness metadata; terminal render failures and incomplete engine execution have separate statuses. Do not transform unsupported syntax into a weaker typed request.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md).

**REQ-E7DE66A8B6EA680234CA-R193-01.** Cancellation, owner completion and delivery status must remain distinct after query presentation.

**TEST-E7DE66A8B6EA680234CA-R193-01 (NotRun; verifies REQ-E7DE66A8B6EA680234CA-R193-01).** A qualified query produces a complete owner result but output fails partway; report incomplete delivery while preserving owner completion. An unsupported predicate yields no execution or release.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Command lowering grammar, selected query adapter/profile qualification and bounded result delivery format..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator query, exact ordered mode enum list [Preview, Execute], capability category QueryExecution, executable=false. For successful catalog parse of query describe return that descriptor; no external inputs beyond the already parsed group. No query text or lowered statement; later typed profile separately admitted. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-E7DE66A8B6EA680234CA-R195-01.** The query static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-E7DE66A8B6EA680234CA-R195-01 (NotRun; verifies REQ-E7DE66A8B6EA680234CA-R195-01).** Fixture query describe returns [Preview, Execute] and QueryExecution; executable=false; query apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/query.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E7DE66A8B6EA680234CA-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/query.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E7DE66A8B6EA680234CA-R196-01 (NotRun; verifies REQ-E7DE66A8B6EA680234CA-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/query.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing query group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-E7DE66A8B6EA680234CA-R196-02.** CLI1 inherited commands/query role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-E7DE66A8B6EA680234CA-R196-02 (NotRun; verifies REQ-E7DE66A8B6EA680234CA-R196-02).** CLI1-INHERIT-commands-query: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static query catalogue descriptor

**REQ-E7DE66A8B6EA680234CA-R235-01.** Only the selected closed query group maps to QueryExecution and exact ordered Preview/Execute mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-E7DE66A8B6EA680234CA-R235-01 (NotRun; verifies REQ-E7DE66A8B6EA680234CA-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including query, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
