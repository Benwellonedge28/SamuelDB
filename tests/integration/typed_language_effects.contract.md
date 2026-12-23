---
document_id: "SDB-DOC-8DABCEE9C49419F98DD3"
title: "Contract: tests/integration/typed_language_effects.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "tests/integration/typed_language_effects.rs"
contract_level: 5
design_path: "tests/integration/typed_language_effects.contract.md"
implementation_path: "tests/integration/typed_language_effects.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8DABCEE9C49419F98DD3-R154-01","REQ-8DABCEE9C49419F98DD3-R154-02","REQ-8DABCEE9C49419F98DD3-R193-01","REQ-8DABCEE9C49419F98DD3-R197-01","REQ-8DABCEE9C49419F98DD3-R198-01","REQ-8DABCEE9C49419F98DD3-R237-01"]
test_ids: ["TEST-8DABCEE9C49419F98DD3-440AC05233","TEST-8DABCEE9C49419F98DD3-C1C70FE99F","TEST-8DABCEE9C49419F98DD3-EE18F1FF61","TEST-8DABCEE9C49419F98DD3-R154-01","TEST-8DABCEE9C49419F98DD3-R154-02","TEST-8DABCEE9C49419F98DD3-R193-01","TEST-8DABCEE9C49419F98DD3-R197-01","TEST-8DABCEE9C49419F98DD3-R198-01","TEST-8DABCEE9C49419F98DD3-R237-01"]
referenced_requirement_ids: ["P051","P053","P054","P099"]
prior_document_sha256: "dfea756c06309fc54629e618b9e8abc73adf3f9c2af50ac2e2cfc601b706f057"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c99aed8ff14491188e14b17fe7f0fa6ad607013b0ae5172626d1dd12825dac9b"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-8DABCEE9C49419F98DD3-EE18F1FF61"],"verification":["TEST-8DABCEE9C49419F98DD3-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-8DABCEE9C49419F98DD3-R154-01","test":"TEST-8DABCEE9C49419F98DD3-R154-01","status":"NotRun"},{"requirement":"REQ-8DABCEE9C49419F98DD3-R154-02","test":"TEST-8DABCEE9C49419F98DD3-R154-02","status":"NotRun"},{"requirement":"REQ-8DABCEE9C49419F98DD3-R193-01","test":"TEST-8DABCEE9C49419F98DD3-R193-01","status":"NotRun"},{"requirement":"REQ-8DABCEE9C49419F98DD3-R197-01","test":"TEST-8DABCEE9C49419F98DD3-R197-01","status":"NotRun"},{"requirement":"REQ-8DABCEE9C49419F98DD3-R198-01","test":"TEST-8DABCEE9C49419F98DD3-R198-01","status":"NotRun"},{"requirement":"REQ-8DABCEE9C49419F98DD3-R237-01","test":"TEST-8DABCEE9C49419F98DD3-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P051/P053/P054 independently qualified lowering, DML and grouping profiles."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL conditional KV, SQL DML constraints/grouping language profile, transactions and policy effect authority remain held."}
approved_design_scopes: ["VERIFY-SDL-W1-NEUTRAL-EFFECT-SYNTAX: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/typed_language_effects.rs

**Proposed test source, design only.** Owner: testkit. [P051](../../docs/implementation/220-p051-sdl-conditional-kv.md) · [P053](../../docs/implementation/221-p053-restricted-sql-constraints-dml.md) · [P054](../../docs/implementation/222-p054-exact-sql-grouping.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Bind an admitted read-only typed plan, and a separately recognized statement requesting denied effects. Compare type/effect inventory against actual storage observations. Parsing and inert lowering may succeed where authorized; denied effects must cause zero dispatch, not run in a downgraded mode.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-017](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-017).

For one release-scoped typed plan bind selected ADR identifiers alongside the documented owner and effect authority. Swap an ADR or implementation contract for an unadopted alternative and require an unresolved provenance report, even if a sample returns an equal value. Fixture never auto-ratifies architectural decisions.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Bind a frontend unit producing both an admitted pure expression and a recognized effectful instruction outside its profile. Pure-only valid control dispatches one allowed evaluator call; mixed refused unit contributes none, without unknown-capability fallback. Record parse, effect classification, scoped admission and actual invocation counts distinctly.

## Paired interface R091 · L07

[Integration rule L07](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l07) · [Counterpart](../../tests/integration/sdl_bounded_procedure.contract.md).

L07 effects half: in same supported read-only profile attach a separately recognized effectful step to pure p(2). Syntax/IR acceptance cannot authorize mixed execution; refused candidate gives zero dispatch or persistent effects. Pure-only control returns 3. Compare actual evaluator calls independently of classifier tags.

## Implementation acceptance R097-TESTS-19

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D19 positive: admitted local exact read plan with pure predicate reaches read port once under matching authorization and typed input. Negative same typed result shape but effectful mutation instruction under read-only profile cannot execute either side-effectful plan or substitute weaker language; no mutation/staged effect. Discard refused plan and emit parse, bound effect, authorization and dispatch observations separately.

## End-to-end schedule R098-V05-2

[Implementation schedule V05](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v05) · [Step 1](../../fuzz/fuzz_targets/query_parse.contract.md#end-to-end-schedule-r098-v05-1) · [Step 3](../../tests/integration/sdl_conformance.contract.md#end-to-end-schedule-r098-v05-3). Documentary acceptance only; not executed.

V05 controlled interruption: before end-to-end admission, pause after complete inert parse and replace typed k with same-rendered Text; correct classification is typed bind refusal and zero scan. Extra-statement negative must never execute prefix; discard parser/plan stage. Positive Integer k under independently qualified SDL-0 reaches authorized read exactly once, no language fallback.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R098-V05-2 retain exact SDL-0 grammar/binder and execution target, same-rendered Integer/Text argument fingerprints and independent dispatch/scan counters. Type-mismatched or trailing-statement cases cannot execute a prefix, while named Integer control can issue one qualified read. If binder outcome, full-input consumption or no-dispatch evidence is absent, mark Incomplete, not a successful safe default.

## Build prerequisites and handoff R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Require declared frontend and edition metadata from languages/samueldb-language-api/src/frontend.rs, then admitted typed command routing through samueldb-query/src/execution/executor.rs. Freeze S05 and same-rendered Text/extra-step cases independently before parse, effect classification, authority and dispatch. Language readiness consumes the actual dispatch count independent of AST/effect tags; missing effect/owner observation blocks whole-operation proof, no parser fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R098-V05-2: same-rendered Text argument under Integer binding and unsupported extra instruction are expected to reject before execution on separate cases. Reached data traversal or prefix evaluation is Fail, while missing bind/EOF/dispatch observation is Incomplete. Keep inert AST fixture and exact registry/grant, free only owned parse/plan stage, rerun under same adapter rather than substituting language/profile.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A recognized syntax or inert shared-IR conversion cannot execute before language-specific bound types and requested effect admission. Construct read-qualified control and syntactically valid but unauthorized mutation/effect variant; capture bound owner, approved capability and actual dispatch counters separately. Missing frontend capability or current rights must refuse before effects, never select equivalent-looking executor under another language by fallback.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later registered frontend and exact effect-scoped execution proofs, not implied by G1-V typed operations or parsing. Frontend owns inert structure, shared query/transaction/security authorities own typed effect and dispatch. Unsupported/missing authority emits no dispatch, not execution via another language. Requalify profile edition/effect-lowering and permission witness when changed, independently from syntax/typed result shape.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use inert frontend through languages/samueldb-language-api/src/frontend.rs and effect application only through authorized samueldb-query/src/execution/executor.rs. Fixture classification may compare expected effect set, not add policy privileges or call read/write adapters to make unsupported syntax pass. Missing declared effect, dispatcher scope or bound field authority means refusal before effects; absent dispatch observer is Incomplete.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR28 fixture: separately qualified read-only typed frontend parses pure selection and additionally recognizes unsupported write-shaped request. Independent effect oracle permits dispatch only for qualified pure read; recognized unsupported effect does not execute a prefix, reroute to SQL or get weaker mode. Archive parse/bind/effect classifications and actual owner call/effect counts separately. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R130 | Review section |
| Does not own | L72: Dependency and authority boundary R130 | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R087 | Review section |
| Behaviour | L34: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/typed_language_effects.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R116 | Review section |
| Recovery | L54: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R126 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/typed_language_effects.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8DABCEE9C49419F98DD3-440AC05233 | 5 | evidence_group |
| TEST-8DABCEE9C49419F98DD3-C1C70FE99F | 42 | evidence_group |
| TEST-8DABCEE9C49419F98DD3-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: Bind a frontend unit producing both an admitted pure expression and a recognized effectful instruction outside its profile. Pure-only valid control dispatches one allowed evaluator call; mixed refused unit contributes none, without unknown-capability fallback. Record parse, effect classification, scoped admission and actual invocation counts distinctly. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R130; L77: Use inert frontend through languages/samueldb-language-api/src/frontend.rs and effect application only through authorized samueldb-query/src/execution/executor.rs. Fixture classification may compare expected effect set, not add policy privileges or call read/write adapters to make unsupported syntax pass. Missing declared effect, dispatcher scope or bound field authority means refusal before effects; absent dispatch observer is Incomplete.; existing IDs TEST-8DABCEE9C49419F98DD3-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R116; L59: R098-V05-2: same-rendered Text argument under Integer binding and unsupported extra instruction are expected to reject before execution on separate cases. Reached data traversal or prefix evaluation is Fail, while missing bind/EOF/dispatch observation is Incomplete. Keep inert AST fixture and exact registry/grant, free only owned parse/plan stage, rerun under same adapter rather than substituting language/profile. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R134; L83: WR28 fixture: separately qualified read-only typed frontend parses pure selection and additionally recognizes unsupported write-shaped request. Independent effect oracle permits dispatch only for qualified pure read; recognized unsupported effect does not execute a prefix, reroute to SQL or get weaker mode. Archive parse/bind/effect classifications and actual owner call/effect counts separately. NotRun.; existing IDs TEST-8DABCEE9C49419F98DD3-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed language effects harness contrasts admitted typed plan, recognized denied effect, exact result grouping and storage observations.

Controlling and related design paths: [220-p051-sdl-conditional-kv.md](../../docs/implementation/220-p051-sdl-conditional-kv.md) · [221-p053-restricted-sql-constraints-dml.md](../../docs/implementation/221-p053-restricted-sql-constraints-dml.md) · [222-p054-exact-sql-grouping.md](../../docs/implementation/222-p054-exact-sql-grouping.md).

### Normative behaviour and paired acceptance

**REQ-8DABCEE9C49419F98DD3-R154-01.** Recognition or inert lowering MUST NOT grant denied mutation effect or silently downgrade.

**TEST-8DABCEE9C49419F98DD3-R154-01 (NotRun; verifies REQ-8DABCEE9C49419F98DD3-R154-01).** NotRun: Submit recognizable SQL DML to read-only scoped profile; inspect plan effect inventory, assert zero storage dispatch and typed effect refusal.

**REQ-8DABCEE9C49419F98DD3-R154-02.** Conditional KV effect MUST honor actual admitted condition and revision evidence rather than syntax success.

**TEST-8DABCEE9C49419F98DD3-R154-02 (NotRun; verifies REQ-8DABCEE9C49419F98DD3-R154-02).** NotRun: Prepare revision-conditioned SDL operation, change revision before admission/dispatch; assert no stale mutation and no weaker unconditional execution.

### Applicability and remaining decisions

Each P051/P053/P054 profile independently gated; parser result is not executable authorization.

**Open before D4:** Actual lowering/effect admission and exact grouping evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Each frontend profile must yield the same authorized owner outcome only within its qualified subset; no implied equivalence beyond it. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [220-p051-sdl-conditional-kv.md](../../docs/implementation/220-p051-sdl-conditional-kv.md) · [221-p053-restricted-sql-constraints-dml.md](../../docs/implementation/221-p053-restricted-sql-constraints-dml.md) · [222-p054-exact-sql-grouping.md](../../docs/implementation/222-p054-exact-sql-grouping.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [sdl_bounded_procedure.contract.md](sdl_bounded_procedure.contract.md) · [428-r097-complete-acceptance-inventory.md](../../docs/implementation/428-r097-complete-acceptance-inventory.md).

**REQ-8DABCEE9C49419F98DD3-R193-01.** Invalid conditional KV operation or SQL constraint rejection MUST not be turned into unconditional mutation by lowering.

**TEST-8DABCEE9C49419F98DD3-R193-01 (NotRun; verifies REQ-8DABCEE9C49419F98DD3-R193-01).** Synthetic key k missing vs key j present Null; qualified condition ExpectMissing accepts k only. SQL restricted duplicate PK rejection leaves original row. Exact grouping fixture integers [1,1,2] count by key yields {1:2,2:1} under approved group scope, no wider SQL claim. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P051/P053/P054 independently qualified lowering, DML and grouping profiles..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

Existing approved SDL-W1 exact inert syntax shape and neutral lowering fixture only. Under the selected grammar, one explicit TRANSACTION block containing point DELETE, and independently one CREATE COLLECTION declaration. Preserve full token provenance, order and typed lexical tagged atom; neutral discriminator and typed names are inert syntax, not bound FieldIDs, mutation command admission, transaction, schema publication or authorization. Do not select SQL/SDL procedure or write effect owner. Existing contracts explicitly admit these syntax variants and their full EOF. Negative trailing second statement or malformed block never produces completed prefix. New private verification source proposal: exact tests/integration/typed_language_effects.rs relative ../../../../../tests/integration/typed_language_effects.rs to crates/languages/samueldb-sdl/src/lowering/write.rs as one private cfg(test)-only child under existing native sdl-w1-syntax selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [write.contract.md](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [write.contract.md](../../crates/languages/samueldb-sdl/src/parser/write.contract.md) · [write.contract.md](../../crates/languages/samueldb-language-api/src/surface/write.contract.md).

**REQ-8DABCEE9C49419F98DD3-R197-01.** SDL-W1 syntax-only lowering MUST preserve complete declared operation shape and original typed atoms without pretending a mutation was admitted or performed.

**TEST-8DABCEE9C49419F98DD3-R197-01 (NotRun; verifies REQ-8DABCEE9C49419F98DD3-R197-01).** NotRun: exact source TRANSACTION { DELETE FROM items WHERE id = INT "1"; };, neutral transaction with one Delete, object items, point id, tagged exact literal INT text 1, no guard, full EOF/source span. Separate CREATE COLLECTION items AS RELATION { id INTEGER PRIMARY KEY, label TEXT NOT NULL }; yields inert declaration preserving order and nonnull flags. Append another statement or remove closing brace, no neutral result. Verify separate counter zero host/authority/ledger calls and no typed FieldID assignment.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL conditional KV, SQL DML constraints/grouping language profile, transactions and policy effect authority remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/integration/typed_language_effects.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): VERIFY-SDL-W1-NEUTRAL-EFFECT-SYNTAX. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8DABCEE9C49419F98DD3-R198-01.** Preserve exact approved role tests/integration/typed_language_effects.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8DABCEE9C49419F98DD3-R198-01 (NotRun; verifies REQ-8DABCEE9C49419F98DD3-R198-01).** RV198-APPROVAL: compare exact tests/integration/typed_language_effects.contract.md membership and scope VERIFY-SDL-W1-NEUTRAL-EFFECT-SYNTAX with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected inert SDL W1 syntax verification

Private test of actual parser and lowering, exact original source identity, complete point Delete transaction, exact tagged INT span/body and names, no guard, complete ordered Create relation declaration with integer primary/nonnullable text fields. No bound FieldIDs or mutation, no host callback or provider path. Incomplete block and concatenated trailing statements refuse whole-input syntax. Explicit charge settlement.

**REQ-8DABCEE9C49419F98DD3-R237-01.** Preserve exact source spans and independent whole-input operation shape while withholding semantic execution authority.

**TEST-8DABCEE9C49419F98DD3-R237-01 (NotRun contractual register; verifies REQ-8DABCEE9C49419F98DD3-R237-01).** Reproduce listed exact positive/negative parser and lowering observations under selected private test attachment, retain separately recorded actual local evidence. No runtime mutation or host capability claim.
