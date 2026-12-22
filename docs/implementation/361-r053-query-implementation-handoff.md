---
document_id: "SDB-DOC-80AB0273AEC09EB0496F"
title: "Third implementation handoff: a bounded, shared read pipeline"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 17
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/361-r053-query-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/361-r053-query-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-80AB0273AEC09EB0496F-R164-01","REQ-80AB0273AEC09EB0496F-R165-01","REQ-80AB0273AEC09EB0496F-R166-01","REQ-80AB0273AEC09EB0496F-R167-01","REQ-80AB0273AEC09EB0496F-R168-01","REQ-80AB0273AEC09EB0496F-R169-01","REQ-80AB0273AEC09EB0496F-R170-01","REQ-80AB0273AEC09EB0496F-R171-01","REQ-80AB0273AEC09EB0496F-R172-01","REQ-80AB0273AEC09EB0496F-R172-02","REQ-80AB0273AEC09EB0496F-R189-01","REQ-80AB0273AEC09EB0496F-R190-01","REQ-80AB0273AEC09EB0496F-R191-01","REQ-80AB0273AEC09EB0496F-R192-01","REQ-80AB0273AEC09EB0496F-R194-01","REQ-80AB0273AEC09EB0496F-R197-01"]
test_ids: ["TEST-80AB0273AEC09EB0496F-R164-01","TEST-80AB0273AEC09EB0496F-R165-01","TEST-80AB0273AEC09EB0496F-R166-01","TEST-80AB0273AEC09EB0496F-R167-01","TEST-80AB0273AEC09EB0496F-R168-01","TEST-80AB0273AEC09EB0496F-R169-01","TEST-80AB0273AEC09EB0496F-R170-01","TEST-80AB0273AEC09EB0496F-R171-01","TEST-80AB0273AEC09EB0496F-R172-01","TEST-80AB0273AEC09EB0496F-R172-02","TEST-80AB0273AEC09EB0496F-R189-01","TEST-80AB0273AEC09EB0496F-R190-01","TEST-80AB0273AEC09EB0496F-R191-01","TEST-80AB0273AEC09EB0496F-R192-01","TEST-80AB0273AEC09EB0496F-R194-01","TEST-80AB0273AEC09EB0496F-R197-01"]
referenced_requirement_ids: ["F08","F17","F23","F56","F83"]
prior_document_sha256: "c89f37744182d39253870434803642f4d40e3216847a2f2e7936db4a6f22e2d1"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "96bd9bb6c60acccc8b721d633303aadd37234f649b606289e48d61ae7f2a1110"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-80AB0273AEC09EB0496F-R164-01","test":"TEST-80AB0273AEC09EB0496F-R164-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R165-01","test":"TEST-80AB0273AEC09EB0496F-R165-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R166-01","test":"TEST-80AB0273AEC09EB0496F-R166-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R167-01","test":"TEST-80AB0273AEC09EB0496F-R167-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R168-01","test":"TEST-80AB0273AEC09EB0496F-R168-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R169-01","test":"TEST-80AB0273AEC09EB0496F-R169-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R170-01","test":"TEST-80AB0273AEC09EB0496F-R170-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R171-01","test":"TEST-80AB0273AEC09EB0496F-R171-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R172-01","test":"TEST-80AB0273AEC09EB0496F-R172-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R172-02","test":"TEST-80AB0273AEC09EB0496F-R172-02","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R189-01","test":"TEST-80AB0273AEC09EB0496F-R189-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R190-01","test":"TEST-80AB0273AEC09EB0496F-R190-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R191-01","test":"TEST-80AB0273AEC09EB0496F-R191-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R192-01","test":"TEST-80AB0273AEC09EB0496F-R192-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R194-01","test":"TEST-80AB0273AEC09EB0496F-R194-01","status":"NotRun"},{"requirement":"REQ-80AB0273AEC09EB0496F-R197-01","test":"TEST-80AB0273AEC09EB0496F-R197-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun. Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun. Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun. Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun."}
---

# Third implementation handoff: a bounded, shared read pipeline

**Revision 059:** [Scoped design refinement](401-r059-adaptive-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 054:** [Scoped design refinement](368-r054-first-server-handoff.md); applies only to the named candidate profiles.

**Revision 053 candidate · F08/F17/F23/F56/F83.** Follow the [in-memory handoff](349-r051-first-implementation-handoff.md) and [durable handoff](355-r052-durable-implementation-handoff.md). This design specifies how a qualified read transaction would gain a separately opted-in adapter. It does not require a durable provider to exercise the in-memory case, nor expose SQL by default.

| Step | Existing planned source contract | Observable exit |
|---|---|---|
| 1. Admit adapter and parse | [Statement](../../crates/samueldb-query/src/statement.contract.md), [common frontend](../../crates/languages/samueldb-language-api/src/frontend.contract.md), [SQL0 profile](97-sql0-dialect-and-entry.md), [SDL0 grammar](106-sdl0-grammar-and-type-rules.md) | Require authorized transaction and requested dialect/profile before consuming scoped work. Consume entire single statement, reject unsupported suffix, preserve bounded source span. No DB lifecycle or storage action comes from parsing. |
| 2. Bind once at cut | [Logical plan](../../crates/samueldb-query/src/logical_plan.contract.md), [UIR](107-sdl-universal-ir-and-authority.md), [exact predicates](98-sql0-binding-and-exact-predicates.md) | Bind authoritative object/fields, exact types/comparators, predicate/effects and policy to one snapshot. Preserve frontend-origin error metadata separately. See existing failure and rights checks; identifier or typed-value decoding never creates new authority. |
| 3. Reference first | [Physical plan](../../crates/samueldb-query/src/physical_plan.contract.md), [filter](../../crates/samueldb-query/src/execution/filter.contract.md), [executor](../../crates/samueldb-query/src/execution/executor.contract.md) | Qualified reference scan, typed filtering, projection and complete bounded output. Test authorized candidates, null, typed error, canonical encoded values and cancellation before result. No index or statistics can replace data. |
| 4. Qualify parity separately | [SQL0 vectors](100-sql0-goldens-and-conformance.md), [rewrites and indexes](322-r048-query-index-contract.md) | Reference-equivalent types, rows, order, error phase and effects for the exact requested profile. Use only a profile-compatible alternate plan whose proof is current. |

## First qualification boundary

SQL0 is bounded read-only single-relation access. SDL0 has its own grammar and capability declarations; only operations admitted by both are compared across frontends. Compare normalized semantic output at the same authorized snapshot, not AST text or raw explain strings. Preserve dialect-specific distinctions and refuse unavailable operations without a language change. For bounded complete output reserve resources before publication. Provider failure, typed expression failure, lost authorization or cancellation before final release never returns an apparently successful partial result.

## Independent tests

A wide exact key and scaled decimal must compare identically when shared operations lower to the same UIR; an unqualified access path must not change null/filter outcomes. A valid SELECT followed by a disallowed second statement fails without partial effects. A stale prepared/catalog reference follows its separate [replan rules](317-r047-query-wire-evolution.md). Start with reference-only results, then compare matched parity evidence across any optimized path. Neither this gate nor SQL0 implies mutation, full SQL, external compatibility, or a production server.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L18: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | L16: First qualification boundary | Review section |
| Requirements | L22: literal candidate | Review context |
| Invariants | L18: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L18: literal candidate | Review context |
| Interfaces | L1: Third implementation handoff: a bounded, shared read pipeline | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: Third implementation handoff: a bounded, shared read pipeline | Review section |
| Concurrency | L18: literal candidate | Review context |
| Scalability | L18: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L18: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L22: literal candidate | Review context |
| Compatibility | L22: literal candidate | Review context |
| Observability | L22: literal candidate | Review context |
| Testing | L20: Independent tests | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L22: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–16, Third implementation handoff: a bounded, shared read pipeline; L10: &#124; Step &#124; Existing planned source contract &#124; Observable exit &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope: proposed G1-V typed native reference-only read qualification, no actual engine evidence. Legacy SQL0/SDL0 and non-reference providers remain separate. No new target, file, dependency, or default feature.

Controlling design references: [100-sql0-goldens-and-conformance.md](100-sql0-goldens-and-conformance.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md).

**REQ-80AB0273AEC09EB0496F-R164-01.** MUST qualify native reference-only scan/filter/projection independently of language adapters and optional index advisory. Pin the same authorized Relation, descriptor, exact comparator, snapshot and guard; if a proposed index is unqualified, continue only on the already-admitted reference route, never silently reuse a provider result or switch snapshot after a failure.

**TEST-80AB0273AEC09EB0496F-R164-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R164-01).** NotRun: Use test-double advisory with stale snapshot, revoked guard or absent completeness; reference-only output is unchanged and no index-open call occurs. Fail resource admission for the same scan: report refusal, not a different plan or a partial result.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Q0 design-verification sequence: prove public host → scoped Read → private bound adapter handoff with no raw token or artificial readiness; complete source exhaustion on the one qualified internal cursor; close scan child and keep the distinct output attempt registration; compare current parent/scope exactly at transfer; release residual charges once. For rejection, preserve preflight/refusal, page error/cancel, close/drain and final release as distinct events. A successful documentary fixture is not compiled evidence. Candidate metadata must identify all 15 Query module companions, plus previous base dependencies, and keep the other 37 Query source roles separate. Leave syntax adapters and physical index execution outside this qualifying corridor. Keep Q0 D4 conditional if generic bridge contract and owner feature association are not fully verified; do not use prior 193-path already-ready count as evidence for the new branch.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-80AB0273AEC09EB0496F-R165-01.** The Q0 handoff MUST compare exact production owner scopes, selected module/edge manifest and publication proof before recommending implementation readiness.

