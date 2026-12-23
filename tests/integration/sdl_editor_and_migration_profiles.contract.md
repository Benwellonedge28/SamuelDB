---
document_id: "SDB-DOC-88EAE4D9D34369246C06"
title: "Contract: tests/integration/sdl_editor_and_migration_profiles.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "tests/integration/sdl_editor_and_migration_profiles.rs"
contract_level: 5
design_path: "tests/integration/sdl_editor_and_migration_profiles.contract.md"
implementation_path: "tests/integration/sdl_editor_and_migration_profiles.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-88EAE4D9D34369246C06-R154-01","REQ-88EAE4D9D34369246C06-R154-02","REQ-88EAE4D9D34369246C06-R193-01","REQ-88EAE4D9D34369246C06-R196-01","REQ-88EAE4D9D34369246C06-R197-01","REQ-88EAE4D9D34369246C06-R237-01"]
test_ids: ["TEST-88EAE4D9D34369246C06-440AC05233","TEST-88EAE4D9D34369246C06-C1C70FE99F","TEST-88EAE4D9D34369246C06-EE18F1FF61","TEST-88EAE4D9D34369246C06-R154-01","TEST-88EAE4D9D34369246C06-R154-02","TEST-88EAE4D9D34369246C06-R193-01","TEST-88EAE4D9D34369246C06-R196-01","TEST-88EAE4D9D34369246C06-R197-01","TEST-88EAE4D9D34369246C06-R237-01"]
referenced_requirement_ids: ["P058","P059","P060","P099"]
prior_document_sha256: "aeeab48c537d7e7cb57f0389b1f0fbf176f0886e78a596760d0b8ca79c5cce3a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e5b9b1453643c8a76eb6e51e8bda253662759a9b667552f494e0a9c2c90ba89c"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-88EAE4D9D34369246C06-EE18F1FF61"],"verification":["TEST-88EAE4D9D34369246C06-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-88EAE4D9D34369246C06-R154-01","test":"TEST-88EAE4D9D34369246C06-R154-01","status":"NotRun"},{"requirement":"REQ-88EAE4D9D34369246C06-R154-02","test":"TEST-88EAE4D9D34369246C06-R154-02","status":"NotRun"},{"requirement":"REQ-88EAE4D9D34369246C06-R193-01","test":"TEST-88EAE4D9D34369246C06-R193-01","status":"NotRun"},{"requirement":"REQ-88EAE4D9D34369246C06-R196-01","test":"TEST-88EAE4D9D34369246C06-R196-01","status":"NotRun"},{"requirement":"REQ-88EAE4D9D34369246C06-R197-01","test":"TEST-88EAE4D9D34369246C06-R197-01","status":"NotRun"},{"requirement":"REQ-88EAE4D9D34369246C06-R237-01","test":"TEST-88EAE4D9D34369246C06-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P058–P060 qualified formatter, editor host and migration DSL owner."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"language server and migration DSL effect profile held."}
approved_design_scopes: ["VERIFY-SDL_EDITOR_AND_MIGRATION_PROFILES: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/sdl_editor_and_migration_profiles.rs

**Proposed test source, design only.** Owner: testkit. [P058](../../docs/implementation/258-p058-canonical-sdl-formatter.md) · [P059](../../docs/implementation/259-p059-readonly-language-server.md) · [P060](../../docs/implementation/260-p060-sdl-schema-migration-dsl.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Apply edit to document generation D, compute diagnostics privately, then deliver them after D+1 arrives. They cannot be presented as current results or apply a schema change. A separately approved migration plan with stale catalog basis must refuse without fallback execution.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M45-008](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-008).

Use a deterministic migration-input generator across inert source/target descriptor pairs. Retain one independently reviewed compatible mapping plus stale expected source generation and unknown target type variants. Only the compatible input may reach private staging, and none publishes except at explicit qualified final authority. Retain failing seed and both descriptor identities, not live data.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Compute inert old-generation migration preview while adjacent current schema changes only a different field. Old preview may remain labelled historical but cannot become executable via UI acceptance; transaction authority checks exact expected basis and refuses stale attempt. Emit editor diagnostics generation versus catalog cut independently.

## Paired interface R092 · V08

[Integration rule V08](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v08) · [Counterpart](../../fuzz/fuzz_targets/query_parse.contract.md).

V08 freshness half paired with query_parse: on document generation 7 build inert diagnostics and staged migration intent; deliver after generation 8. Render only as stale historical evidence where permitted, never current apply authority. Positive reread current text and plan binds exact catalog epoch; final migration admission still distinct. Emit source edit order, parser provenance and actual catalog effects.

## Implementation acceptance R096-TESTS-22

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C22 fixture: an authorized editor draft emits valid preview for schema epoch 3. Change catalog to 4 before accepting preview, even if edited field name still resolves. Stale preview may display labelled historical diagnostics only; no migration publish, no automatic rebinding. Drop stale preview authority and emit parse version, applied generation and exact refusal reason.

## End-to-end schedule R099-V07-3

[Implementation schedule V07](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v07) · [Step 1](../../fuzz/fuzz_targets/schema_parse.contract.md#end-to-end-schedule-r099-v07-1) · [Step 2](../../tests/compatibility/schema_versions.contract.md#end-to-end-schedule-r099-v07-2). Documentary acceptance only; not executed.

V07 independent observable: current editor may label qualified preview obsolete but cannot present it as an applied migration. Count zero catalog publications from stale preview, one in separately authorized matching control; old snapshot maps original A and new snapshot only its admitted rename. Emit evidence of parse, expected catalog generation and actual authority decision separately.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R099-V07-3 bind editor/parser and migration service to their exact target and grammar/profile, correlate preview's expected catalog generation G7 with independently proved G8 before approval. Capture zero catalog effects from stale preview and one from the independently authorized matching control, along with old/new stable field identity. Missing actual catalog commit or generation-observer trace is Incomplete, not proof that an obsolete diagnostic was harmless.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire inert editor front end via languages/samueldb-language-api/src/diagnostics.rs and approved migration authority in samueldb-migration/src/executor.rs as separate feature rows. Freeze source document generation and independent catalog epoch before parse/diff, then observe current admission upon apply. UI readiness consumes diagnostic basis separately from actual catalog disposition; missing version fence or effect observer blocks migration success, not editor preview.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R099-V07-3: stale G7 preview after observed competing catalog G8 must remain obsolete and cannot publish a schema change. Reached applied migration from stale preview is Fail; missing editor-generation or current publication witness is Incomplete. Preserve inert draft and descriptor evidence, discard only private stale planning state, then rerun same epoch conflict or separately qualified rebind without rewriting prior verdict.

## Master clause reconciliation R118 M45-008

[Pinned master clause M45-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2895-L2895) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m45-008). Reviewed-partial; design only, runtime NotRun.

Generate inert schema migration inputs from independent finite old/new mappings, varying one required stable reference or expected catalog generation at a time. A valid named preview can be retained as explanatory evidence, but dangling target mapping or stale generation refuses publication and leaves old schema unchanged. Preserve reproducible generator seed, intended owner transition and actual candidate disposition separately, without invoking a live estate.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later P058 formatter, P059 readonly language server, and P060 schema migration cases, each separately admitted; inert diagnostics or a qualified SDL parser is not migration execution. Editor/catalog owners bind source generation and current expected schema basis; stale preview is labelled obsolete, never executed. Missing planner/executor or current authority blocks migration while preserving allowed diagnostics. Requalify grammar/descriptor transformations and migration profile separately.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Keep inert diagnostics through languages/samueldb-language-api/src/diagnostics.rs distinct from qualified catalog mutation in samueldb-migration/src/executor.rs. A fixture can deliver intentionally delayed diagnostics, but cannot turn preview approval into schema authority or rewrite expected current epoch. Missing current manifest/authority observer leaves install blocked and diagnostics explicitly historical or unavailable.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR22 fixture: inert preview references catalog epoch G7 and exact selected source document generation. Publish unrelated authorized G8 change before approval, then independent state oracle says stale preview performs zero schema mutations even if fields look identical. Positive refreshed authorized plan checked separately. Preserve diagnostics generation, catalog basis, actual authority decision and no effect count. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R130 | Review section |
| Does not own | L72: Dependency and authority boundary R130 | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L28: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R087 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/sdl_editor_and_migration_profiles.rs | Review section |
| Concurrency | L40: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R116 | Review section |
| Recovery | L54: Failure decisions R116 | Review section |
| Serialization | L52: literal candidate | Review context |
| Compatibility | L66: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/sdl_editor_and_migration_profiles.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-88EAE4D9D34369246C06-440AC05233 | 5 | evidence_group |
| TEST-88EAE4D9D34369246C06-C1C70FE99F | 42 | evidence_group |
| TEST-88EAE4D9D34369246C06-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: Compute inert old-generation migration preview while adjacent current schema changes only a different field. Old preview may remain labelled historical but cannot become executable via UI acceptance; transaction authority checks exact expected basis and refuses stale attempt. Emit editor diagnostics generation versus catalog cut independently. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R130; L77: Keep inert diagnostics through languages/samueldb-language-api/src/diagnostics.rs distinct from qualified catalog mutation in samueldb-migration/src/executor.rs. A fixture can deliver intentionally delayed diagnostics, but cannot turn preview approval into schema authority or rewrite expected current epoch. Missing current manifest/authority observer leaves install blocked and diagnostics explicitly historical or unavailable.; existing IDs TEST-88EAE4D9D34369246C06-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R116; L59: R099-V07-3: stale G7 preview after observed competing catalog G8 must remain obsolete and cannot publish a schema change. Reached applied migration from stale preview is Fail; missing editor-generation or current publication witness is Incomplete. Preserve inert draft and descriptor evidence, discard only private stale planning state, then rerun same epoch conflict or separately qualified rebind without rewriting prior verdict. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R134; L83: WR22 fixture: inert preview references catalog epoch G7 and exact selected source document generation. Publish unrelated authorized G8 change before approval, then independent state oracle says stale preview performs zero schema mutations even if fields look identical. Positive refreshed authorized plan checked separately. Preserve diagnostics generation, catalog basis, actual authority decision and no effect count. NotRun.; existing IDs TEST-88EAE4D9D34369246C06-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL editing/formatter/migration fixture checks current document generation, read-only diagnostics and separate approved catalog-changing plan.

Controlling and related design paths: [258-p058-canonical-sdl-formatter.md](../../docs/implementation/258-p058-canonical-sdl-formatter.md) · [259-p059-readonly-language-server.md](../../docs/implementation/259-p059-readonly-language-server.md) · [260-p060-sdl-schema-migration-dsl.md](../../docs/implementation/260-p060-sdl-schema-migration-dsl.md).

### Normative behaviour and paired acceptance

**REQ-88EAE4D9D34369246C06-R154-01.** Diagnostics from stale document generation MUST NOT be reported as current or applied as schema changes.

**TEST-88EAE4D9D34369246C06-R154-01 (NotRun; verifies REQ-88EAE4D9D34369246C06-R154-01).** NotRun: Compute diagnostics for D, replace document by D+1 before delivery; assert no current-D+1 diagnostic claim, no schema mutation.

**REQ-88EAE4D9D34369246C06-R154-02.** Approved migration MUST match current catalog basis; stale plan MUST NOT run fallback migration.

**TEST-88EAE4D9D34369246C06-R154-02 (NotRun; verifies REQ-88EAE4D9D34369246C06-R154-02).** NotRun: Approve plan M at catalog C, advance catalog to C+1, submit M; assert conflict and zero schema changes from M.

### Applicability and remaining decisions

Formatting, read-only language server and migrations are separately governed P058–P060 profiles.

**Open before D4:** Actual editor state/formatter and migration owner fences remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep formatter AST-equivalence, read-only editor diagnostics and migration authorization separate. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [258-p058-canonical-sdl-formatter.md](../../docs/implementation/258-p058-canonical-sdl-formatter.md) · [259-p059-readonly-language-server.md](../../docs/implementation/259-p059-readonly-language-server.md) · [260-p060-sdl-schema-migration-dsl.md](../../docs/implementation/260-p060-sdl-schema-migration-dsl.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [query_parse.contract.md](../../fuzz/fuzz_targets/query_parse.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../docs/implementation/427-r096-negative-controls-and-acceptance.md).

**REQ-88EAE4D9D34369246C06-R193-01.** Editor or formatter success MUST NOT imply migration effect approval or change catalog epoch.

**TEST-88EAE4D9D34369246C06-R193-01 (NotRun; verifies REQ-88EAE4D9D34369246C06-R193-01).** Freeze admitted SDL source, format twice and compare canonical exact text plus unchanged AST via independent expected tree. Read-only editor on same revision emits no writes; stale expected epoch migration refuses before dispatch. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P058–P060 qualified formatter, editor host and migration DSL owner..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

SDL-FMT1-Q0 exact positive no-comment SDL0 formatter only. New independently proposed verification-only attachment: existing source tests/integration/sdl_editor_and_migration_profiles.rs as one private child module of crates/languages/samueldb-sdl/src/formatter.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector sdl-fmt1-q0-syntax (default-off, no combined selectors). Path relative to declaring source directory ../../../../tests/integration/sdl_editor_and_migration_profiles.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [formatter.contract.md](../../crates/languages/samueldb-sdl/src/formatter.contract.md).

**REQ-88EAE4D9D34369246C06-R196-01.** Qualified formatter MUST retain exact literal bytes, field order and terminal punctuation, second pass byte-idempotent.

**TEST-88EAE4D9D34369246C06-R196-01 (NotRun; verifies REQ-88EAE4D9D34369246C06-R196-01).** NotRun: Input FROM  items WHERE price=DEC "1.2300" SELECT label,id; expected FROM items WHERE price = DEC "1.2300" SELECT label, id; followed by LF. Preserve literal bytes and projection. Reparse same edition; equal numeric spelling "1.23" is not permissible replacement. No editor/provider/effect calls. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** language server and migration DSL effect profile held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/sdl_editor_and_migration_profiles.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-SDL_EDITOR_AND_MIGRATION_PROFILES. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-88EAE4D9D34369246C06-R197-01.** Preserve exact approved role tests/integration/sdl_editor_and_migration_profiles.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-88EAE4D9D34369246C06-R197-01 (NotRun; verifies REQ-88EAE4D9D34369246C06-R197-01).** RV197-APPROVAL: compare exact tests/integration/sdl_editor_and_migration_profiles.contract.md membership and scope VERIFY-SDL_EDITOR_AND_MIGRATION_PROFILES with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-88EAE4D9D34369246C06-R237-01: This role MUST preserve private selected formatter test, literal decimal spelling, field order, source identity, token map, byte-idempotence and undergrant refusal. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-88EAE4D9D34369246C06-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
