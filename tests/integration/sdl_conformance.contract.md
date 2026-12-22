---
document_id: "SDB-DOC-8D0D085EE09A5F675161"
title: "Contract: tests/integration/sdl_conformance.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 169
status: "draft"
implementation_status: "not-started"
component: "tests/integration/sdl_conformance.rs"
contract_level: 5
design_path: "tests/integration/sdl_conformance.contract.md"
implementation_path: "tests/integration/sdl_conformance.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8D0D085EE09A5F675161-A710393741","REQ-8D0D085EE09A5F675161-R153-01","REQ-8D0D085EE09A5F675161-R153-02","REQ-8D0D085EE09A5F675161-R169-01"]
test_ids: ["TEST-8D0D085EE09A5F675161-554CA2A2D8","TEST-8D0D085EE09A5F675161-35DECB6ADF","TEST-8D0D085EE09A5F675161-B2BBFF997C","TEST-8D0D085EE09A5F675161-R153-01","TEST-8D0D085EE09A5F675161-R153-02","TEST-8D0D085EE09A5F675161-R169-01"]
referenced_requirement_ids: []
prior_document_sha256: "783c7c7f5ff388a3617a9e2258d92fa24468bf565371fda65b8e6a49028da374"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b9b2f6f68ff502d122c97acf461868c6ed7f0668dd3122f870d971ee6ea3ab29"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8D0D085EE09A5F675161-A710393741","TEST-8D0D085EE09A5F675161-554CA2A2D8"],"dependency":["TEST-8D0D085EE09A5F675161-B2BBFF997C"],"verification":["TEST-8D0D085EE09A5F675161-B2BBFF997C"]}}
paired_requirement_tests: [{"requirement":"REQ-8D0D085EE09A5F675161-R153-01","test":"TEST-8D0D085EE09A5F675161-R153-01","status":"NotRun"},{"requirement":"REQ-8D0D085EE09A5F675161-R153-02","test":"TEST-8D0D085EE09A5F675161-R153-02","status":"NotRun"},{"requirement":"REQ-8D0D085EE09A5F675161-R169-01","test":"TEST-8D0D085EE09A5F675161-R169-01","status":"NotRun"}]
---

# Contract: tests/integration/sdl_conformance.rs

**SDL-TENSOR1 seam:** Verify dense slice shape, required coverage, exact fold ordering and empty-result semantics. Exclude sparse and accelerator capability claims. [Qualification](../../docs/implementation/152-sdl-tensor1-fixtures-and-paths.md).

**SDL-SP1 seam:** Run SDL-SP1 exact boundary, axis identity, authorization and coverage refusal cases separately from future CRS/geography support. [Qualification](../../docs/implementation/148-sdl-sp1-fixtures-and-paths.md).

**SDL-TS1 seam:** Test negative tick origins, clipped range endpoints, NULL vs exact zero and empty buckets separately; live streaming windowing is not assumed. [Qualification](../../docs/implementation/144-sdl-ts1-fixtures-and-paths.md).

**Revision 030 model seam:** Exercise declared path shape, nullable ancestors, missing array entries, and Unicode/Bytes KV identity with no coercion. [Acceptance](../../docs/implementation/140-sdl-document-kv-fixtures-and-paths.md).

**SDL-V1 seam:** SDL-V1 fixtures verify filtered cardinality, exact wide integers, rational scoring, stable tie keys and explicit refusal of unsupported approximation. [Vector qualification](../../docs/implementation/135-sdl-v1-fixtures-and-paths.md).

**STREAM2 seam:** Test omission of unqualified durable resume and verify redelivery semantics when sealed history and progress store are both qualified. [Restart evidence](../../docs/implementation/130-stream2-retention-and-recovery.md).

**SDL-STREAM1 seam:** Check exact transition classifications, zero-credit pause, explicit retention gaps and same-process redelivery; do not imply snapshot bootstrap or process-restart resume. [Profile contract](../../docs/implementation/127-sdl-stream1-fixtures-and-paths.md).