**TEST-80AB0273AEC09EB0496F-R165-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R165-01).** NotRun: same correct logical results but mocked carrier with no registered final gate, or omitted pipeline source; independently mark boundary and build plan incomplete.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 166 — Architecture and owner boundary reconciliation

Verification matrix is design versus runtime. D4 design must map trusted adapter registration, non-escape of underlying handle, proof provenance, same-authority finish, exact feature graph and compile-negative API boundary. D5 separately requires actual locked Cargo graph, Safe Rust, independent source/provider, runtime races, cancellation/resource and cleanup results. Matching offline shape is not D5 evidence.

Controlling design references: [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-80AB0273AEC09EB0496F-R166-01.** An implementation handoff MUST qualify each selected source, direct edge, role and refusal boundary independently; no blanket release or proof claim from document presence.

**TEST-80AB0273AEC09EB0496F-R166-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R166-01).** NotRun: Change only host port identity or omit one of the 15 planned modules; mark D4 mismatch independently even with matching projected rows. After any owner review, actual runtime evidence still remains NotRun.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Q0 design handoff decision: scoped local G1-V typed reference read only, modeled and reviewed as a design, no executable evidence. Final release uses the original instance-lifecycle serialization point, with Core owning local eligibility and one already-reserved attempt slot and Transaction owning source proof/one-shot submission. The memory guard protects physical backing and its counted children only. For this extension, Core and Transaction order outward parent/scope/final transfer in that one Core decision, not an additional independent Memory publication check. Endpoint shutdown or authorized local invalidation first fences new outward transfer at the same gate, then drains provider/accounting outside it; independently revocable providers are not admitted. Borrowed public ReadTxn cannot be consumed concurrently by an ordinary caller; owner-driven lifecycle, local invalidation and explicit cancellation can race the transfer without escaping the borrow.
Transaction privately validates exact same-attempt scoped frozen descriptor, source membership/order and Exhausted/Drained witnesses and owns the scoped prepaid envelope until entry. It supplies its move-only prepared input via the already bound trusted adapter, never arbitrary behavior as authority. Core compares parent identity/current local lifecycle/authorization revision, attempt state, source cut identity, scoped permit, deadline/cancel and charged recipient binding, consuming the same sole slot and moving the already prepared envelope with no fallible work or foreign callback. No compare to unrelated newer database head. Destination is the in-process original caller transfer owner; later receiver disposal is not failed release or new retry. If fence wins, withhold and detach one cleanup owner; close/refund happens outside guard; no move or new read. Complete authorized empty is valid; absent required witness or unresolved cleanup is not empty success. Compiled borrow checks, actual manifest and provider graph, runtime tests and release status remain D5/NotRun. Scope is not SQL0, SDL0, protected, index execution, or general concurrency/performance qualification.

