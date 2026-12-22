---
document_id: "SDB-DOC-3C0E3BD19B7E0973B7DA"
title: "SQL-J1 join fixture, refusal and qualification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 170
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/104-sqlj1-goldens-and-qualification"
contract_level: 3
design_path: "docs/implementation/104-sqlj1-goldens-and-qualification.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3C0E3BD19B7E0973B7DA-R169-01","REQ-3C0E3BD19B7E0973B7DA-R170-01","REQ-3C0E3BD19B7E0973B7DA-R170-02"]
test_ids: ["TEST-3C0E3BD19B7E0973B7DA-R169-01","TEST-3C0E3BD19B7E0973B7DA-R170-01","TEST-3C0E3BD19B7E0973B7DA-R170-02"]
referenced_requirement_ids: []
prior_document_sha256: "33566169bff9b9728a098dd387af68d9258ccdbf5f7408988af71e7e498f00d6"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2a424abd0393416c7cec6a1793a8536ab3c1be3d2ececff164c5384c709d1b12"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-3C0E3BD19B7E0973B7DA-R169-01","test":"TEST-3C0E3BD19B7E0973B7DA-R169-01","status":"NotRun"},{"requirement":"REQ-3C0E3BD19B7E0973B7DA-R170-01","test":"TEST-3C0E3BD19B7E0973B7DA-R170-01","status":"NotRun"},{"requirement":"REQ-3C0E3BD19B7E0973B7DA-R170-02","test":"TEST-3C0E3BD19B7E0973B7DA-R170-02","status":"NotRun"}]
---

# SQL-J1 join fixture, refusal and qualification

**Design only.** Queries are planned [SQL-J1 syntax](101-sqlj1-dialect-and-binding.md); checked expected results do not come from a running engine. Seed typed tables in the same snapshot with these exact rows. All policy rights are granted for the positive fixture only.

| lsrc.id Integer PK | lsrc.k nullable Decimal |
|---:|---:|
| -1 | 0.30 |
| 2 | NULL |
| 8 | 0.4 |
| 9007199254740993 | 0.3 |

| rsrc.id Integer PK | rsrc.k nullable Decimal | rsrc.ok nullable Bool | rsrc.note nullable Text |
|---:|---:|---|---|
| 10 | 0.3 | true | NULL |
| 11 | 0.300 | false | b |
| 12 | NULL | true | n |
| 20 | 0.40 | NULL | v |
| 21 | 0.7 | true | q |

Use prefixes `I` = `SELECT l.id, r.id FROM lsrc AS l INNER JOIN rsrc AS r ON l.k = r.k` and `L` = same SQL with LEFT instead of INNER. Default order is the reference pair order, and Python-style tuples below write `None` for SQL NULL. A distinct output projection replaces only the displayed SELECT fields.

| ID | Query or change | Exact ordered result |
|---|---|---|
| J01 | `I` | `[(-1, 10), (-1, 11), (8, 20), (9007199254740993, 10), (9007199254740993, 11)]` |
| J02 | `L` | `[(-1, 10), (-1, 11), (2, None), (8, 20), (9007199254740993, 10), (9007199254740993, 11)]` |
| J03 | `L AND (r.ok)` | `[(-1, 10), (2, None), (8, None), (9007199254740993, 10)]` |
| J04 | `L WHERE r.ok` | `[(-1, 10), (9007199254740993, 10)]` |
| J05 | `L WHERE r.id IS NULL` | `[(2, None)]` |
| J06 | `L WHERE r.note IS NULL` | `[(-1, 10), (2, None), (9007199254740993, 10)]` |
| J07 | `L WHERE r.id > $1 (Integer 10) LIMIT 2` | `[(-1, 11), (8, 20)]` |
| J08 | `L LIMIT 3` | `[(-1, 10), (-1, 11), (2, None)]` |
| J09 | `L LIMIT 0` | `[]` |
| J10 | `L with only l.id projected` | `[(-1,), (-1,), (2,), (8,), (9007199254740993,), (9007199254740993,)]` |
| J11 | `I WHERE r.ok IS NULL` | `[(8, 20)]` |
| J12 | `L AND (r.ok) WHERE r.id IS NULL` | `[(2, None), (8, None)]` |

## Refusal and state cases

