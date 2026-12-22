---
document_id: "SDB-DOC-009703E17DCC229178CE"
title: "G1-V acceptance vectors and implementation order"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 158
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/88-g1v-acceptance-and-release-order"
contract_level: 3
design_path: "docs/implementation/88-g1v-acceptance-and-release-order.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-009703E17DCC229178CE-R148-01","REQ-009703E17DCC229178CE-R148-02","REQ-009703E17DCC229178CE-R155-01","REQ-009703E17DCC229178CE-R155-02","REQ-009703E17DCC229178CE-R155-03","REQ-009703E17DCC229178CE-R158-01"]
test_ids: ["TEST-009703E17DCC229178CE-R148-01","TEST-009703E17DCC229178CE-R148-02","TEST-009703E17DCC229178CE-R155-01","TEST-009703E17DCC229178CE-R155-02","TEST-009703E17DCC229178CE-R155-03","TEST-009703E17DCC229178CE-R158-01"]
referenced_requirement_ids: []
prior_document_sha256: "c004ed0726538eb042568a7d58df55ef0276737f69e43d649d44ac20a724e840"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "62c477f0e95e1ddcdc301aa98409f1b32fff121b3b48cc6225a827f8c20ad018"
paired_requirement_tests: [{"requirement":"REQ-009703E17DCC229178CE-R148-01","test":"TEST-009703E17DCC229178CE-R148-01","status":"NotRun"},{"requirement":"REQ-009703E17DCC229178CE-R148-02","test":"TEST-009703E17DCC229178CE-R148-02","status":"NotRun"},{"requirement":"REQ-009703E17DCC229178CE-R155-01","test":"TEST-009703E17DCC229178CE-R155-01","status":"NotRun"},{"requirement":"REQ-009703E17DCC229178CE-R155-02","test":"TEST-009703E17DCC229178CE-R155-02","status":"NotRun"},{"requirement":"REQ-009703E17DCC229178CE-R155-03","test":"TEST-009703E17DCC229178CE-R155-03","status":"NotRun"},{"requirement":"REQ-009703E17DCC229178CE-R158-01","test":"TEST-009703E17DCC229178CE-R158-01","status":"NotRun"}]
---

# G1-V acceptance vectors and implementation order