Controlling design references: [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [snapshot.contract.md](../../crates/samueldb-storage-memory/src/snapshot.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-80AB0273AEC09EB0496F-R167-01.** The Q0 scope MUST qualify complete owner/graph design without conflating open-profile intent, physical read coverage, durable identity, or runtime results; any host unable to use one coherent local release and fence gate is unsupported before attempt admission.

**TEST-80AB0273AEC09EB0496F-R167-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R167-01).** NotRun: assert success for complete explicit empty old cut after unrelated new commit; reject same tuple with foreign charge, missing scan drain, local invalidation before transfer or an independently mutable backing provider. No nested owner callbacks or changed baseline scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

SQL0-Q0 candidate is limited to Rev167/168 narrow explicit projection, one preauthorized base relation, optional exact filter, no ORDER/LIMIT/star, single UTF-8 statement. Same original cut and qualified Q0 order/result/one-shot authoritative transfer. Unknown/malformed, recognized excluded, binding and execution errors are separate; original standalone legacy SQL0 fixtures remain unchanged. Exact build/source plan and owner-specific candidate tests are required independently; no production SQL compatibility. SDL parsed/lowered neutral unbound scopes remain separate pending verified local adapter/graph and exact cross-dialect evidence. Do not use a passing SQL0-Q0 design to qualify a frontend through analogy.
Exact SQL0-Q0 lowering table; apply after checked feature/authority, complete parser and subset eligibility, against the single pinned descriptor. Reuse original 97 lexer/parser/bounded identifier rules. Bind all field uses before any predicate simplification.

| Admitted construct | Exact Q0 input or refusal |
|---|---|
| One FROM unqualified identifier | Compare to single owner-authorized relation in implicit main; mismatch gets scoped refusal, no discovery. |
| Explicit SELECT named sequence | Ordered unique resolved FieldIDs, with authorized projection permission on each; exact primary-key ordering authorization independently. |
| Fields, numbered parameters | Field by original pinned descriptor and matching role; contiguous 1..N slots, no holes, extras, incompatible types or changed repeat values. Literal parsing bounds are resource bounds only. |
| Integer, Decimal, text, Bool | Original SQL0 lexical type; exact canonical typed constant, no float, implicit conversion, timezone or normalization. Rational and Bytes only through admitted typed fields or parameters. |
| NULL | Typed by comparator counterpart or bare Boolean UNKNOWN; two bare NULL operands in ordinary comparison fail unresolved. IS NULL / IS NOT NULL on a bare literal NULL map directly to TRUE/FALSE relayed as pure Boolean constants; preserve existing field diagnostics. |
| =, <>, <, <=, >, >= | Same admitted type; Boolean only =/<>; exact existing comparator; typed comparison containing NULL produces UNKNOWN; absent/invalid field never treated as NULL. |
| IS [NOT] NULL, NOT, AND, OR | Existing Q0 exact Boolean/null nodes and left-to-right three-valued guard behavior. Bind every named reference even in a branch that is not evaluated. |
| OPTIONAL semicolon plus EOF | Exactly one fully consumed statement. A second statement in this entry is SyntaxError, not legacy R05 promotion. |
| STAR, every ORDER BY, every LIMIT | UnsupportedSql if complete valid SQL0 shape; no no-op elision or virtual exhaustion, including ORDER BY PK ASC and LIMIT 0. |
| Outside grammar, effects and profiles | Declared syntax/unsupported refusal before Query, not another dialect/backend. |

The instance graph and feature choice, exact single-descriptor authority, full lowering table, frontend input/binding/output error requirements and independent synthetic oracle obligations close this narrow implementation design. Runtime fixtures, actual Cargo lock and compiled API evidence remain NotRun; no claim about broader SQL or SDL package.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [100-sql0-goldens-and-conformance.md](100-sql0-goldens-and-conformance.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-80AB0273AEC09EB0496F-R168-01.** The SQL0-Q0 handoff MUST bind exact lexical/scope/typed-plan and terminal result contracts independently of broader SQL0 or SDL0 conformance.

**TEST-80AB0273AEC09EB0496F-R168-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R168-01).** NotRun: render same catalog row under direct Q0 and explicit SQL0-Q0 projection, compare ordered fields, exact values, cut and transferred charges. A valid broader ORDER/LIMIT clause refuses before scan rather than changing request identity.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Local SDL-Q0 only: original 0.1 syntax FROM identifier [WHERE exact predicate] SELECT explicit ordered unique fields [semicolon] EOF. Quoted backtick names and doubled double-quoted strings follow edition 0.1; only ASCII folding of bare identifiers, not parameters. Wider legal ORDER BY and all LIMIT forms unavailable before scan; malformed incomplete clauses remain syntax errors; no fallback. Host phase admits original typed relation scope and work; frontend has no lookup, decoder or grants. Neutral request retains lossless role/tag/range and immutable bounded input. Query consumes exact authorized descriptor, binds all field uses including unexecuted guards, normalizes tagged INT/DEC/RAT through exact owners, maps identical case-sensitive named args in first byte occurrence order onto contiguous Q0 slots with original repeated values, and refuses missing, extra, duplicate or mistyped host args. Exact eligible comparison and Boolean predicates inherit Q0 three-valued short-circuit behavior and typed NULL; two untyped NULL equality operands refuse. Identical catalog cut, primary ordering, monotonic owner traversal, authentic exhaustion plus drain and charged complete transfer as original Q0; semantic not compiled evidence. No remote grant, provider activation, write/DDL/model or native code execution.

Controlling design references: [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [110-sdl-reference-cases.md](110-sdl-reference-cases.md).

**REQ-80AB0273AEC09EB0496F-R169-01.** SDL-Q0 MUST preserve exact grammar, named slot association, scoped typed read and owner-controlled complete transfer in the proposed local design.

**TEST-80AB0273AEC09EB0496F-R169-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R169-01).** NotRun: compare equivalent SDL and typed Q0 input on an already authorized old cut, Decimal/Rational/tagged NULL and case-differing repeated params; neither unsupported LIMIT nor stale read scope changes final eligibility.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

SQL-J1-local is an exact local reference design for existing INNER and LEFT two-source grammar using explicit AS aliases and qualified projection/predicates. Admit bare logical primary order only (left key then right key, typed comparator), no explicit ORDER BY or LIMIT even if valid broader SQL-J1. Distinct aliases bind to two already authorized same-parent descriptors (same object for a true self-join possible). Validate both roles, ordered key use, all projection and predicate references and comparator equality domains before any cursor even when first left row absent. No fallback due to absence/error. Right open under same captured member roots per accepted left row, exactly one at a time, retaining outer position and distinct attempt/role identity. Monotone checked completion state consumes matching right EOF + drain per left row, not a retained unbounded pile of witnesses. A reference right pass is required even after early matching rows; NULL typed equality is UNKNOWN and real NULL never proves absence. After complete right pass, synthesize right null extension only in LEFT with no ON-true row, even if WHERE rejects every ON match. No virtual EOF for budget or cap; full logical left exhaustion and drain plus all required right passes before one existing authorized Core transfer of the charged complete result. Empty-left completes with zero right passes but both roles bound. Revoked parent/lost receipt/foreign occurrence faults do not publish or reopen current data. No cross-store, remote or durable case, indexes/hash/pruning/sort/spill or modifying base single-role Q0. Separate D4 design qualification only; actual execution/compilation NotRun.

Controlling design references: [101-sqlj1-dialect-and-binding.md](101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](102-sqlj1-join-execution-and-order.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [104-sqlj1-goldens-and-qualification.md](104-sqlj1-goldens-and-qualification.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-80AB0273AEC09EB0496F-R170-01.** The scoped join handoff MUST require original same-parent authority and exact scan coverage without treating resource refusal, guessed resume or distinct EOF from a different role/outer row as successful completion.

**TEST-80AB0273AEC09EB0496F-R170-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R170-01).** NotRun: left passes right frame, inject foreign previous-outer right EOF or incomplete drain after real match, no result; control later head commits unrelated rows while original two-role result remains exact under one gate.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

G1-V-AGG0 is a typed local synthetic first aggregate, not original SQL grouping or rounded decimal features. One already authorized RelationID; CountRows counts every observed qualified row (not file/member/pin metadata); CountField counts non-Null slots from any admitted bound scalar type; SumInteger only declared Integer value, no Decimal/Rational merely because kernels exist. Reference visits native ascending typed primary keys once, no WHERE/filter even if public Q0 accepts one, grouping, windows, parallelism, spill, duplicate elimination or partial output. For every requested reducer, initialize counts zero, SUM state unseen. On each structurally and semantically qualified row validate authorized operand shape; missing or wrong declared type is error not Null. Exact checked COUNT increment and signed SUM addition, one seen flag; ignore explicit nullable Null, true zero counts as seen, and nonempty signed cancellation emits exact canonical zero. Empty/all-Null SUM gives typed Integer Null; empty COUNT=0. Work, retained accumulator capacity and the bounded one synthetic row (including its descriptors) are charged independently. No host-size semantic cap or fallback result on exceptional budget. Only full qualified exact exhaustion and explicit scan drain plus current scoped transfer release one row, never aggregate success from structural counts or failure. Duplicate reducers map separately to stable positional result slots. Actual builds/acceptance NotRun; no format, runtime graph, data or grouped/SQL-ready implication.

Controlling design references: [aggregation.contract.md](../../crates/samueldb-query/src/execution/aggregation.contract.md) · [222-p054-exact-sql-grouping.md](222-p054-exact-sql-grouping.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [86-g1v-exact-numeric-kernels.md](86-g1v-exact-numeric-kernels.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-80AB0273AEC09EB0496F-R171-01.** The local global aggregate MUST distinguish authorized proven empty, known all-Null, true exact zero and unsupported/faulted input at complete-result publication.

**TEST-80AB0273AEC09EB0496F-R171-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R171-01).** NotRun: compare no rows, two Nulls, wide positive and negative cancelling values, missing field and one-short private result grant. Positive cases return typed one-row exact counts/sums; failure cases release no rows or ordinary empty success.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 design handoff: first typed local group, one Integer key, round-trip exact null/absence semantics and one immutable Q0 parent. Group keys sorted ascending by signed arbitrary-width comparator, typed NULL last, no extra ORDER operation. The reference group table is one private sorted vector of (owned canonical key, reducer state) pairs under the grant; compare via fallible explicitly metered loop/binary search, not infallible comparator callbacks or serialization order. One distinct private state per logically equal key; preflight allocation capacity, checked index arithmetic and insertion movement work, key/backing and old/new accumulator peak before making the candidate reachable. Full copy/reallocation and retained/result coexistence must fit original authorization and budget, not only eventual size. Each visited source row advances exactly one qualified group, even with all measured fields Null. Process ascending authoritative source primary-key order for reproducible work/refusals; group table order denotes output only. No semantic group-count cap, silent truncation, eviction/spill or replay/substitute scan. Valid completed empty emits charged zero-row output with schema. Group result remains private until all EOF/drain and current exact owner checks, then one precharged Transfer through the inherited Core/Transaction final gate; group order/shape are Query semantics, not Resource receipt or new transaction authority. No extra source roles, default feature, SQL validation/grammar or compiled proof. For the first reference target, choose a fixed-per-attempt, already admitted measured owned backing for the group entry vector, not in-attempt dynamic table reallocation. Its positive or zero capacity C is chosen from the caller grant/qualified existing volatile backing before source scan, with no hardcoded group ceiling. Hold an owned Resource charge for the exact measured entry buffer and initialized prefix, storing entries only in the first g positions; if g=C and a new distinct group arrives, return ResourceExhausted before touching published state. A repeated key at full capacity may update under the separate checked arithmetic budget. No storage beyond C, no hidden growth; shifts use checked nonallocating owned entry moves in the existing backing. Wider key/accumulator limbs and result backing still use prior Resource-prepared and measured checked capabilities, and no release path allocates. Implementation that cannot supply a bounded measured existing volatile backing is not admitted; do not assume an ordinary growable allocator's requested capacity bounds the actual backing. This fixed reference choice takes precedence over general expandable-vector wording for this named cell.

Controlling design references: [222-p054-exact-sql-grouping.md](222-p054-exact-sql-grouping.md) · [aggregation.contract.md](../../crates/samueldb-query/src/execution/aggregation.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [memory_provider.contract.md](../../crates/samueldb-platform/src/memory_provider.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md).

**REQ-80AB0273AEC09EB0496F-R172-01.** GROUP0 MUST bound actual search, insertion movement and live copy peak in a private ordered table and release a whole qualified sorted group result only through original Q0 transfer.

**TEST-80AB0273AEC09EB0496F-R172-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R172-01).** NotRun: input order 3,-2,3,NULL; exercise separate budget failure on insertion shift, accumulator growth and final output after exact EOF. No results on any refusal; success outputs -2,3,NULL with exact counts and independently typed NULL sums.

**REQ-80AB0273AEC09EB0496F-R172-02.** The GROUP0 reference MUST allocate a fixed-per-attempt qualified table and refuse its next new group before overflow, without reserving an artificial semantic maximum or growing untracked backing.

**TEST-80AB0273AEC09EB0496F-R172-02 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R172-02).** NotRun: preadmit exactly two group-entry positions; sequence 2,-1,2 succeeds within table; sequence 2,-1,0 refuses without group output. A separately authorized three-entry grant accepts the same three keys.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

### Proposed typed local ordering implementation handoff (not activation)

Q0-ORDER1 selects one separate default-off local cell. Proposed feature label q0-order1 implies q0-reference but no other adapter; it must be individually admitted by the existing host. As in the prior aggregate cells, the additive Query module is a single existing sort.rs leaf. The closed **proposed** Query scope consists of the 15 Rev164 source roles and execution/sort.rs; no root restructuring, new crate or external dependency. The eight direct normal Q0 edges remain the only proposed edges: catalog, types, numeric, model, transaction, security, resource and error. The inherited transaction extension and existing host roles supply the original source and final authority. Tests remain in existing test scopes; no Query dependency on testkit, Core, an optimizer, an index, language, platform or storage implementation. Listed source positions are not actual selected compilation evidence.

| Stage | Semantic handoff and owner |
|---|---|
| 0 | Existing explicit host selection of qualified local G1-V and this optional cell; no combined selectors or silent fallback. |
| 1 | Query facade validates the typed request: original borrowed Read scope, one relation identity, existing optional predicate, ordered duplicate-free nonempty projection and exactly one explicitly bound nullable or nonnullable Integer order FieldId. Direction and Null placement are fixed ascending/last; no textual SQL/SDL. None of the supplied identifiers are authority. |
| 2 | Existing binding and policy barrier produce private qualified descriptor, same attempt and original scope including ranking disclosure. No scan before all checks and capacity admission. |
| 3 | Transaction consumes original typed scan through full EOF, confirms drain, never interprets order or result. Query stages accepted occurrences privately with ordinal equal to index. |
| 4 | Existing sort leaf implements Rev188 checked private permutation and materializes projection-only output; Resource owns backing/work obligations, Numeric owns exact Integer comparison. |
| 5 | Core checks original live Read, same attempt, current policy generation and exact paid result transfer. Query returns one complete ordered typed projection with the same field descriptor order as Q0. Empty output includes its qualified projection metadata, not a missing result. No public cursor, key, ordinal or permutation metadata. |

For this first candidate, tighten the earlier general staging language to **pre-admitted fixed-per-attempt backing**. Before scan, choose finite capacities for accepted occurrences and owned retained values plus separate output and index budgets using the existing qualified measured volatile backing and original grant. No arbitrary semantic row maximum. A full fixed stage refuses the next accepted occurrence before any unreachable allocation; filtered records do not consume stage slots. After complete original scan, compute N within admitted capacity and only use funded complete index backing, no speculative reallocating growth. Per-value exact backing must be available within original held obligations, including coexistence during final copies; if no qualified mechanism can supply measured capacity or exact value copy, block that cell. Do not assume requested vector capacity bounds actual storage. Do not refund unused/spent work or release actual still-live backing on refusal. This scoped tightening supersedes Rev187 growth language for this candidate only; generic Resource growth contracts remain unchanged.

Design checklist: exact inherited graph, bounded reference algorithm, authority, error boundary, resource custody, result shape and O-01–O-26 trace are specified. Remaining before any D4 credit: reconcile precise selected host/allocator backing capability against actual implementation path contracts and owner review of proposed feature scope; before D5: separately authorize source/build, compare actual selected source graph/feature closure, run the independent fixtures and observe all custody, policy and transfer assertions. No build or release authorization is inferred from this handoff.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [327-r048-workspace-activation-and-authority.md](327-r048-workspace-activation-and-authority.md).

**REQ-80AB0273AEC09EB0496F-R189-01.** The proposed ordered-cell implementation handoff MUST retain exact scope, original owner gate and fixed measured stage obligations, without treating design readiness as actual build evidence.

**TEST-80AB0273AEC09EB0496F-R189-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R189-01).** O-27: select finite admitted stage capacity two; a third accepted row refuses before adding an uncharged slot, whereas additional filtered rows do not use slots.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

### Measured logical backing for the proposed first ordered cell

Use the existing G1-V checked allocation contract, not a new allocator or dependency. Its guarantee is admitted **observable logical retained capacity**, not an exact physical RSS or allocator-internal peak cap. The original G1-V contract explicitly refuses a privately observed excess allocation before adoption, holding the original reservation through disposal. It does not guarantee recovery from fatal host allocation failure. Q0-ORDER1 inherits that distinction. No direct Query→Platform edge: the existing checked host identifies an eligible volatile allocation class, while Query owns its private collection backing under Resource tickets, and Types/Numeric own their normal exact value backing. Do not send an arbitrary allocator function or provider callback through Query; do not introduce a generic physical allocator into Resource.

For the first reference implementation, specify these backing objects:

| Object | Admission and measurement | Custody and disposal |
|---|---|---|
| Outer stage | Pre-hold finite slot capacity C from grant, supported nonzero-sized owner-local entry representation, checked returned capacity times representation size. Before scan, allocate once through existing fallible safe standard collection mechanism; only actual eligible measured capacity is adopted. Logical accepted-slot limit C remains the selected bound, even if extra capacity was privately observed and independently covered. | Query stage owns original ticket. Appending initializes only next eligible slot; no resizing, infallible allocating clone or implicit capacity growth. |
| Exact keys and projected values | Inline representation is in slot backing. Dynamic child payload logically counted independently, under existing Numeric/Types fallible owned-copy contract. Pre-held private child pool entitlement bounds cumulative child allocations; renew no grant and allocate only with exact checked source extent and individual ownership admission. Validate actual returned capacity before adoption. No double count of inline slot fields, no assumption that shallow element size includes child limbs or strings. | Each owned value and nested backing remains charged until confirmed disposal; a validated original source borrow alone is not an owned copy. |
| Permutation | After exact N accepted and full original source closure, N=0/1 needs no buffers. N>=2 require two independently charged measured index buffers within the originally reserved envelope; reserve before acquisition; verify actual capacities before adoption or writing identity indices. Use initialized safe entries only and no growth during passes. | Query sort owns original distinct buffers through role rotation; dispose both after final output materialization or refusal. |
| Final result | Separate original result entitlement pre-held. Construct checked fixed output row backing including descriptor metadata and owned projected values using bounded copies. All actually live staged and output children overlap during preparation; independently admit actual new backing within held envelope. No alias, infallible deep clone, wire serialization or reuse by same byte values. | One existing checked ChargedBuffer result envelope owns the exact complete output custody, including its existing child charges. Only Core may move it; recipient holds it until final disposal. |

Reservation arithmetic uses the actual defined host representation and checked layout/extent; pool balances constrain independent concurrent subtickets without double spending or duplicating parent reservation. Allocation capacity is observed from the actual private returned backing before any candidate is exposed or used. If actual measurable capacity exceeds the pre-held applicable bound, mark private excess, adopt neither buffer nor slot, decline the entire ordered attempt and dispose before refund, with no extra compensating allocation. If insufficient for required slots, refuse rather than silently reduce the candidate. Zero-sized and unsupported layouts must use the inherited checked error decision; this first sort uses a nonzero-sized index and entry representation. All exact values stay within their existing supported typed owner contracts. Distinguish unused reserved entitlement (return per Resource owner once no dependents remain) from spent work (not refundable) and unconfirmed backing (held). No arbitrary semantic maximum on row count or Integer digits.

This closes a design selection of the logical memory accounting mechanism, not actual host qualification. A future candidate still has to verify checked allocation/lifetime and every effective source unit against this contract. Measured capacity must never be advertised as a physical process memory guarantee. Stronger physical caps, allocator-internal overhead accounting or unsupported value representations are separate unselected scope.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) · [memory.contract.md](../../crates/samueldb-platform/src/memory.contract.md) · [memory_provider.contract.md](../../crates/samueldb-platform/src/memory_provider.contract.md) · [value.contract.md](../../crates/samueldb-types/src/value.contract.md) · [bigint.contract.md](../../crates/samueldb-numeric/src/bigint.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md).

