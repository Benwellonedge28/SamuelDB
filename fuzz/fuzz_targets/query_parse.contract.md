---
document_id: "SDB-DOC-D0B0C56F4D79CD89FF57"
title: "Rust contract: fuzz/fuzz_targets/query_parse.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "fuzz/fuzz_targets/query_parse.rs"
contract_level: 5
design_path: "fuzz/fuzz_targets/query_parse.contract.md"
implementation_path: "fuzz/fuzz_targets/query_parse.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D0B0C56F4D79CD89FF57-813FFB0E44","REQ-D0B0C56F4D79CD89FF57-6D2BA34116","REQ-D0B0C56F4D79CD89FF57-R153-01","REQ-D0B0C56F4D79CD89FF57-R153-02","REQ-D0B0C56F4D79CD89FF57-R193-01","REQ-D0B0C56F4D79CD89FF57-R195-01","REQ-D0B0C56F4D79CD89FF57-R196-01","REQ-D0B0C56F4D79CD89FF57-R237-01"]
test_ids: ["TEST-D0B0C56F4D79CD89FF57-A2E94225D0","TEST-D0B0C56F4D79CD89FF57-DCB9B47944","TEST-D0B0C56F4D79CD89FF57-C887F60636","TEST-D0B0C56F4D79CD89FF57-R153-01","TEST-D0B0C56F4D79CD89FF57-R153-02","TEST-D0B0C56F4D79CD89FF57-R193-01","TEST-D0B0C56F4D79CD89FF57-R195-01","TEST-D0B0C56F4D79CD89FF57-R196-01","TEST-D0B0C56F4D79CD89FF57-R237-01"]
referenced_requirement_ids: ["F02","F17","P099"]
prior_document_sha256: "8697e8bbd22c2812ba9d35bad1b0286cbd78551655eee69175b3227acb6ff07f"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cbbafb6d2839359bc40e435720286027f2c3e688fe7ae7c07f0d91b92fb71b61"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D0B0C56F4D79CD89FF57-813FFB0E44","REQ-D0B0C56F4D79CD89FF57-6D2BA34116"],"dependency":["TEST-D0B0C56F4D79CD89FF57-C887F60636"],"verification":["TEST-D0B0C56F4D79CD89FF57-C887F60636"]}}
paired_requirement_tests: [{"requirement":"REQ-D0B0C56F4D79CD89FF57-R153-01","test":"TEST-D0B0C56F4D79CD89FF57-R153-01","status":"NotRun"},{"requirement":"REQ-D0B0C56F4D79CD89FF57-R153-02","test":"TEST-D0B0C56F4D79CD89FF57-R153-02","status":"NotRun"},{"requirement":"REQ-D0B0C56F4D79CD89FF57-R193-01","test":"TEST-D0B0C56F4D79CD89FF57-R193-01","status":"NotRun"},{"requirement":"REQ-D0B0C56F4D79CD89FF57-R195-01","test":"TEST-D0B0C56F4D79CD89FF57-R195-01","status":"NotRun"},{"requirement":"REQ-D0B0C56F4D79CD89FF57-R196-01","test":"TEST-D0B0C56F4D79CD89FF57-R196-01","status":"NotRun"},{"requirement":"REQ-D0B0C56F4D79CD89FF57-R237-01","test":"TEST-D0B0C56F4D79CD89FF57-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Selected SDL parser grammar and fuzz profile per R127; SQL and execution separately qualified."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"other SQL/SDL grammar branches and runtime execution stay excluded"}
approved_design_scopes: ["FUZZ-QUERY_PARSE: D4 scoped; runtime NotRun"]
---

# Rust contract: fuzz/fuzz_targets/query_parse.rs

**Status:** proposed design; source not included. **Target type:** Bounded fuzz target.  
**Source:** `fuzz/fuzz_targets/query_parse.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F17](../../docs/implementation/features/F17.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
SQL token/grammar fuzz entry point: consume declared scoped synthetic inputs and return a typed "fuzz target" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Scoped synthetic text yields valid bounded AST or redacted error; no execution/disk access.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Generate abstract syntax fragments from admitted grammar and compare parse stability under allowed whitespace between tokens. Unsupported generation seed must yield bounded diagnostic with source-local coordinates under one edition. Fuzz target holds no evaluator, provider or dispatch capability.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M45-005](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-005).

Generate valid bounded snippets from one admitted SDL grammar and compare whitespace variants only at token boundaries, allowing source spans to differ while typed syntax intent remains stable. A valid separate profile token sequence cannot be accepted under a mismatched profile by fallback. No planner/executor is available to the fuzz target.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Generate simple parameterized statements and paired syntax changing token classes at parameter positions. Typed parameter values enter only through binder input; inert parser cannot interpret values as query text. Compare required token shapes, bounded AST/diagnostics and zero executor calls; known unsupported profile does not attempt a fallback parser.

## Paired interface R092 · V08

[Integration rule V08](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v08) · [Counterpart](../../tests/integration/sdl_editor_and_migration_profiles.contract.md).

V08 parser half: generate two short supported synthetic statements differing by one admitted field token and retain generation-bound source spans. Current parse may produce fresh AST; bytes from old generation cannot be described as current merely because grammar still accepts them. Short/truncated input yields scoped diagnostic only. Fuzzer has no dispatch, planner or mutable catalog port.

## Paired interface R093 · V04

[Integration rule V04](../../docs/implementation/424-r093-complete-cross-module-handoff.md#v04) · [Counterpart](../../tests/integration/sdl_conformance.contract.md).

V04 pure syntax half: use S05 inert parse seed with one named parameter and generate bounded grammar-legal spacing variants plus trailing tokens. Compare accepted node/parameter inventory and consumed EOF independently of binder. Parameter omission and typed-value mismatch are binder fixture outcomes, not parse-time truth. Inputs never reach dispatcher or available language fallback; record exact parse profile and execution count zero.

## Implementation acceptance R094-TESTS-20

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A20 condition: SDL-0 S05 complete typed-parameter syntax under its grammar profile. Interrupt after valid prefix and append synthetic recognizable but unsupported second statement; whole-source parse must refuse before binder/dispatch. Free staged parser arena, report bounded source-local diagnostic, compare EOF checks and zero evaluator calls to permitted complete control. Typed argument authorization remains separate.

## End-to-end schedule R098-V05-1

[Implementation schedule V05](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v05) · [Step 2](../../tests/integration/typed_language_effects.contract.md#end-to-end-schedule-r098-v05-2) · [Step 3](../../tests/integration/sdl_conformance.contract.md#end-to-end-schedule-r098-v05-3). Documentary acceptance only; not executed.

V05 fixture/setup: published SDL-0 S05 syntactic text selecting id with named parameter k; bind expected typed Integer 9007199254740993 only in separate adapter. Provide companion synthetic input with extra unsupported statement after valid prefix. Freeze grammar version, expected token/EOF and pure zero-dispatch counters; use only offline bounded parser fixture.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V05-1 signoff capture grammar edition/build, S05 exact input and expected token/whole-input witness. Extra unsupported statement refuses whole input; prefix AST cannot trigger dispatcher. Typed Integer parameter admission belongs to separate binder case. No full-EOF or zero-dispatch observation gives Incomplete, not a successful negative parse run.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Once languages/samueldb-sdl/src/lexer/scanner.rs and languages/samueldb-sdl/src/parser/statement.rs support the named edition, bind only bounded parser dependencies and known S01/S05 plus whole-input negative seeds. Pass diagnostics/AST or invalid parse evidence to SDL conformance, keeping binder and dispatch as later independent consumers. Absent edition/EOF observer blocks claimed parse coverage; no adapter/execute or SQL fallback can be linked into the harness to fill it.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R098-V05-1, unrecorded full-input/EOF observation is Incomplete; fully reached valid-prefix-plus-extra case that executes prefix or returns canonical complete parse is Fail when the selected grammar forbids the extra line. Unadmitted edition is Unsupported before parser use. Keep synthetic seed, grammar/budget digest and separate typed publication evidence; rerun same corpus/edition only with independent complete-input and zero-dispatch observers.

## Master clause reconciliation R119 M45-005

[Pinned master clause M45-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2892-L2892) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m45-005). Reviewed-partial; design only, runtime NotRun.

Build deterministic grammar corpus with admitted standalone parameterized S05 and synthetic valid prefix plus unadmitted trailing statement. Use independent EOF and token-sequence expectation to distinguish inert AST acceptance from required rejection of entire document; no retrieval/binder/dispatch must exist in fuzz target. Record edition and minimum reproduced source; semantic permission and execution conformance remain independent.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later explicitly registered SDL-0 grammar lane. Language owner requires edition/registry and bounded complete-input versus unsupported trailing path evidence. Missing registered parser or EOF observer leaves parser profile unqualified; never invoke executor or SQL fallback to get a value. Requalify updated grammar edition or diagnostic bounds against independently frozen expected cases; AST coverage does not count as conformance of authorized reads.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Wire parser-only languages/samueldb-sdl/src/parser/statement.rs and edition-bound lexer to bounded test seeds, not lowering/dispatch execution authority. The harness may verify EOF and inert typed syntax, never run valid prefix or switch language after rejection. Missing full consumption diagnostic or selected grammar observer marks Incomplete; not permission to fall back to SQL or to open data provider.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ02 SDL lexical worksheet: use exact edition-registered S05 source plus complete unsupported trailing-statement control; oracle independently checks one named parameter k and full EOF. Retain grammar digest, fixture source identity, bounded diagnostic span and zero dispatch observation. A valid prefix AST is no substitute for whole-input acceptance; this pure parser fixture cannot prove Integer-binding or scoped query execution. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L83: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R112 | Review section |
| Serialization | L101: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D0B0C56F4D79CD89FF57-813FFB0E44 | 12 | requirement_group |
| REQ-D0B0C56F4D79CD89FF57-6D2BA34116 | 17 | requirement_group |
| TEST-D0B0C56F4D79CD89FF57-A2E94225D0 | 22 | evidence_group |
| TEST-D0B0C56F4D79CD89FF57-DCB9B47944 | 67 | evidence_group |
| TEST-D0B0C56F4D79CD89FF57-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: Generate simple parameterized statements and paired syntax changing token classes at parameter positions. Typed parameter values enter only through binder input; inert parser cannot interpret values as query text. Compare required token shapes, bounded AST/diagnostics and zero executor calls; known unsupported profile does not attempt a fallback parser. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-D0B0C56F4D79CD89FF57-813FFB0E44, REQ-D0B0C56F4D79CD89FF57-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Wire parser-only languages/samueldb-sdl/src/parser/statement.rs and edition-bound lexer to bounded test seeds, not lowering/dispatch execution authority. The harness may verify EOF and inert typed syntax, never run valid prefix or switch language after rejection. Missing full consumption diagnostic or selected grammar observer marks Incomplete; not permission to fall back to SQL or to open data provider.; existing IDs TEST-D0B0C56F4D79CD89FF57-C887F60636 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R112; L84: For R098-V05-1, unrecorded full-input/EOF observation is Incomplete; fully reached valid-prefix-plus-extra case that executes prefix or returns canonical complete parse is Fail when the selected grammar forbids the extra line. Unadmitted edition is Unsupported before parser use. Keep synthetic seed, grammar/budget digest and separate typed publication evidence; rerun same corpus/edition only with independent complete-input and zero-dispatch observers. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R132; L108: VQ02 SDL lexical worksheet: use exact edition-registered S05 source plus complete unsupported trailing-statement control; oracle independently checks one named parameter k and full EOF. Retain grammar digest, fixture source identity, bounded diagnostic span and zero dispatch observation. A valid prefix AST is no substitute for whole-input acceptance; this pure parser fixture cannot prove Integer-binding or scoped query execution. NotRun.; existing IDs TEST-D0B0C56F4D79CD89FF57-C887F60636 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D0B0C56F4D79CD89FF57-813FFB0E44, REQ-D0B0C56F4D79CD89FF57-6D2BA34116 and existing verification identifiers TEST-D0B0C56F4D79CD89FF57-C887F60636 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Testkit drives one explicitly selected SQL or SDL grammar edition with synthetic bounded text, deterministic seed and profile; output is unbound AST/request or safe diagnostic, independent consumption/span evidence and zero execution.

Controlling and related design paths: [105-sdl-foundation-and-workspace.md](../../docs/implementation/105-sdl-foundation-and-workspace.md) · [109-sdl-evolution-and-conformance.md](../../docs/implementation/109-sdl-evolution-and-conformance.md) · [sdl_conformance.contract.md](../../tests/integration/sdl_conformance.contract.md).

### Normative behaviour and paired acceptance

**REQ-D0B0C56F4D79CD89FF57-R153-01.** MUST validate full input, including EOF and edition-specific unsupported syntax, independent of valid prefix parse. SQL and SDL parser dispatch is explicit; no fallback language, no catalog/local data lookup or transaction effects from syntax. Preserve parameter identity and byte spans without leaking source.

**TEST-D0B0C56F4D79CD89FF57-R153-01 (NotRun; verifies REQ-D0B0C56F4D79CD89FF57-R153-01).** Use frozen SDL S05 source with exactly named k, then append unsupported trailing statement. Positive is a whole-input unbound request with k; trailing-control refuses and consumes no execution; same text supplied to a different frontend is not silently accepted via fallback. Independently compare exact UTF-8 spans, consumed EOF, grammar version and zero owner calls.

**REQ-D0B0C56F4D79CD89FF57-R153-02.** MUST charge bounded lexer/parser resource use, reject malformed UTF-8 or unsupported required edition without source disclosure and distinguish syntactic acceptance from binding/authorization. A successful AST does not certify typed execution.

**TEST-D0B0C56F4D79CD89FF57-R153-02 (NotRun; verifies REQ-D0B0C56F4D79CD89FF57-R153-02).** Fuzz long quoted literal, multibyte invalid input, and a token count beyond allocated grant. A valid complete request beyond budget refuses rather than truncates; invalid input under adequate budget fails safe diagnostic; no catalog, disk or mutation effects. Preserve minimized seed, edition, budget and cleanup proof.

### Applicability and remaining decisions

No SQL/SDL baseline execution, external parser service or query authority in harness; G1-V typed path remains separate.

**Open before D4:** Actual reviewed parser/fuzz build, grammar digest, independent token oracle and scope/resource instrumentation NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

A parser-only harness owns syntax evidence, not execution, schema lookup, or capability activation. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F02.md](../../docs/implementation/features/F02.md) · [F17.md](../../docs/implementation/features/F17.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [sdl_editor_and_migration_profiles.contract.md](../../tests/integration/sdl_editor_and_migration_profiles.contract.md) · [statement.contract.md](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md).

**REQ-D0B0C56F4D79CD89FF57-R193-01.** A malformed parameter or statement suffix MUST NOT be accepted as an earlier valid query prefix.

**TEST-D0B0C56F4D79CD89FF57-R193-01 (NotRun; verifies REQ-D0B0C56F4D79CD89FF57-R193-01).** Use the existing SDL S05 owner-admitted parser fixture then append a syntactically invalid trailing token and compare whole-input consumption; separately cap input byte grant below full spelling. No executable request or catalog mutation occurs in either case. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Selected SDL parser grammar and fuzz profile per R127; SQL and execution separately qualified..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use only SDL0 public neutral inert lowering, selected exact grammar and typed diagnostic return; no Query or provider edge. Freeze owner-recognized syntactic fixture from SDL0 registry (explicit named $Key and $key repeats), compare independent expected neutral named-slot list and full EOF, not execute AST. Apply only syntactically classified controls and deterministic characters; unknown syntax never earns semantics credit. Exact proposed isolated standard test target query_parse at fuzz_targets/query_parse.rs in samueldb-reference-fuzz; feature fuzz-sdl0 only, normal optional edges sdl, language-api, resource, error with sdl0-q0 on SDL, neutral-sdl0-q0 on language-api; g1-v on Resource/Error; zero dev/build/external and no product reachability. Use bounded synthetic deterministic seed/mutation corpus, actual owner public entry and independent oracle. No full-mode execution or live data. Source, defined seed iteration order, budget and selected graph immutable in one evidence run.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [lib.contract.md](../../crates/languages/samueldb-sdl/src/lib.contract.md) · [statement.contract.md](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md) · [sdl_conformance.contract.md](../../tests/integration/sdl_conformance.contract.md) · [110-sdl-reference-cases.md](../../docs/implementation/110-sdl-reference-cases.md).

**REQ-D0B0C56F4D79CD89FF57-R195-01.** Admitted SDL0 parse/lower MUST bind full source and preserve exact case-sensitive first lexical occurrence map, without parser fallback or execution.

**TEST-D0B0C56F4D79CD89FF57-R195-01 (NotRun; verifies REQ-D0B0C56F4D79CD89FF57-R195-01).** NotRun: freeze approved SQ-SDL02 literal FROM items WHERE id = $Key OR id = $key OR id = $Key SELECT id (62 bytes); references at [22,26), [35,39), [48,52), oracle [1,2,1]. Reverse supplied declaration order key=Integer(2), Key=Integer(9007199254740993); this pure parser/lowering target compares inert input shape and named slots, not execution. Append extra statement/trailing invalid token; no complete inert request. Under reduced lexical byte grant no verdict about uninspected tail. Compare inert request, consumed EOF, exact redacted diagnostic and zero provider/owner dispatch (not actual query evaluation).

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** other SQL/SDL grammar branches and runtime execution stay excluded.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion fuzz/fuzz_targets/query_parse.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): FUZZ-QUERY_PARSE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D0B0C56F4D79CD89FF57-R196-01.** Preserve exact approved role fuzz/fuzz_targets/query_parse.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D0B0C56F4D79CD89FF57-R196-01 (NotRun; verifies REQ-D0B0C56F4D79CD89FF57-R196-01).** RV196-APPROVAL: compare exact fuzz/fuzz_targets/query_parse.contract.md membership and scope FUZZ-QUERY_PARSE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Local selected verification source

Three native tests invoke public parse_sdl0 and neutral lowering only. exact_case_sensitive_references observes FROM items, projection id, exact three source spans [22,26),[35,39),[48,52), names Key/key/Key; an independent first-occurrence oracle yields [1,2,1], without pretending that the syntax owner binds typed Query slots. malformed_and_unobserved_tail verifies explicit suffix rejection and under-grant nondiagnostic refusal; deterministic_mutations_without_unjustified_grammar_oracle sweeps strict prefixes and seven single bit flips of each bounded ASCII position with weaker source identity and custody checks. All three tests and strict Clippy passed. Supplied typed argument binding remains separately qualified in real Query tests, not in this syntax-only package. No Query/provider dependency or typed execution.


## Revision 237 — Exact CV1 verification graph

**REQ-D0B0C56F4D79CD89FF57-R237-01.** Extend existing selected-test compile refusal to reject activation together with the newly approved fuzz-g1v-cv1 selector. Existing inert SDL0 oracle unchanged.

**TEST-D0B0C56F4D79CD89FF57-R237-01 (NotRun in design; verifies REQ-D0B0C56F4D79CD89FF57-R237-01).** Selected native compiler graph, independent fixtures and budgets, negative feature composition, no runtime authority. Actual local evidence indexed separately.
