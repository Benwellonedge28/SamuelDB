---
document_id: "SDB-DOC-AFF01EEB6001C6B3AE08"
title: "Contract: tests/integration/external_read_language_profiles.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "tests/integration/external_read_language_profiles.rs"
contract_level: 5
design_path: "tests/integration/external_read_language_profiles.contract.md"
implementation_path: "tests/integration/external_read_language_profiles.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AFF01EEB6001C6B3AE08-R153-01","REQ-AFF01EEB6001C6B3AE08-R153-02","REQ-AFF01EEB6001C6B3AE08-R193-01","REQ-AFF01EEB6001C6B3AE08-R197-01","REQ-AFF01EEB6001C6B3AE08-R198-01","REQ-AFF01EEB6001C6B3AE08-R237-01"]
test_ids: ["TEST-AFF01EEB6001C6B3AE08-440AC05233","TEST-AFF01EEB6001C6B3AE08-9A4EC0A2BE","TEST-AFF01EEB6001C6B3AE08-E92D4DB7BD","TEST-AFF01EEB6001C6B3AE08-R153-01","TEST-AFF01EEB6001C6B3AE08-R153-02","TEST-AFF01EEB6001C6B3AE08-R193-01","TEST-AFF01EEB6001C6B3AE08-R197-01","TEST-AFF01EEB6001C6B3AE08-R198-01","TEST-AFF01EEB6001C6B3AE08-R237-01"]
referenced_requirement_ids: ["P055","P056","P057"]
prior_document_sha256: "1148142537df30c06640499d5afe895ccecf7fe1f58432cf0a7a81f7da10024d"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef7a7d2326125db5925882828f3a92953678f0b2e54ffecde61048dc9d1668f3"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-AFF01EEB6001C6B3AE08-E92D4DB7BD"],"verification":["TEST-AFF01EEB6001C6B3AE08-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-AFF01EEB6001C6B3AE08-R153-01","test":"TEST-AFF01EEB6001C6B3AE08-R153-01","status":"NotRun"},{"requirement":"REQ-AFF01EEB6001C6B3AE08-R153-02","test":"TEST-AFF01EEB6001C6B3AE08-R153-02","status":"NotRun"},{"requirement":"REQ-AFF01EEB6001C6B3AE08-R193-01","test":"TEST-AFF01EEB6001C6B3AE08-R193-01","status":"NotRun"},{"requirement":"REQ-AFF01EEB6001C6B3AE08-R197-01","test":"TEST-AFF01EEB6001C6B3AE08-R197-01","status":"NotRun"},{"requirement":"REQ-AFF01EEB6001C6B3AE08-R198-01","test":"TEST-AFF01EEB6001C6B3AE08-R198-01","status":"NotRun"},{"requirement":"REQ-AFF01EEB6001C6B3AE08-R237-01","test":"TEST-AFF01EEB6001C6B3AE08-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Independent P055 GraphQL, P056 SPARQL and P057 Cypher selected grammars and read authority."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the explicit external SQL0-Q0 read compatibility branch using already approved exact SQL0 owner path; P055 GraphQL, P056 SPARQL and P057 Cypher remaining actual frontends/graph providers and neutral lowering not selected or qualified."}
approved_design_scopes: ["EXTERNAL-READ-SQL0-VERIFY: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/external_read_language_profiles.rs

**Proposed test source, design only.** Owner: testkit. [P055](../../docs/implementation/239-p055-graphql-read-adapter.md) · [P056](../../docs/implementation/240-p056-sparql-read-adapter.md) · [P057](../../docs/implementation/241-p057-cypher-read-adapter.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent boundary fixtures (R080)

Conflicting GraphQL fields aliased to one incompatible response key refuse before dispatch. Independently verify a registered scalar above 2^53 and deny a continuation under changed binding without partial output or SQL fallback.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use one admitted GraphQL named query with declared variable and two aliases reading same permitted exact typed value; reject inconsistent response-key collision before source dispatch. Independent SPARQL/Cypher fixture profiles and evidence must not inherit this pass. Emit adapter profile, scope, dispatched count and all-or-none response status.

## Paired interface R092 · V05

[Integration rule V05](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v05) · [Counterpart](../../tests/integration/federation.contract.md).

V05 request half paired with federation: approved GraphQL named query using one published field and typed variable reads only the projected relation in fixture. Remove authorized projection schema or set a stale cursor identity and verify zero qualified federated dispatch; positive case separately records admitted typed filter and scope. Parser or familiar query syntax alone does not select a source.

## Implementation acceptance R096-TESTS-11

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C11 fixture: separately admitted narrowed GraphQL profile exact source and typed variable, plus same visible text requiring unsupported introspection. Bind lexically valid missing capability before any source traversal. Expect typed Unsupported and zero shared dispatch; admitted projection schema control returns expected exact values. Emit parser, profile admission and actual dispatch counters separately.

## End-to-end schedule R101-V05-1

[Implementation schedule V05](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v05) · [Step 2](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#end-to-end-schedule-r101-v05-2) · [Step 3](../../tests/integration/federation.contract.md#end-to-end-schedule-r101-v05-3). Documentary acceptance only; not executed.

V05 setup: separately admitted GraphQL narrow projection Q over two eligible federation sources with fixed typed filter and known source-cut vector. Both sources independently return one occurrence with same display, exact source ownership retained. Bind capability/profile and scope before source dispatch, no compatibility claims for other adapters. NotRun.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V05-1 pin narrow GraphQL adapter/target, registered projection, exact typed filter and both source cuts. Reference separately expects two source occurrences, not a deduplicated display string. If query qualification/authorized source-dispatch counters are unavailable, Incomplete; a fault from one denied route cannot qualify unrelated drivers or fallback language support.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require qualified chosen frontend implementing languages/samueldb-language-api/src/frontend.rs and exact shared relational lowering plus source authority through samueldb-query/src/federation.rs where used. Load adapter-specific acceptance corpus before typed bind and authority, then feed dispatch/response to compatibility consumer. Missing frontend version, field-auth or matcher observer blocks only that adapter, never fallback to another language or qualification of all projections.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R101-V05-1: unqualified adapter, projection schema or exact filter feature supports an explicit refusal; dispatch despite the observed missing permission/profile is Fail. Missing admitted profile or actual adapter dispatch witness is Incomplete. Keep synthetic source scopes/cuts and governed projection digest, cancel staged request only, and rerun exact named GraphQL profile rather than using SQL or another adapter to produce expected result.

## Master clause reconciliation R120 M50-003

[Pinned master clause M50-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2983-L2983) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m50-003). Reviewed-partial; design only, runtime NotRun.

Stable public surface proof for a narrow declared read profile compares an approved public request/result and error vocabulary across exact versioned releases, including explicit unsupported feature. With same request text, a removed qualified projection or changed typed return must be detected under the committed compatibility policy, not hidden by transport status. Registry and operator evidence remain interface-scoped and do not claim full GraphQL/SPARQL/Cypher conformance.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later individual GraphQL/SPARQL/Cypher admitted subset, not blanket language compliance or SQL/SDL proof. Registered frontend and existing shared query/security owners must qualify exact grammar, projection and dispatch semantics, with narrow declared coverage. Missing one adapter row leaves that interface unavailable rather than fallback; requalify schema/capability/ordering boundary and target selection before advertising compatible driver behavior.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind via the qualified frontend contract languages/samueldb-language-api/src/frontend.rs and request projection through admitted shared executor samueldb-query/src/execution/executor.rs. Scope fixture grants only the declared language subset and synthetic sources. Runner cannot invoke planner behind denied frontend or patch field access to model adapter. Unknown interface version, missing observer or undispatched denied field stays unsupported or incomplete, not SQL fallback.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR06 fixture: approved narrow GraphQL projection over two typed records, exact variable and no unsupported directives, using one fixed schema version. Negative same text with incompatible cursor/filter or unsupported introspection must dispatch nothing. Retain actual scope/adapter version, named admission/response control and independent expected typed data. Passing projection cannot qualify a different adapter or full GraphQL. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L8: Independent boundary fixtures (R080) | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R111 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R087 | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/external_read_language_profiles.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L64: literal candidate | Review context |
| Resource safety | L40: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R115 | Review section |
| Recovery | L48: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/external_read_language_profiles.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-AFF01EEB6001C6B3AE08-440AC05233 | 5 | evidence_group |
| TEST-AFF01EEB6001C6B3AE08-9A4EC0A2BE | 36 | evidence_group |
| TEST-AFF01EEB6001C6B3AE08-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R087; L17: Use one admitted GraphQL named query with declared variable and two aliases reading same permitted exact typed value; reject inconsistent response-key collision before source dispatch. Independent SPARQL/Cypher fixture profiles and evidence must not inherit this pass. Emit adapter profile, scope, dispatched count and all-or-none response status. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: Bind via the qualified frontend contract languages/samueldb-language-api/src/frontend.rs and request projection through admitted shared executor samueldb-query/src/execution/executor.rs. Scope fixture grants only the declared language subset and synthetic sources. Runner cannot invoke planner behind denied frontend or patch field access to model adapter. Unknown interface version, missing observer or undispatched denied field stays unsupported or incomplete, not SQL fallback.; existing IDs TEST-AFF01EEB6001C6B3AE08-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R115; L53: R101-V05-1: unqualified adapter, projection schema or exact filter feature supports an explicit refusal; dispatch despite the observed missing permission/profile is Fail. Missing admitted profile or actual adapter dispatch witness is Incomplete. Keep synthetic source scopes/cuts and governed projection digest, cancel staged request only, and rerun exact named GraphQL profile rather than using SQL or another adapter to produce expected result. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R134; L77: WR06 fixture: approved narrow GraphQL projection over two typed records, exact variable and no unsupported directives, using one fixed schema version. Negative same text with incompatible cursor/filter or unsupported introspection must dispatch nothing. Retain actual scope/adapter version, named admission/response control and independent expected typed data. Passing projection cannot qualify a different adapter or full GraphQL. NotRun.; existing IDs TEST-AFF01EEB6001C6B3AE08-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Testkit consumes explicitly approved adapter/edition and exact typed source schema/snapshot and variables for a read-only external-language request, records independently expected typed output and admission/dispatch boundary.

Controlling and related design paths: [239-p055-graphql-read-adapter.md](../../docs/implementation/239-p055-graphql-read-adapter.md) · [173-auth1-row-field-and-plan-obligations.md](../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [105-sdl-foundation-and-workspace.md](../../docs/implementation/105-sdl-foundation-and-workspace.md).

### Normative behaviour and paired acceptance

**REQ-AFF01EEB6001C6B3AE08-R153-01.** MUST qualify each external adapter separately; full grammar parity or execution cannot follow a narrow successful projection. Unknown required directive/introspection or incompatible cursor/filter must refuse before dispatch, no hidden SQL/SDL fallback.

**TEST-AFF01EEB6001C6B3AE08-R153-01 (NotRun; verifies REQ-AFF01EEB6001C6B3AE08-R153-01).** Using P055 approved narrow GraphQL projection over two known records, exact named variable and pinned schema version, compare independently expected typed rows. Add unsupported directive/introspection or incompatible cursor on same input: zero dispatch; no full GraphQL conformance from the positive control.

**REQ-AFF01EEB6001C6B3AE08-R153-02.** MUST retain exact type identity, policy and resource completeness after parsing, without allowing projected/hidden field presence to leak through filters, diagnostic, cursor or total.

**TEST-AFF01EEB6001C6B3AE08-R153-02 (NotRun; verifies REQ-AFF01EEB6001C6B3AE08-R153-02).** Use authorized field name and forbidden filter on same two-row shape. Authorized control returns exact permitted values; denied control invokes no forbidden predicate or data retrieval, with sanitized error only. Wrong schema version or stale scoped token refuses rather than reinterpret source text.

### Applicability and remaining decisions

Read-adapter harness cannot grant mutation, trust, execution or general external syntax. G1-V does not acquire network/SQL/SDL support.

**Open before D4:** Exact approved P055 grammar capabilities, scoped binder/egress and runtime instrumentation NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Retain each frontend's exact semantics and only the owner-admitted lowering subset; no generic parser success equates qualification. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [239-p055-graphql-read-adapter.md](../../docs/implementation/239-p055-graphql-read-adapter.md) · [240-p056-sparql-read-adapter.md](../../docs/implementation/240-p056-sparql-read-adapter.md) · [241-p057-cypher-read-adapter.md](../../docs/implementation/241-p057-cypher-read-adapter.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [federation.contract.md](federation.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../docs/implementation/427-r096-negative-controls-and-acceptance.md) · [432-r101-end-to-end-schedules-round-four.md](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

**REQ-AFF01EEB6001C6B3AE08-R193-01.** A qualified read adapter MUST not forward unsupported mutation or broaden field authorization.

**TEST-AFF01EEB6001C6B3AE08-R193-01 (NotRun; verifies REQ-AFF01EEB6001C6B3AE08-R193-01).** Freeze rows [(1,7),(2,9)]; request admitted read-only predicate key 2 via each independently qualified frontend; compare exact [(2,9)]. Unsupported effect syntax or denied field gives no dispatch/released result. No adapter fallback to another language. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Independent P055 GraphQL, P056 SPARQL and P057 Cypher selected grammars and read authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

### EXTERNAL-READ-SQL0 candidate independent positive external SQL branch
This test contract covers the already approved SQL0-Q0 external SQL dialect only as a distinct source-target branch. It does NOT substitute SQL for GraphQL/SPARQL/Cypher, mark P055–057 tested, rename profiles or implement their frontends in test code. They remain explicitly blocked until independently selected parser/neutral lowering/catalog/graph providers and authority contracts exist; no provider discovery or generic frontend fallback.
Positive actual verification: using existing approved embedded host G1-V + Q0 + SQL0-Q0 owner route, create typed relation items in main namespace under explicit authorized local scope, with id nonnullable Integer primary and total nonnullable Integer fields, through genuine owner Write commit. Insert rows (1,7), (2,9007199254740993), (3,9) via typed owner writes, commit; capture one original authorized Read. Exact SQL source SELECT id, total FROM items WHERE id = 2 executes through existing SQL0 parser, validation/binding, Q0 reference and Core single terminal release, using this same original Read and current grants. Independently expected ordered complete result [(2,9007199254740993)] with original typed integers, not string/float; compare columns and exact typed values. Within separate one-shot child attempt of same original live Read, execute equivalent direct Q0 typed Scan/Filter/Projection with same admitted relation and exact integer predicate, compare complete independently expected results without opening a separate source snapshot or weakening authorization. Separate authorized absence SELECT id,total FROM items WHERE id = 8 returns complete empty with original projection metadata, not unsupported/denied. Close every child and explicit parent Read End, release results and close owner instance.
Negative cases before any owner read/release: valid SQL0 but excluded ORDER BY id ASC, LIMIT 0 or STAR -> UnsupportedSql under narrow SQL0-Q0, not accepted as no-op; second statement appended to valid source -> SyntaxError, no partial execution; denied total field or wrong relation -> scoped refusal, never Null/missing value or discovery; absent parser profile, unsupported GraphQL/SPARQL/Cypher source -> independent profile/grammar Unsupported with zero fallback or graph fetch. Use exact existing SQL0 diagnostic precedence and current Core grant fences; no actual remote transport, SQL write, external credentials, UDF, graph index, live external language admission or provider. Positive actual compiled adapter required; a test stub or independent parsing of fixture strings cannot substitute. Scope tests actual external SQL interoperability only; labels for P055/56/57 held (nonexecution, not passing test). Actual Rust test, source graph and provider/runtime evidence remain NotRun.
Existing samueldb-example-embedded manifest under its already approved sql0-q0 selector, default off, inherits original G1-V-Q0 graph plus six SQL0 parser roles; exact named verification target external_read_language_profiles at ../../tests/integration/external_read_language_profiles.rs (from examples/embedded), required sql0-q0, invocation scoped exclusively to that existing SQL0-Q0 graph (no all-features, dialect union, new provider or new dev edges). Existing normal host→Query exact optional edge, Transaction/Core read extensions and prior dev-only Testkit/Encoding unchanged; 144 inherited library roles incl existing verification-only Testkit +21 Query roles + actual one test source =166. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [98-sql0-binding-and-exact-predicates.md](../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [100-sql0-goldens-and-conformance.md](../../docs/implementation/100-sql0-goldens-and-conformance.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [239-p055-graphql-read-adapter.md](../../docs/implementation/239-p055-graphql-read-adapter.md) · [240-p056-sparql-read-adapter.md](../../docs/implementation/240-p056-sparql-read-adapter.md) · [241-p057-cypher-read-adapter.md](../../docs/implementation/241-p057-cypher-read-adapter.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [cancellation.contract.md](../../crates/samueldb-query/src/cancellation.contract.md) · [executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) · [filter.contract.md](../../crates/samueldb-query/src/execution/filter.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/execution/mod.contract.md) · [operator.contract.md](../../crates/samueldb-query/src/execution/operator.contract.md) · [pipeline.contract.md](../../crates/samueldb-query/src/execution/pipeline.contract.md) · [policy_barrier.contract.md](../../crates/samueldb-query/src/execution/policy_barrier.contract.md) · [expression.contract.md](../../crates/samueldb-query/src/expression.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [logical_plan.contract.md](../../crates/samueldb-query/src/logical_plan.contract.md) · [parameter.contract.md](../../crates/samueldb-query/src/parameter.contract.md) · [physical_plan.contract.md](../../crates/samueldb-query/src/physical_plan.contract.md) · [profile.contract.md](../../crates/samueldb-query/src/profile.contract.md) · [statement.contract.md](../../crates/samueldb-query/src/statement.contract.md) · [validation.contract.md](../../crates/samueldb-query/src/validation.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/language/mod.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/language/sql/mod.contract.md) · [ast.contract.md](../../crates/samueldb-query/src/language/sql/ast.contract.md) · [lexer.contract.md](../../crates/samueldb-query/src/language/sql/lexer.contract.md) · [parser.contract.md](../../crates/samueldb-query/src/language/sql/parser.contract.md) · [validation.contract.md](../../crates/samueldb-query/src/language/sql/validation.contract.md).

**REQ-AFF01EEB6001C6B3AE08-R197-01.** External read test MUST independently exercise actual selected SQL0-Q0 parser/neutral binding/owner execution and preserve exact typed results without implying GraphQL/SPARQL/Cypher compatibility or fallback.

**TEST-AFF01EEB6001C6B3AE08-R197-01 (NotRun; verifies REQ-AFF01EEB6001C6B3AE08-R197-01).** EL0-01 actual SQL and direct Q0 on original pinned Read yield exact [(2,9007199254740993)]; EL0-02 authorized empty; EL0-03 excluded star/order/limit and second statement; EL0-04 denied field/foreign language no fallback; EL0-05 original child/parent drain and exact graph. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the explicit external SQL0-Q0 read compatibility branch using already approved exact SQL0 owner path; P055 GraphQL, P056 SPARQL and P057 Cypher remaining actual frontends/graph providers and neutral lowering not selected or qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/integration/external_read_language_profiles.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): EXTERNAL-READ-SQL0-VERIFY. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AFF01EEB6001C6B3AE08-R198-01.** Preserve exact approved role tests/integration/external_read_language_profiles.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AFF01EEB6001C6B3AE08-R198-01 (NotRun; verifies REQ-AFF01EEB6001C6B3AE08-R198-01).** RV198-APPROVAL: compare exact tests/integration/external_read_language_profiles.contract.md membership and scope EXTERNAL-READ-SQL0-VERIFY with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected owner-scoped implementation

Actual authorized SQL0-Q0 and equivalent direct Q0 on one original Read with exact independent row (2,9007199254740993), authorized absent row empty, prior explicit distinct committed input rows. Denied total projection remains Denied for present or absent key, wrong relation refused, order/limit/star refused before dispatch, trailing statement exact syntax refusal, foreign language source refuses selected SQL parser without fallback. Core releases exact typed rows, no separate empty-result descriptor carrier in this selected Q0 profile. Tests do not claim other external language adapters, independently observed call count, or wire metadata protocol.

**REQ-AFF01EEB6001C6B3AE08-R237-01.** Preserve the exact approved scope, ownership and fail-closed selector.

**TEST-AFF01EEB6001C6B3AE08-R237-01 (NotRun contract register; verifies REQ-AFF01EEB6001C6B3AE08-R237-01).** Reproduce the actual scoped positive and negative observations listed above; record separately collected local evidence without production or hosted readiness claims.