**REQ-80AB0273AEC09EB0496F-R190-01.** The ordered-cell candidate MUST use the inherited measured logical allocation rule for exact private slot, child, permutation and output backing, without a new provider edge.

**TEST-80AB0273AEC09EB0496F-R190-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R190-01).** O-39: privately return actual observable capacity greater than pre-held bound; refuse adoption, observe excess separately and release original charge only after disposal.


## Revision 191 — Q0-ORDER1 consolidated design review and evidence crosswalk

### Consolidated Q0-ORDER1 candidate handoff and review disposition

The proposed typed local cell is now specified from Rev186 through Rev190. The authoritative narrowing clauses are Rev188 for permutation/materialization, Rev189 for the exact optional Query module set and fixed-per-attempt stage, and Rev190 for observable logical capacity and child backing. Earlier general growth or unqualified physical memory language does not control this cell. New code, actual Cargo configuration, build, deployment and use of real data remain unauthorized. Existing baseline Q0/SQL/SDL, GROUP0, J1, broader sort and protected execution contracts remain unchanged.

| Readiness dimension | Design disposition and scope |
|---|---|
| Ownership and interfaces | One typed request, one original host-checked Read, one immutable Relation, one numeric order field, original Q0 predicate/projection and one complete ordered projection; no public ABI, wire or extra entry point assigned. |
| Dependencies and exact paths | Sixteen proposed Query source roles; eight existing direct normal edges. Host forwards optional selection; no optimizer, index, spill, aggregation, language or new crate. All listed paths have a companion. |
| Invariants and algorithm | Exact Integer rank, typed NULL last, tie by original accepted encounter; preserve occurrence multiplicity, complete original source coverage, checked fixed two-buffer reference permutation and one projection-only output. |
| Scalability and resources | No logical row/digit ceiling; finite caller-authorized checked logical capacity and work; no unqualified grow/spill or physical RSS claim. Measured volatile backing and exact child custody use existing G1-V contract. |
| Security and privacy | Bound order/primary tie/filter/projection disclosure before scan; current scope at final gate. Hidden order metadata never enters public projection or default error report. |
| Failure, recovery and compatibility | No partial output, alternate cut, automatic retry or inferred empty result. Complete and drained original source plus one Core transfer; recipient custody distinct, cleanup independently tracked. No changed existing wire semantics. |
| Testing and traceability | All O-01–O-48 have owner-local requirement/test links in the following index. Documentary vector checks are not candidate execution. |
| Open decisions | Owner acceptance of the new optional typed ordering design and its scoped constraints. Actual selected host, implementation graph, allocation evidence and executed tests are subsequent qualification gates, not missing algorithm semantics. |