| Case | Setup | Required result |
|---|---|---|
| JN01 | Input right uses a different store, tenant, epoch, or profile | Refuse at binding/admission; don't mask it as unmatched. |
| JN02 | Try distinct types at ON (e.g. Integer vs Decimal), or stale comparator version | TypeMismatch/Unsupported as applicable; never coerce. |
| JN03 | Reuse an alias, omit AS or use an unqualified field | InvalidBinding or UnsupportedSql per phase; do not choose a field arbitrarily. |
| JN04 | Principal can project both IDs but cannot use right.k in predicate or right PK in ordering | Current authorization refuses prior to scanning, including with LIMIT 0. |
| JN05 | Right read ends with incomplete/error status after an earlier matched pair was buffered | No successful partial rows or false left null extension. |
| JN06 | Exceeds pair/work budget while result allocation is small | ResourceExhausted; result cap is not a work limit or scan-completeness proof. |
| JN07 | Writer inserts a new matching right row after begin and before second left row scans | The pinned snapshot excludes the newcomer for every left row. A new transaction gets the new snapshot. |
| JN08 | Field is stored with missing slot instead of NULL; same slot could be NULL in output | Required source corruption remains an error. Null extension cannot conceal it. |
| JN09 | Move an ON residual into WHERE in an optimizer trial | Fixture J03 differs from J04. Candidate plan must reject rewrite or prove equivalence under explicit context. |
| JN10 | Revocation or cancellation after partial private output | No rows delivered; release only query-owned grants/cursors. |