**SDL-G1 seam:** Exercise directed direction, parallel edges, one loop, Missing vs Null and hidden endpoint suppression while preserving the original SDL-0/SQL compatibility results. [Graph scope contract](../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**SDL-T1 seam:** Test BASE, COMMIT and TERMINAL against pinned archive, distinguish same data from different receipt coverage, and prove current revocation invalidates pending results. [Historical binding](../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md).

**SDL-W1 seam:** W1 test fixtures check aliased/base row versions, exact guarded changes, no partial publication and no new attempt on lost response. The default SDL-0 and SQL modes remain read-only. [Write design](../../docs/implementation/115-sdl-w1-acceptance-and-paths.md).

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: testkit. [Parent contract](../../docs/implementation/109-sdl-evolution-and-conformance.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Cross-frontend conformance.

## Behavior and authority
Verify exact typed output and supported SQL/SDL parity, independent expected refuse cases, read snapshot scope and no side effects.

## Acceptance
SQL works with SDL disabled; SDL disabled/unknown edition is explicit; no implicit missing/NULL coercion.

## Independent integration oracles (R082)

Compile the same admitted typed statement under fixed grammar/profile, adding only grammar-allowed comments and spacing. Compare inert typed semantics rather than source spans. Unsupported syntax or wrong profile must reject without trying SQL; a successfully parsed statement alone cannot cause execution.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Run one approved SDL parse/bind vector under exact admitted edition, then same text plus unknown declared profile capability. Reject negotiation without passing execution or triggering fallback. A separate syntax-only run checks normalized AST and no side effects; conformance result names phase and exact registry identity.

## Paired interface R093 · V04

[Integration rule V04](../../docs/implementation/424-r093-complete-cross-module-handoff.md#v04) · [Counterpart](../../fuzz/fuzz_targets/query_parse.contract.md).

V04 language half paired with fuzz/query_parse: reproduce SDL-0 S05 exact named parameter $k of type Integer 9007199254740993 and expect one exact ID under admitted execution; separate AST acceptance check. Missing k or extra args refuses before source traversal; append a second unsupported statement and reject whole syntax input rather than execute valid prefix. First embedded typed profile alone does not imply SDL-0.

## Implementation acceptance R094-TESTS-21

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A21 condition: approved SDL-0 named parameter $k uses exact Integer 9007199254740993 in complete fixture. Interrupt after inert parse then supply wrong Type Text with same displayed digits. Binder refuses before scan; discard typed plan buffers only, and valid control emits exactly wide integer. Emit canonical typed value, language/profile and typed status separately, never an implicit SQL conversion.

## End-to-end schedule R098-V05-3

[Implementation schedule V05](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v05) · [Step 1](../../fuzz/fuzz_targets/query_parse.contract.md#end-to-end-schedule-r098-v05-1) · [Step 2](../../tests/integration/typed_language_effects.contract.md#end-to-end-schedule-r098-v05-2). Documentary acceptance only; not executed.

V05 independent observable: valid Integer branch returns exact one typed ID 9007199254740993, string-valued branch has no typed rows, and extra statement returns no successful result regardless of prefix AST quality. Compare parser consumed EOF, binder mismatch and evaluator dispatch by matched case, then verify no residual stage charge. First-build embedded admission cannot alone qualify this SDL path.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R098-V05-3 sign-off keys the exact SDL-0 registry, executor target and S05 literal/reference trace. Independent Integer parameter control returns exact wide ID 9007199254740993; Text spelling-equivalent parameter or unsupported trailing statement cannot execute a permitted prefix. Missing full-EOF, binder or dispatch observation yields Incomplete rather than syntax alone counting as scoped acceptance.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require the declared edition through languages/samueldb-sdl/src/parser/statement.rs and languages/samueldb-sdl/src/lowering.rs plus separately admitted query owner before end-to-end binding. Freeze known S01/S05 and invalid extra-statement fixtures independently, then compare AST, typed bind and actual dispatch. Language readiness consumes exact profile results, not G1-V success; absent end-to-end adapter or whole-input observer blocks advertised conformance.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R098-V05-3: exact typed Integer k must return 9007199254740993 while Text with same spelling refuses and unsupported trailing statement cannot execute valid prefix. Reached value collapse or unauthorized dispatch is Fail; unobserved EOF, binder or dispatch gate is Incomplete. Preserve fixed fixture/edition and separately release immutable AST buffers, rerun same registered SDL-0 target without choosing SQL fallback.

## Master clause reconciliation R119 M40-004

[Pinned master clause M40-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2805-L2805) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m40-004). Reviewed-partial; design only, runtime NotRun.

Numerical coverage through the qualified SDL-0 frontend must include exact wide Integer 9007199254740993 and its predecessor 9007199254740992 in one typed ordered fixture. An independent integer comparison and S05 bound-parameter lookup select only the wider ID and preserve its typed value through egress. Include wrong typed Text argument as a separate bind refusal; typed conformance does not qualify unsupported wide numeric carriers.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit SDL-0 edition evidence; base G1-V uses typed embedded API and must not activate language parser or fallback. Demonstrate grammar, typed parameter binding, no valid-prefix effects on unsupported input and complete authorized result under separately admitted SDL. Without actual dispatch/whole-input observation withhold conformance; no SQL, writes or other SDL editions implied.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Collect parser evidence from languages/samueldb-sdl/src/parser/statement.rs and profile-qualified typed lowering via languages/samueldb-sdl/src/lowering.rs before observing the authorized executor. Independent expected rows and grammar fixtures cannot grant dispatch, ignore trailing tokens or activate a fallback edition. Missing EOF, bound type or invocation evidence leaves Incomplete; unavailable named profile refuses before scan.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK21 separate language packet: published SDL-0 S05 with typed parameter Integer 9007199254740993 returns exact one ID; same display Text and valid-prefix-plus-unsupported-trailing statement refuse before scan. Record exact consumed EOF, registry/feature tuple, binder and execution observations. Do not infer from passing typed embedded G1-V or falling through SQL; no adapter conformance when dispatch witness is missing. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-011

**Rational denominator other prime.**

- **Input and exact expected result:** Later admitted SDL-0 exact typed parameter Rational 1/(7·2^64) in separately selected conversion/negative fixture: normalized denominator contains 7, so qualified exact finite Decimal conversion, if separately exposed, yields NonTerminating at sufficient work. SDL-0 itself only compares same-domain typed parameter where admitted and does not imply conversion syntax; independent expected matching row carries exact rational.
- **Scope, failure and reviewer evidence:** If host conversion feature absent, report Unsupported independently of query; do not silently coerce in binder. Retain parameter/source type and work comparator proof and distinguish over-budget from proven nontermination. No workflow or language execution claimed. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L25: Scope | Review section |
| Ownership | L28: Behavior and authority | Review section |
| Does not own | L28: Behavior and authority | Review section |
| Requirements | L28: Behavior and authority | Review section |
| Invariants | L54: literal candidate | Review context |
| Dependencies | L68: Build prerequisites and handoff R111 | Review section |
| Data model | L29: literal candidate | Review context |
| Interfaces | L38: Implementation handoff R087 | Review section |
| Behaviour | L28: Behavior and authority | Review section |
| Integration | L1: Contract: tests/integration/sdl_conformance.rs | Review section |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L113: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L113: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L74: Failure decisions R116 | Review section |
| Recovery | L74: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L86: Release qualification relevance R122 | Review section |
| Observability | L62: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Contract: tests/integration/sdl_conformance.rs | Review section |
| Acceptance criteria | L31: Acceptance | Review section |
| Traceability | L13: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8D0D085EE09A5F675161-A710393741 | 28 | requirement_group |
| TEST-8D0D085EE09A5F675161-554CA2A2D8 | 31 | evidence_group |
| TEST-8D0D085EE09A5F675161-35DECB6ADF | 62 | evidence_group |
| TEST-8D0D085EE09A5F675161-B2BBFF997C | 98 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L39–44, Implementation handoff R087; L43: Run one approved SDL parse/bind vector under exact admitted edition, then same text plus unknown declared profile capability. Reject negotiation without passing execution or triggering fallback. A separate syntax-only run checks normalized AST and no side effects; conformance result names phase and exact registry identity. | Review applicability and completeness |
| Required behaviour | L29–31, Behavior and authority; L30: Verify exact typed output and supported SQL/SDL parity, independent expected refuse cases, read snapshot scope and no side effects.; existing IDs REQ-8D0D085EE09A5F675161-A710393741, TEST-8D0D085EE09A5F675161-554CA2A2D8 | Review applicability and completeness |
| Ownership/dependency | L93–98, Dependency and authority boundary R130; L97: Collect parser evidence from languages/samueldb-sdl/src/parser/statement.rs and profile-qualified typed lowering via languages/samueldb-sdl/src/lowering.rs before observing the authorized executor. Independent expected rows and grammar fixtures cannot grant dispatch, ignore trailing tokens or activate a fallback edition. Missing EOF, bound type or invocation evidence leaves Incomplete; unavailable named profile refuses before scan.; existing IDs TEST-8D0D085EE09A5F675161-B2BBFF997C | Review applicability and completeness |
| Failure/recovery | L75–80, Failure decisions R116; L79: R098-V05-3: exact typed Integer k must return 9007199254740993 while Text with same spelling refuses and unsupported trailing statement cannot execute valid prefix. Reached value collapse or unauthorized dispatch is Fail; unobserved EOF, binder or dispatch gate is Incomplete. Preserve fixed fixture/edition and separately release immutable AST buffers, rerun same registered SDL-0 target without choosing SQL fallback. | Review applicability and completeness |
| Acceptance evidence | L99–104, Implementation evidence packet R131; L103: VPK21 separate language packet: published SDL-0 S05 with typed parameter Integer 9007199254740993 returns exact one ID; same display Text and valid-prefix-plus-unsupported-trailing statement refuse before scan. Record exact consumed EOF, registry/feature tuple, binder and execution observations. Do not infer from passing typed embedded G1-V or falling through SQL; no adapter conformance when dispatch witness is missing. NotRun.; existing IDs TEST-8D0D085EE09A5F675161-B2BBFF997C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8D0D085EE09A5F675161-A710393741, TEST-8D0D085EE09A5F675161-554CA2A2D8 and existing verification identifiers TEST-8D0D085EE09A5F675161-B2BBFF997C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Testkit selects declared SDL edition and exact supported target, separates lexical/lowering, binder and execution evidence with independent expected typed result. If SQL comparison requested, use equivalent independently qualified SQL profile, not fallback.

Controlling and related design paths: [109-sdl-evolution-and-conformance.md](../../docs/implementation/109-sdl-evolution-and-conformance.md) · [105-sdl-foundation-and-workspace.md](../../docs/implementation/105-sdl-foundation-and-workspace.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

### Normative behaviour and paired acceptance

**REQ-8D0D085EE09A5F675161-R153-01.** MUST require complete SDL parse and exact typed parameter binding under selected profile before execution; a valid prefix or same-rendered incompatible value must not authorize dispatch. Passing G1-V typed API alone does not qualify SDL.

**TEST-8D0D085EE09A5F675161-R153-01 (NotRun; verifies REQ-8D0D085EE09A5F675161-R153-01).** Use frozen SDL-0 S05 with Integer parameter 9007199254740993, independent expected single exact ID. Change parameter to same-display Text or append unsupported trailing statement; explicit type/grammar refusal before scan. Record whole-input consumption, binder/scan counters separately.

**REQ-8D0D085EE09A5F675161-R153-02.** MUST compare equivalent typed result and refusal semantics only on explicitly admitted SQL/SDL overlap at same pinned scope; if one frontend is unsupported, keep Unsupported, do not borrow the other frontend execution or claim parity.

**TEST-8D0D085EE09A5F675161-R153-02 (NotRun; verifies REQ-8D0D085EE09A5F675161-R153-02).** At fixed descriptor/current grant, run qualified equivalent exact typed projection through selected SDL and separately selected SQL adapters; compare exact domain, row identities and ordered/declared multiplicity. Disable SDL capability and rerun SDL request: no SQL fallback and no dispatch.

### Applicability and remaining decisions

No parser implementation, runtime execution authority or wider parity claim; optional profile remains independently gated.

**Open before D4:** Actual registered editions, selected grammar digests and executor conformance evidence NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Prospective separately opted-in SDL-Q0 only over the existing qualified volatile Q0 borrowed Read. Preserve older SDL-0, SQL0-Q0, native Q0 and all published vectors, authority, graphs and byte formats; no implementation or runtime evidence. An existing target may exercise SDL-Q0 only if separately selected for the exact approved host graph; this companion neither activates sdl_conformance target nor combines SDL and SQL frontends. Independently assert UTF-8 spans, AST, first lexical use named slots, pinned authorized descriptor, exact projected rows, and observed Q0 final transfer. When logically overlapping, compare independently derived typed results across separately invoked candidate cells, not common parser output or same test artifact as sole oracle. Missing sanctioned observation remains NotRun/Blocked.

Controlling design references: [110-sdl-reference-cases.md](../../docs/implementation/110-sdl-reference-cases.md) · [106-sdl0-grammar-and-type-rules.md](../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [100-sql0-goldens-and-conformance.md](../../docs/implementation/100-sql0-goldens-and-conformance.md) · [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [main.contract.md](../../examples/embedded/src/main.contract.md).

**REQ-8D0D085EE09A5F675161-R169-01.** MUST separate legacy/native/SQL/SDL candidate acceptance and preserve exact AST/phase plus final scoped output evidence.

**TEST-8D0D085EE09A5F675161-R169-01 (NotRun; verifies REQ-8D0D085EE09A5F675161-R169-01).** Proposed NotRun: reverse supplied name order with $Key and $key and repeat $Key; actual mapping [1,2,1] and typed result pass independently from SQL positional practice. An otherwise valid parse with unsupported ORDER or missing authorized drain cannot produce output.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