Design review candidate: **Ready for owner review** for this narrow selected profile only. It is not an approval for activation, not global D4 for each involved module, and not D5. The 16 source-companion selection includes existing roles already associated with earlier profiles; do not sum duplicate scope counts. Before implementation authorization, record explicit opt-in acceptance and reconcile any actual source/host discrepancy against this design; never widen the graph or use prior profile evidence as replacement. After implementation authorization, demonstrate same-tuple source selection, Safe Rust closure, measured logical backing, all reached phase assertions and actual acceptance runs; then review qualification independently.

### Exact previous owner-local requirement/test crosswalk

52 original requirement-to-test pairs map to 48 named cases; a case may verify several owners or contain separately specified controls. A trace link is documentary, not proof that the case passed.

| Cases | Owner contract | Requirement | Test | Status |
|---|---|---|---|---|
| O-31 | [Cargo.toml.contract.md](../../Cargo.toml.contract.md) | REQ-42F8BF40BA9BB76E4669-R189-01 | TEST-42F8BF40BA9BB76E4669-R189-01 | NotRun |
| O-37 | [crates/samueldb-core/src/capability.contract.md](../../crates/samueldb-core/src/capability.contract.md) | REQ-CB0189D547719E11BA3F-R189-01 | TEST-CB0189D547719E11BA3F-R189-01 | NotRun |
| O-14 | [crates/samueldb-core/src/database.contract.md](../../crates/samueldb-core/src/database.contract.md) | REQ-E3EEFE95A2B20E35B14C-R187-01 | TEST-E3EEFE95A2B20E35B14C-R187-01 | NotRun |
| O-47 | [crates/samueldb-numeric/src/bigint.contract.md](../../crates/samueldb-numeric/src/bigint.contract.md) | REQ-8CE9FB991CBA3EC811B6-R190-01 | TEST-8CE9FB991CBA3EC811B6-R190-01 | NotRun |
| O-12 | [crates/samueldb-numeric/src/comparison.contract.md](../../crates/samueldb-numeric/src/comparison.contract.md) | REQ-3FFD58631CAA36E68AD3-R187-01 | TEST-3FFD58631CAA36E68AD3-R187-01 | NotRun |
| O-40 | [crates/samueldb-platform/src/memory.contract.md](../../crates/samueldb-platform/src/memory.contract.md) | REQ-27B3D11B3D89C417DD7D-R190-01 | TEST-27B3D11B3D89C417DD7D-R190-01 | NotRun |
| O-41 | [crates/samueldb-platform/src/memory_provider.contract.md](../../crates/samueldb-platform/src/memory_provider.contract.md) | REQ-852B8B8BB45C19C1C55A-R190-01 | TEST-852B8B8BB45C19C1C55A-R190-01 | NotRun |
| O-28 | [crates/samueldb-query/Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) | REQ-CE03E74C2BBDFAD2BA00-R189-01 | TEST-CE03E74C2BBDFAD2BA00-R189-01 | NotRun |
| O-15 | [crates/samueldb-query/src/cancellation.contract.md](../../crates/samueldb-query/src/cancellation.contract.md) | REQ-2D875ADF7C50A4930385-R187-01 | TEST-2D875ADF7C50A4930385-R187-01 | NotRun |
| O-05 | [crates/samueldb-query/src/execution/executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) | REQ-D4BCB38F7E97111A9646-R186-01 | TEST-D4BCB38F7E97111A9646-R186-01 | NotRun |
| O-23 | [crates/samueldb-query/src/execution/executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) | REQ-D4BCB38F7E97111A9646-R188-01 | TEST-D4BCB38F7E97111A9646-R188-01 | NotRun |
| O-11 | [crates/samueldb-query/src/execution/filter.contract.md](../../crates/samueldb-query/src/execution/filter.contract.md) | REQ-9F39E25A5BCC94E9C08E-R187-01 | TEST-9F39E25A5BCC94E9C08E-R187-01 | NotRun |
| O-34 | [crates/samueldb-query/src/execution/mod.contract.md](../../crates/samueldb-query/src/execution/mod.contract.md) | REQ-8376544A4CF5AF4F07C7-R189-01 | TEST-8376544A4CF5AF4F07C7-R189-01 | NotRun |
| O-35 | [crates/samueldb-query/src/execution/pipeline.contract.md](../../crates/samueldb-query/src/execution/pipeline.contract.md) | REQ-6A18CB77574FBD397254-R189-01 | TEST-6A18CB77574FBD397254-R189-01 | NotRun |
| O-36 | [crates/samueldb-query/src/execution/policy_barrier.contract.md](../../crates/samueldb-query/src/execution/policy_barrier.contract.md) | REQ-072A5DC4B8A7992343B1-R189-01 | TEST-072A5DC4B8A7992343B1-R189-01 | NotRun |
| O-04 | [crates/samueldb-query/src/execution/sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) | REQ-2A2C6111AC6C8BA18E43-R186-01 | TEST-2A2C6111AC6C8BA18E43-R186-01 | NotRun |
| O-21, O-22 | [crates/samueldb-query/src/execution/sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) | REQ-2A2C6111AC6C8BA18E43-R188-01 | TEST-2A2C6111AC6C8BA18E43-R188-01 | NotRun |
| O-45 | [crates/samueldb-query/src/execution/sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) | REQ-2A2C6111AC6C8BA18E43-R190-01 | TEST-2A2C6111AC6C8BA18E43-R190-01 | NotRun |
| O-32 | [crates/samueldb-query/src/lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) | REQ-A4787F00AC58D11B42A5-R189-01 | TEST-A4787F00AC58D11B42A5-R189-01 | NotRun |
| O-02 | [crates/samueldb-query/src/logical_plan.contract.md](../../crates/samueldb-query/src/logical_plan.contract.md) | REQ-059AE7B9EEF16BB978DC-R186-01 | TEST-059AE7B9EEF16BB978DC-R186-01 | NotRun |
| O-26 | [crates/samueldb-query/src/optimizer/plan_selection.contract.md](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md) | REQ-44A0F18DBA9E3D80087F-R188-01 | TEST-44A0F18DBA9E3D80087F-R188-01 | NotRun |
| O-03 | [crates/samueldb-query/src/physical_plan.contract.md](../../crates/samueldb-query/src/physical_plan.contract.md) | REQ-F4A287E7343F356EB3D1-R186-01 | TEST-F4A287E7343F356EB3D1-R186-01 | NotRun |
| O-20, O-21 | [crates/samueldb-query/src/physical_plan.contract.md](../../crates/samueldb-query/src/physical_plan.contract.md) | REQ-F4A287E7343F356EB3D1-R188-01 | TEST-F4A287E7343F356EB3D1-R188-01 | NotRun |
| O-08 | [crates/samueldb-query/src/profile.contract.md](../../crates/samueldb-query/src/profile.contract.md) | REQ-F02D51EB99ED50E403C5-R187-01 | TEST-F02D51EB99ED50E403C5-R187-01 | NotRun |
| O-25 | [crates/samueldb-query/src/reproducibility.contract.md](../../crates/samueldb-query/src/reproducibility.contract.md) | REQ-1F11997DAB91E96C32A5-R188-01 | TEST-1F11997DAB91E96C32A5-R188-01 | NotRun |
| O-33 | [crates/samueldb-query/src/statement.contract.md](../../crates/samueldb-query/src/statement.contract.md) | REQ-A4FC8FC23346E5301D13-R189-01 | TEST-A4FC8FC23346E5301D13-R189-01 | NotRun |
| O-09 | [crates/samueldb-query/src/validation.contract.md](../../crates/samueldb-query/src/validation.contract.md) | REQ-6B13432A67F6987CB97B-R187-01 | TEST-6B13432A67F6987CB97B-R187-01 | NotRun |
| O-16 | [crates/samueldb-resource/src/accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md) | REQ-3545FEC3951FB5BF3060-R187-01 | TEST-3545FEC3951FB5BF3060-R187-01 | NotRun |
| O-22 | [crates/samueldb-resource/src/accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md) | REQ-3545FEC3951FB5BF3060-R188-01 | TEST-3545FEC3951FB5BF3060-R188-01 | NotRun |
| O-43 | [crates/samueldb-resource/src/accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md) | REQ-3545FEC3951FB5BF3060-R190-01 | TEST-3545FEC3951FB5BF3060-R190-01 | NotRun |
| O-42 | [crates/samueldb-resource/src/admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) | REQ-86737589B4151D055095-R190-01 | TEST-86737589B4151D055095-R190-01 | NotRun |
| O-06 | [crates/samueldb-resource/src/budget.contract.md](../../crates/samueldb-resource/src/budget.contract.md) | REQ-9D0EE3ACFA09BEEB51F4-R186-01 | TEST-9D0EE3ACFA09BEEB51F4-R186-01 | NotRun |
| O-24 | [crates/samueldb-resource/src/estimate.contract.md](../../crates/samueldb-resource/src/estimate.contract.md) | REQ-2724A97D9F5E04F7973D-R188-01 | TEST-2724A97D9F5E04F7973D-R188-01 | NotRun |
| O-17 | [crates/samueldb-resource/src/reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) | REQ-2A344871E370478616DB-R187-01 | TEST-2A344871E370478616DB-R187-01 | NotRun |
| O-27 | [crates/samueldb-resource/src/reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) | REQ-2A344871E370478616DB-R189-01 | TEST-2A344871E370478616DB-R189-01 | NotRun |
| O-44 | [crates/samueldb-resource/src/reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) | REQ-2A344871E370478616DB-R190-01 | TEST-2A344871E370478616DB-R190-01 | NotRun |
| O-48 | [crates/samueldb-resource/src/usage.contract.md](../../crates/samueldb-resource/src/usage.contract.md) | REQ-6E4688F39486ABD593A5-R190-01 | TEST-6E4688F39486ABD593A5-R190-01 | NotRun |
| O-10 | [crates/samueldb-security/src/authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) | REQ-66629A68F913EAA5B08A-R187-01 | TEST-66629A68F913EAA5B08A-R187-01 | NotRun |
| O-21, O-24 | [crates/samueldb-testkit/src/fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) | REQ-BDCD5B16E7EE9DB1F76F-R188-01 | TEST-BDCD5B16E7EE9DB1F76F-R188-01 | NotRun |
| O-13 | [crates/samueldb-transaction/src/transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) | REQ-A7849A04DE14814CBD84-R187-01 | TEST-A7849A04DE14814CBD84-R187-01 | NotRun |
| O-46 | [crates/samueldb-types/src/value.contract.md](../../crates/samueldb-types/src/value.contract.md) | REQ-DB17C371201E099CD593-R190-01 | TEST-DB17C371201E099CD593-R190-01 | NotRun |
| O-01 | [docs/implementation/07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) | REQ-569789AECF26140AACA4-R186-01 | TEST-569789AECF26140AACA4-R186-01 | NotRun |
| O-20, O-25 | [docs/implementation/07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) | REQ-569789AECF26140AACA4-R188-01 | TEST-569789AECF26140AACA4-R188-01 | NotRun |
| O-38 | [docs/implementation/327-r048-workspace-activation-and-authority.md](327-r048-workspace-activation-and-authority.md) | REQ-E4857FAFFDA57EF946FF-R189-01 | TEST-E4857FAFFDA57EF946FF-R189-01 | NotRun |
| O-27 | [docs/implementation/361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) | REQ-80AB0273AEC09EB0496F-R189-01 | TEST-80AB0273AEC09EB0496F-R189-01 | NotRun |
| O-39 | [docs/implementation/361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) | REQ-80AB0273AEC09EB0496F-R190-01 | TEST-80AB0273AEC09EB0496F-R190-01 | NotRun |
| O-07 | [docs/implementation/99-sql0-reference-plan-and-results.md](99-sql0-reference-plan-and-results.md) | REQ-26F1BB529C28B10A65CA-R186-01 | TEST-26F1BB529C28B10A65CA-R186-01 | NotRun |
| O-29 | [examples/embedded/Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) | REQ-CF305B28221F4C82F4EE-R189-01 | TEST-CF305B28221F4C82F4EE-R189-01 | NotRun |
| O-30 | [examples/embedded/src/main.contract.md](../../examples/embedded/src/main.contract.md) | REQ-0D78C1C262BB59D75B1A-R189-01 | TEST-0D78C1C262BB59D75B1A-R189-01 | NotRun |
| O-19 | [tests/integration/composition_profiles.contract.md](../../tests/integration/composition_profiles.contract.md) | REQ-843D2A9C5E45664DECF3-R187-01 | TEST-843D2A9C5E45664DECF3-R187-01 | NotRun |
| O-18 | [tests/integration/resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md) | REQ-3B65660F5513822EBDB6-R187-01 | TEST-3B65660F5513822EBDB6-R187-01 | NotRun |
| O-39, O-40, O-41, O-42, O-43, O-44, O-45, O-46, O-47, O-48 | [tests/integration/resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md) | REQ-3B65660F5513822EBDB6-R190-01 | TEST-3B65660F5513822EBDB6-R190-01 | NotRun |

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [BUILD.md](../ci-cd/BUILD.md) · [composition_profiles.contract.md](../../tests/integration/composition_profiles.contract.md).