For first release, bind and assert rejection through [SQL parser](../../crates/samueldb-query/src/language/sql/parser.contract.md), then test typed multiplicity and pruning with [join executor](../../crates/samueldb-query/src/execution/join.contract.md) and [model integration](../../tests/integration/model_interoperability.contract.md). Verify snapshot race stability in [isolation](../../tests/integration/isolation.contract.md) and current scope at [authorization](../../tests/security/authorization.contract.md). Additional join algorithms require separate parity/fault evidence and the [Safe Rust gate](52-safe-rust-and-contract-governance.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L52: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L52: literal candidate | Review context |
| Errors | L1: SQL-J1 join fixture, refusal and qualification | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L52: literal candidate | Review context |
| Testing | L1: SQL-J1 join fixture, refusal and qualification | Review section |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | L52: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L38–55, Refusal and state cases; L40: &#124; Case &#124; Setup &#124; Required result &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Existing SQL-J1 candidate, not active. Preserve Q0 one-relation contract, prior SQL0/SDL authority and legacy fixture meanings. No source or graph additions are proposed.

Controlling design references: [101-sqlj1-dialect-and-binding.md](101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](103-sqlj1-plan-parity-and-failures.md).

**REQ-3C0E3BD19B7E0973B7DA-R169-01.** The future fixture harness MUST track exact two role source identities, null-extension provenance, counted candidate visits, same-cut order, result-cap versus EOF, and child ownership at release independently from emitted rows. No qualification from equal output or from Q0 fixtures.

**TEST-3C0E3BD19B7E0973B7DA-R169-01 (NotRun; verifies REQ-3C0E3BD19B7E0973B7DA-R169-01).** NotRun: Use existing J08 ordering and inject a stale right-role handle after first outer row, before reaching cap; mark explicit failure and no published prefix. Compare unchanged J08 control and run untouched original fixtures as separate regression suite.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed SQL-J1-local / sqlj1-local reference candidate only. Preserve legacy SQL-J1 and original J/JN case IDs, SQL0-Q0, SDL-Q0 and one-relation Q0 graph and semantics. No runtime/source or fixture execution evidence; no new target or dependency. Historical expected J01–J12/JN01–JN10 stay unchanged. The following LJ vectors were recomputed independently with exact decimal equality, explicit nullable comparison, stable integer PKs, and a separate ON-association pass followed by WHERE, never using SamuelDB implementation. For proposed sqlj1-local use same I and L prefixes and typed seeds, one already authorized coherent parent/cut and both declared role descriptors; `None` denotes typed relational NULL. The exact ordered rows are documentary expectations, not provider/engine observations.

| Case | Scoped statement | Expected tuples |
|---|---|---|
| LJ01 | `I` | `[(-1, 10), (-1, 11), (8, 20), (9007199254740993, 10), (9007199254740993, 11)]` |
| LJ02 | `L` | `[(-1, 10), (-1, 11), (2, None), (8, 20), (9007199254740993, 10), (9007199254740993, 11)]` |
| LJ03 | `L AND (r.ok)` | `[(-1, 10), (2, None), (8, None), (9007199254740993, 10)]` |
| LJ04 | `L WHERE r.ok` | `[(-1, 10), (9007199254740993, 10)]` |
| LJ05 | `L WHERE r.id IS NULL` | `[(2, None)]` |
| LJ06 | `L WHERE r.note IS NULL` | `[(-1, 10), (2, None), (9007199254740993, 10)]` |
| LJ10 | `L with only l.id projected` | `[(-1,), (-1,), (2,), (8,), (9007199254740993,), (9007199254740993,)]` |
| LJ11 | `I WHERE r.ok IS NULL` | `[(8, 20)]` |
| LJ12 | `L AND (r.ok) WHERE r.id IS NULL` | `[(2, None), (8, None)]` |

LJ03 versus LJ04 distinguishes ON residual from WHERE; a real ON match later filtered by WHERE does not recreate an unmatched result. LJ05 distinguishes only synthetic absent right from LJ06 where real right ID 10 has NULL note. Original J07–J09 and any explicit ORDER BY (even equivalent ascending PK order), including LIMIT 0, are unsupported in sqlj1-local before cursors open; no success from compatible legacy parse AST. Exact budgets charge all visited rows/pairs, including rejected/NULL pairs, without granting result cap or allowing partial output.

**LJ-Self:** `SELECT l.id, r.id FROM lsrc AS l LEFT JOIN lsrc AS r ON l.k = r.k` gives `[(-1, -1), (-1, 9007199254740993), (2, None), (8, 8), (9007199254740993, -1), (9007199254740993, 9007199254740993)]`. Same immutable object, separate authorized aliases/scan child identities and occurrence order; role or preceding right-iteration witnesses cannot be swapped even when both return identical bytes. Folded alias collision refuses before scan.

**LJ-Cut:** after S1 begins, independent committed writer adds right ID 9 / Decimal(0.3) at S2. Under S1, all right scans return LJ01; only explicitly separate authorized S2 run may return `[(-1, 9), (-1, 10), (-1, 11), (8, 20), (9007199254740993, 9), (9007199254740993, 10), (9007199254740993, 11)]`. Reopening each right iteration does not open a replacement Read; no mixed frontier or latest-head fallback.

**LJ-Empty:** authorize both scoped descriptors and their complete field/order rights first; a left source already proved empty has zero right passes, no invented right EOF witness, and may return the typed empty batch only after genuine left exhausted/drained and one current owner-funded transfer. Denied right role still refuses before opening left.

**LJ-Fences:** retain private pairs, including synthetic NULL only after the corresponding right iteration genuinely exhausts. Require genuine left complete coverage plus every required right iteration complete and positively drained with left drained, current exact owner scope and one funded transfer. Empty, duplicate, missing or foreign final/drain never substitutes. Unknown/cancel keeps outstanding charge with actual owner until drain; a successful transfer is not claimed as delivery by observing move alone. Outward no prefix or second read. Expected independent stage/event ledger records exact original parent/role/iteration, completion, drains, logical rows and transferred ticket, separate from actual observations. No mocks or old J08 cap fixture as actual eligibility proof.

Controlling design references: [101-sqlj1-dialect-and-binding.md](101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](103-sqlj1-plan-parity-and-failures.md) · [join.contract.md](../../crates/samueldb-query/src/execution/join.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [isolation.contract.md](../../tests/integration/isolation.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-3C0E3BD19B7E0973B7DA-R170-01.** MUST independently compare proposed sqlj1-local complete ordered typed results and NULL provenance, separately from historical LIMIT/ORDER and optional-plan cases.

**TEST-3C0E3BD19B7E0973B7DA-R170-01 (NotRun; verifies REQ-3C0E3BD19B7E0973B7DA-R170-01).** Proposed NotRun: compare LJ03/04/05/06 plus LJ-Self against reference expected rows and distinct role custody. Legacy LIMIT 0 or ASC clauses produce no scan and no empty success.

**REQ-3C0E3BD19B7E0973B7DA-R170-02.** MUST require one exact pinned parent, positive complete and drained both role observations and one current funded transfer before release.

**TEST-3C0E3BD19B7E0973B7DA-R170-02 (NotRun; verifies REQ-3C0E3BD19B7E0973B7DA-R170-02).** Proposed NotRun: LJ-Cut S1 right scan excludes newly committed ID9 in every iteration; withhold final right drain after privately matched rows, verify no visible batch, no later cut/read, exactly scoped pending cleanup.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