**Revision 085:** [Handoff evidence](416-r085-first-implementation-handoff.md#evidence-format) sets expectations for fixture controls and profile-specific build results.

**Revision 060:** [Pinned file boundaries](349-r051-first-implementation-handoff.md) and the exact lifecycle/commit fixture companions now specify allowed pre/post publication outcomes, scope and retained-accounting observations. The reference-byte calculations are not Rust implementation tests.

**Revision 051:** [Scoped design refinement](349-r051-first-implementation-handoff.md); applies only to the named first profiles.

**Design only.** These expected results are documentary fixtures, not results from an existing SamuelDB engine. Use [embedded operations](85-g1v-embedded-api-and-snapshots.md), [exact kernels](86-g1v-exact-numeric-kernels.md) and [resource/codec behavior](87-g1v-resources-errors-and-cv1.md). Keep numeric values, expected bytes and API publication observations separate.

## Checked reference bytes and arithmetic

| ID | Input | Expected output |
|---|---|---|
| G1V-N01 | Integer zero; ASCII text -0 (hex 2d30); Unicode U+2212 followed by 0 | 030100 for zero and ASCII text; InvalidValue for Unicode-minus input |
| G1V-N02 | Integer −256 | 0303020100 |
| G1V-N03 | Wide Integer 1361129467683753853853498429727072845947 | 031201040000000000000000000000000000007b |
| G1V-N04 | Decimal value 12.30 (presentation scale not in bytes) | 04080302017b03020201 |
| G1V-N05 | Rational 6/−8 | 05080302020303020104 |
| G1V-N06 | Rational 1/3 | 05080302010103020103 |
| G1V-N07 | Exact decimal conversion 1/8; then attempt 1/3 | 04080302017d03020203; second returns NonTerminating |
| G1V-N08 | Integer division −7 by 3; 7 by −3 | (−2, −1); (−2, 1) quotient/remainder |
| G1V-N09 | Compare Decimal(123,E−2) and Decimal(124,E−2), E=10^45 | Less without expanding exponent suffix; sign reversal gives Greater |
| G1V-N10 (only when explicit rounding is admitted) | HalfEven at quantum 0: 2.5, 3.5, −2.5, −3.5 | 2, 4, −2, −4; each Rounded/Inexact |

## Lifecycle and isolation schedules

| ID | Schedule | Required observable result |
|---|---|---|
| LV1 | Request durable-only open, release, then separately request G1-V | First attempt rejected before handle, disk access or quota admission. Second is explicitly volatile. |
| LV2 | Open G1-V; reader R0 pins genesis. Write CreateRelation(items: Integer PK, nullable Decimal price), commit. | Volatile frontier 1, catalog epoch 1. R0 cannot bind items; a fresh reader can. No WAL or retry receipt. |
| LV3 | Begin writer W. Stage (9007199254740993, 12.30), inspect it from W and a pre-commit reader. Publish, then begin another reader. | W sees Staged; pre-commit reader sees no row; new reader sees exact wide key and normalized Decimal 12.3, not host double or presentation scale. Frontier 2, catalog epoch still 1. |
| LV4 | Attempt concurrent writer while W active; inject failure building a successor root. Retry with a new admitted writer. | Second writer returns Busy while W owns it. Failed preparation has no visible effect or frontier advance. Retrying does not keep stale reservations. |
| LV5 | Cancel immediately before final publication check, then run a second attempt with cancellation delivered immediately after root switch. | Before, with cancel observed before the final check: refusal and no change. After: known volatile success even though cancel is set. Never a durable or historical outcome. |
| LV6 | Scan Integer keys -1, 2, 256 at page size 2, then use cursor with another transaction. Repeat scan over write overlay, mutate before resuming. | Ordered pages -1, 2 / 256. Both wrong-scope and changed-overlay cursors refuse; a snapshot page never leaks newer rows. |
| LV7 | Hold reader pin while several writers run under small retained-state grant, then release it and retry. | No reclaim of pinned root; writes that cannot reserve fail before publication. Grant accounting is released when the last pin dies, not simply on newest commit. |
| LV8 | Suspend process, then destroy instance and explicitly reopen fresh volatile database. | Suspension does not create durable evidence. Fresh incarnation rejects old handles/tokens, has empty catalog and frontier 0. |

## Where to implement and when to stop

| Order | Seam with existing contracts | Exit condition |
|---|---|---|
| 1 | [Safe Rust gate](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md), [resource admission](../../crates/samueldb-resource/src/admission.contract.md), [errors](../../crates/samueldb-error/src/error_code.contract.md) | Validate locked targets, error partitions and no unqualified unsafe/FFI or fallible-allocation shortcuts. |
| 2 | [Numeric arithmetic](../../crates/samueldb-numeric/src/arithmetic.contract.md), [numeric encoding](../../crates/samueldb-encoding/src/numeric_encoding.contract.md), [numeric round trip](../../tests/integration/numeric_roundtrip.contract.md) | Reproduce named goldens without using the implementation as the only oracle; compare many seeded cases and verify no partial output under failure. |
| 3 | [Database façade](../../crates/samueldb-core/src/database.contract.md), [memory engine](../../crates/samueldb-storage-memory/src/engine.contract.md), [transaction state](../../crates/samueldb-transaction/src/state.contract.md) | LV1–LV8 with injected counter/clock and observable one-boundary publication. Scope checks, grant cleanup and privacy-safe test output included. |
| 4 | [Isolation](../../tests/integration/isolation.contract.md), [atomicity](../../tests/integration/transaction_atomicity.contract.md), [Safe Rust governance](52-safe-rust-and-contract-governance.md) | Independently repeat modeled schedules, verify explicit unsupported calls, then mark the named in-process volatile profile only. D1/D1C and B1 remain separate durable gates. |

For negative numeric cases add: denominator zero, nonminimal length, sign zero with payload, reducible Rational, noncanonical Decimal trailing ten, incompatible type, and preflight underbudget. If requested exactness cannot be evaluated inside the budget, do not report success or a mathematically definitive error until it is actually established.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L48: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L48: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L26: Lifecycle and isolation schedules | Review section |
| Scalability | L48: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L48: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L9: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: G1-V acceptance vectors and implementation order | Review section |
| Acceptance criteria | L1: G1-V acceptance vectors and implementation order | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Cross-owner G1-V verification contract. Numeric mathematical result, Types identity, Encoding exact bytes, Resource admission/measurement and Error disposition each have independent proof. Testkit records scoped outcomes, not a second owner. Earlier N and LV fixtures remain unchanged.

Controlling and related design paths: [86-g1v-exact-numeric-kernels.md](86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [numeric_roundtrip.contract.md](../../tests/integration/numeric_roundtrip.contract.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md).

### Normative behaviour and paired verification

**REQ-009703E17DCC229178CE-R148-01.** MUST qualify reference scalar value and CV1 independently before using a typed operation as evidence. Verify exact byte goldens N01–N07, arithmetic N08–N10, adjacent wide numbers, typed distinctness, known absence/Missing versus explicit Null, and actual resource refusal before protected parse. Version/scope gates may prevent otherwise mathematically valid data.

**TEST-009703E17DCC229178CE-R148-01 (NotRun; verifies REQ-009703E17DCC229178CE-R148-01).** Recalculate N01–N07 by hand or independent reference function, not production encoder; N03 adjacent magnitude 7b/7c distinct, N05 6/-8 = -3/4, N07 1/8 finite vs 1/3 nonterminating. Valid oversized typed value returns ResourceExhausted; malformed alternate zero rejected under sufficient budget. Measure before/after scratch.

**REQ-009703E17DCC229178CE-R148-02.** MUST not claim runtime readiness, stable receipt, SQL/SDL, network or durable profile from scalar success or reference arithmetic. Carry prior accepted input into LV2/LV3 only after actual G1-V components are qualified; compare root publication, budget and read snapshots separately.

**TEST-009703E17DCC229178CE-R148-02 (NotRun; verifies REQ-009703E17DCC229178CE-R148-02).** Author a synthetic Integer PK/nullable Decimal row with key 9007199254740993 and price 12.30; pinned reader before switch sees old state, later reader sees exact key and 12.3 normalized, no inferred scale or durable receipt. An omitted price field refuses rather than filling Null. Mark all executable observations NotRun until actual source.

### Applicability and open decisions

This integration decision does not own arithmetic, data types, canonical bytes, transaction owner or release authorization; it only defines evidence.

**Open before D4:** Profile scope, exact target/lock and runtime evidence remain unapproved/NotRun. Existing optional profiles and unresolved P099/P100 remain independent.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

The LV5 fixture uses a named observer that proves delivery of cancellation before the final in-boundary check, not merely an earlier request with unproved arrival. On that witness a volatile success is a failure of the test; no root, epoch or frontier change is permitted. The separate uncontrolled race can yield either pre-publication refusal or known volatile success according to the observed linearization boundary, never an unproved cancellation or durable receipt. N10 tests only the declared explicit rounding capability; absent that admission N10 records Unsupported with an independent refusal observation and no implicit rounding, not Pass. N01–N09 stay required. N01 explicitly distinguishes ASCII minus from U+2212: strict text input is ASCII and neither textual negative zero nor metadata creates a second zero representation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [86-g1v-exact-numeric-kernels.md](86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [database_lifecycle.contract.md](../../tests/integration/database_lifecycle.contract.md).

**REQ-009703E17DCC229178CE-R155-01.** The LV5 controlled precheck case MUST assert cancellation observed before the final check, unchanged coherent root/epoch/frontier and released private writer state, independently from uncontrolled races.

**TEST-009703E17DCC229178CE-R155-01 (NotRun; verifies REQ-009703E17DCC229178CE-R155-01).** NotRun: Hold W at the injected final-check barrier at frontier 5, deliver cancellation and witness it before releasing barrier; assert unchanged frontier 5 and root, terminal refusal and zero private grants; on second W release root swap first and then deliver cancellation, assert known CommittedVolatile at 6.

**REQ-009703E17DCC229178CE-R155-02.** The numerical acceptance gate MUST distinguish N10 optional rounding admission from the required exact-only reference set and record explicit unsupported evidence when excluded.

**TEST-009703E17DCC229178CE-R155-02 (NotRun; verifies REQ-009703E17DCC229178CE-R155-02).** NotRun: Select exact-only G1-V, execute N01–N09 and request explicit HalfEven 2.5 at quantum 0; require Unsupported with no rounded result. Select separately qualified rounding capability and require N10 exact result 2 and Rounded/Inexact flags; report profiles separately.

**REQ-009703E17DCC229178CE-R155-03.** The N01 fixture MUST distinguish canonical integer zero witnesses from non-ASCII input rather than normalizing the latter in the strict parser.

**TEST-009703E17DCC229178CE-R155-03 (NotRun; verifies REQ-009703E17DCC229178CE-R155-03).** NotRun: Decode integer zero from CV1 030100 and parse bytes 2d30 under strict admission; both encode 030100. Parse UTF-8 e2889230 under the same entry point; require InvalidValue with no value published.

**Revision history, corrected prior wording:** Before: no change or volatile success. After: known volatile success even though cancel is set. → Before, with cancel observed before the final check: refusal and no change. After: known volatile success even though cancel is set..

**Revision history, corrected prior wording:** | G1V-N10 | HalfEven at quantum 0: → | G1V-N10 (only when explicit rounding is admitted) | HalfEven at quantum 0:.

**Revision history, corrected prior wording:** | G1V-N01 | Integer zero and text −0 | 030100 | → | G1V-N01 | Integer zero; ASCII text -0 (hex 2d30); Unicode U+2212 followed by 0 | 030100 for zero and ASCII text; InvalidValue for Unicode-minus input |.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Approved decision-control acceptance (R156)
Retain N01, all existing independent numerical goldens, and R155 N10 optional marker. For exact first-profile readiness, include the lexical controls under parsing.contract.md R156 and the cross-host complete-span/undergrant controls under decoder.contract.md R156 as named source-owner acceptance cases. These extend—not replace or relabel—the prior N01 and R155 decoder fixtures: leading-zero refusal now fully resolved and previously pending 2^64 claimed-length classification is proved truncation when inspected against confirmed absent body, ResourceExhausted when prefix inspection is not granted. Existing runtime tests remain NotRun; no separate duplicate fixture IDs are created here. Core G1-V status must not require NUMTEXT1, optional rounding, STREAM1, D1/D1C or wider CV1.

Controlling design references: [parsing.contract.md](../../crates/samueldb-numeric/src/parsing.contract.md) · [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md) · [86-g1v-exact-numeric-kernels.md](86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

### First-profile acceptance closure, not a release result
The approved native first-cell scope is R156/R157. The five exact integration targets named by root Cargo and embedded example manifests own these executable evidence lanes: numeric_roundtrip N01–N09, N10 Unsupported plus observed refusal, canonical scalar/extent negatives; database_lifecycle LV1/LV2/LV8 and leased open/close/drain; isolation LV3/LV4/LV6 and completed-page fence; transaction_atomicity LV4/LV5 and prepared payload/terminal decision; resource_isolation LV7 and observed capacity/independent child-drain. Fixtures must use independent oracles and exact admitted public adapter, not a production helper as expected result or testkit as runtime authority. Build closure, source/lock/compiler provenance, host clock/allocator evidence and actual executions remain separate NotRun qualification steps. Earlier notes requiring prior approval of first-cell direction are superseded by Samuel's 2026-12-21 design approval; neither that approval nor this verification plan passes any runtime test. Other release profiles remain unqualified and their P099/P100 decisions remain outside this scope.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [numeric_roundtrip.contract.md](../../tests/integration/numeric_roundtrip.contract.md) · [database_lifecycle.contract.md](../../tests/integration/database_lifecycle.contract.md) · [isolation.contract.md](../../tests/integration/isolation.contract.md) · [transaction_atomicity.contract.md](../../tests/integration/transaction_atomicity.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md).

**REQ-009703E17DCC229178CE-R158-01.** The first-profile acceptance register MUST associate each named target with exact scoped fixture obligations and separate documentary disposition from execution evidence.

**TEST-009703E17DCC229178CE-R158-01 (NotRun; verifies REQ-009703E17DCC229178CE-R158-01).** NotRun: remove resource_isolation from a candidate proof packet and substitute successful optional rounding N10; gate rejects missing LV7 and misclassified N10, even if all other evidence is passed. Restore precise target/fixture coverage without promoting runtime status from design review.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