**REQ-80AB0273AEC09EB0496F-R191-01.** The scoped candidate review MUST preserve the actual requirement and test identities, distinguish owner approval from execution and runtime qualification, and avoid counting a shared module twice.

**TEST-80AB0273AEC09EB0496F-R191-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R191-01).** Review control O-49: remove O-24 or substitute stale pre-Rev191 memory scope; refuse readiness review until exact controlling obligations are restored.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

Owner decision: on 2026-12-22 at 11:44 Harare time Samuel approved the Rev192 Q0-ORDER1 design scope only. Adopt the specified separate default-off, typed local cell: one Integer key ascending, NULL last, stable ties, original immutable Read, fixed grant-bounded measured logical memory and no changes to current query profiles. Rev188 algorithm, Rev189 exact selected Query module paths, Rev191 logical resource contract and Rev192 O-01–52 crosswalk control. The approved narrow design is implementation-ready (D4 scoped): all applicable semantic choices, interfaces, owner boundaries and acceptance cases specified. This is not broad sort/Query readiness, an assertion of actual selected compilation or runtime conformance, or authorization to create sources, install dependencies, compile, merge or use actual data. Retain actual host/backing and unit selection as mandatory verification before execution; failure must return to this contract, not invent an alternative. No new D5 or production evidence.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [327-r048-workspace-activation-and-authority.md](327-r048-workspace-activation-and-authority.md).

**REQ-80AB0273AEC09EB0496F-R192-01.** The implementation handoff MUST distinguish the approved scoped design from an actual qualification or execution authorization.

**TEST-80AB0273AEC09EB0496F-R192-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R192-01).** O-53: approved design and all document trace checks supplied, but no coded host, allocation or build evidence. Record scoped D4 only; actual conformance NotRun and execution not authorized.


## Revision 194 — Scoped design closure

The proposed narrow SDL-K1-local cell follows exact Doc138 scope and role graph. It uses the existing trusted Core/Transaction owner extension via k1-read-extension, private point attempt, one exact native Get against already authorized KV binding and independent PointResolved+PointChildDrained proof, then the original owner release. No Query attempt/scan/release/receipt or intermediate public Get. Distinct from SDL-Q0 and document path. Two distinct newly eligible companions upon closure and explicit design approval are parser/key_lookup.rs and surface/lookup.rs. All actual verification remains NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [138-sdl-k1-exact-key-value-lookup.md](138-sdl-k1-exact-key-value-lookup.md) · [140-sdl-document-kv-fixtures-and-paths.md](140-sdl-document-kv-fixtures-and-paths.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md).

**REQ-80AB0273AEC09EB0496F-R194-01.** The handoff MUST record exact K1 role graph, binding and owner point-release closure independently of broader Query/SDL maturity.

**TEST-80AB0273AEC09EB0496F-R194-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R194-01).** One valid point scope and one stale-binding/wrong-kind fixture: only valid dispatches native point; none invokes scan. Missing point proof or final owner fence blocks qualification even when fixture value agrees.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

QUERY-DIST1-fragment-merge-fixture: Record QUERY-DIST1-fragment-merge-fixture as an independent private fixture cell returning exact local computation/custody artifact, with governing owner specification and exact original dependency graph. This does not complete or change any prior G1-V/Q0, archive, protected, distributed or federated runtime cell.

QUERY-FED1-observation-fixture: Record QUERY-FED1-observation-fixture as an independent private fixture cell returning exact local computation/custody artifact, with governing owner specification and exact original dependency graph. This does not complete or change any prior G1-V/Q0, archive, protected, distributed or federated runtime cell.

QUERY-T1-base-fixture: Record QUERY-T1-base-fixture as an independent private fixture cell returning exact local computation/custody artifact, with governing owner specification and exact original dependency graph. This does not complete or change any prior G1-V/Q0, archive, protected, distributed or federated runtime cell.

QUERY-SPILL0-volatile-run-fixture: Record QUERY-SPILL0-volatile-run-fixture as an independent private fixture cell returning exact local computation/custody artifact, with governing owner specification and exact original dependency graph. This does not complete or change any prior G1-V/Q0, archive, protected, distributed or federated runtime cell.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [42-elastic-sharding-and-distributed-query.md](42-elastic-sharding-and-distributed-query.md) · [distributed.contract.md](../../crates/samueldb-query/src/execution/distributed.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [query.contract.md](../../crates/samueldb-distributed/src/query.contract.md) · [358-r053-model-depth-contract.md](358-r053-model-depth-contract.md) · [382-r057-cross-shard-transaction-contract.md](382-r057-cross-shard-transaction-contract.md) · [247-p087-federated-predicate-pushdown.md](247-p087-federated-predicate-pushdown.md) · [federation.contract.md](../../crates/samueldb-query/src/federation.contract.md) · [foreign_source.contract.md](../../crates/samueldb-client/src/foreign_source.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](310-client-stream-and-telemetry-reconciliation.md) · [117-sdl-t1-authorized-snapshot-binding.md](117-sdl-t1-authorized-snapshot-binding.md) · [historical.contract.md](../../crates/samueldb-query/src/execution/historical.contract.md) · [116-sdl-t1-historical-query-profile.md](116-sdl-t1-historical-query-profile.md) · [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [point_in_time.contract.md](../../crates/samueldb-backup/src/point_in_time.contract.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [spill.contract.md](../../crates/samueldb-query/src/execution/spill.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md).

**REQ-80AB0273AEC09EB0496F-R197-01.** Handoff MUST distinguish this exact QUERY-DIST1-fragment-merge-fixture positive algorithm from broader live provider/authorization and runtime evidence. Handoff MUST distinguish this exact QUERY-FED1-observation-fixture positive algorithm from broader live provider/authorization and runtime evidence. Handoff MUST distinguish this exact QUERY-T1-base-fixture positive algorithm from broader live provider/authorization and runtime evidence. Handoff MUST distinguish this exact QUERY-SPILL0-volatile-run-fixture positive algorithm from broader live provider/authorization and runtime evidence.

**TEST-80AB0273AEC09EB0496F-R197-01 (NotRun; verifies REQ-80AB0273AEC09EB0496F-R197-01).** Compare selected library scope and governing example to requested private fixture operation; if requester swaps in live source or missing required proof, do not claim same result qualification. NotRun. Compare selected library scope and governing example to requested private fixture operation; if requester swaps in live source or missing required proof, do not claim same result qualification. NotRun. Compare selected library scope and governing example to requested private fixture operation; if requester swaps in live source or missing required proof, do not claim same result qualification. NotRun. Compare selected library scope and governing example to requested private fixture operation; if requester swaps in live source or missing required proof, do not claim same result qualification. NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun. Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun. Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun. Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
