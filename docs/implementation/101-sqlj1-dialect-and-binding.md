---
document_id: "SDB-DOC-7F6A72EF3672AF33C780"
title: "SQL-J1: exact two-relation join dialect and binding"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 170
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/101-sqlj1-dialect-and-binding"
contract_level: 3
design_path: "docs/implementation/101-sqlj1-dialect-and-binding.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7F6A72EF3672AF33C780-R169-01","REQ-7F6A72EF3672AF33C780-R170-01"]
test_ids: ["TEST-7F6A72EF3672AF33C780-R169-01","TEST-7F6A72EF3672AF33C780-R170-01"]
referenced_requirement_ids: ["F17","F59"]
prior_document_sha256: "25e1628532218d63c417f3b48013849d41819c30184d77b78f199e41df9af471"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b19ab7a8b56646dba024594948b0e47d3a33bc05804ad0fc51e1089e974fe1da"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7F6A72EF3672AF33C780-R169-01","test":"TEST-7F6A72EF3672AF33C780-R169-01","status":"NotRun"},{"requirement":"REQ-7F6A72EF3672AF33C780-R170-01","test":"TEST-7F6A72EF3672AF33C780-R170-01","status":"NotRun"}]
---

# SQL-J1: exact two-relation join dialect and binding

**Revision 022 proposal, design only.** SQL-J1 is a separately opted-in, read-only extension to [SQL0](97-sql0-dialect-and-entry.md). It initially joins two typed local relations at one coherent read snapshot under [G1-V](85-g1v-embedded-api-and-snapshots.md) or [D1C](70-d1c-typed-embedded-profile.md), only after the corresponding typed provider and query capabilities qualify. SQL0 remains unchanged. SQL-J1 is a portion of [F17](features/F17.md) and does not qualify [cross-model joins](features/F59.md), remote SQL, writes, transactions across separate stores or a new disk format.

## Accepted statement shape

```text
join_statement = SELECT qfield {"," qfield}
                 FROM identifier AS identifier (INNER | LEFT) JOIN identifier AS identifier
                 ON qfield "=" qfield [AND "(" join_predicate ")"]
                 [WHERE join_predicate]
                 [ORDER BY qfield [ASC] "," qfield [ASC]]
                 [LIMIT unsigned_integer] [";"] EOF
qfield = identifier "." identifier
```

Use the SQL0 lexer and [typed predicate rules](98-sql0-binding-and-exact-predicates.md) except that fields must be qualified, join keywords (AS, INNER, LEFT, JOIN, ON) are reserved in this profile, and the lexer distinguishes the dot in a qualified field from a decimal point. Terms in the ON equality must refer to different aliases; left/right syntactic order may be reversed and binds to the same two input roles. Optional parenthesized ON residual and WHERE use SQL0 predicates with qualified fields; they are deliberately separate. Mandatory AS aliases are distinct after SQL0 lexical canonicalization; names are case-sensitive inside quotes. Self-join may use the same object ID with distinct aliases. Exact repeated qualified field projections reject, while equal display names from different aliases are allowed and keep qualified labels. ORDER BY if supplied must be left PK then right PK, ascending, regardless of which fields are projected. No star projection in SQL-J1, no third relation, NATURAL/USING, CROSS, right/full outer, implicit JOIN form, aliases without AS, derived/lateral sources, aggregate/expressions in output, arbitrary ORDER BY, or writes. Reject unsupported statement without running an executable prefix.

## Binding and authorization

- Acquire both aliases within the same read transaction, database incarnation, source tenant and catalog epoch. Bind all fields to role (left/right), immutable object and field identity, exact type domain/version, nullability and registered comparator. Source catalogs from two snapshots, tenants or stores cannot be joined by this profile. Aliases do not create new authority.
- Bind both sides of the equijoin to the same declared scalar domain and comparator version: Integer, Decimal, Rational, Text, Bytes or Boolean. Numeric equality uses exact normalized semantics; no implicit cast, no case folding or collation override, no equality by hash alone. Unknown or incompatible comparator denies operation before any scan. Treat join-field NULL as normal typed NULL, not as a wildcard.
- Complete bound access checks for both source relations, every projection, equijoin/residual, WHERE and both implicit ordering keys, including keys not returned. Unsupported policy transforms or row-access constraints are a refusal, never dropped or applied after matching. The candidate needs an authoritative scoped input on both sides with current policy; SQL-J1 does not attempt to infer permission from the existence of joined output. Unauthorized names are not disclosed through detailed errors. LIMIT 0 and short circuits do not skip authorization/type checking.
- The bound program is single-use and stores the pinned scope, both role descriptors and their comparators, normalized ordered join key pair, residual and WHERE predicates, qualified projections and result grant. Scope change/expiry before publication invalidates the result; do not rebind automatically to a new snapshot. Right-side result columns in a LEFT join are nullable even when source field descriptor is NOT NULL. Distinguish result nullability from stored data corruption; required source slots must remain present.

The [reference plan](102-sqlj1-join-execution-and-order.md) preserves SQL0’s bounded complete-buffer result and rejects resources without returning partial results.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L24: literal candidate | Review context |
| Ownership | L21: literal candidate | Review context |
| Does not own | L21: literal candidate | Review context |
| Requirements | L17: literal candidate | Review context |
| Invariants | L23: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L17: literal candidate | Review context |
| Interfaces | L17: literal candidate | Review context |
| Behaviour | L17: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L24: literal candidate | Review context |
| Scalability | L26: literal candidate | Review context |
| Determinism | L23: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L19: Binding and authorization | Review section |
| Errors | L17: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L21: literal candidate | Review context |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Existing SQL-J1 candidate, not active. Preserve Q0 one-relation contract, prior SQL0/SDL authority and legacy fixture meanings. No source or graph additions are proposed.

Controlling design references: [102-sqlj1-join-execution-and-order.md](102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](103-sqlj1-plan-parity-and-failures.md).

**REQ-7F6A72EF3672AF33C780-R169-01.** SQL-J1 binding MUST produce two distinct alias-role descriptors under one qualified parent/cut, even for a self-join. Bind and authorize join equality, guarded residual/WHERE and both implicit PK orders before any iterator. Role alias cannot stand in for immutable object/field ID or enable SQL0-Q0 admission.

**TEST-7F6A72EF3672AF33C780-R169-01 (NotRun; verifies REQ-7F6A72EF3672AF33C780-R169-01).** NotRun: Self-join a same-object fixture with valid separate aliases and then substitute a right descriptor using same labels but another incarnation. Reject the latter before either iterator; LIMIT 0 and false guard cannot remove denied field-use.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Candidate explicit sqlj1-local effective grammar (same Query SQL parser; not a new lexical edition or syntax owner):

```text
join = SELECT field { "," field }
       FROM id AS id ( INNER | LEFT ) JOIN id AS id
       ON field "=" field [ AND "(" predicate ")" ]
       [ WHERE predicate ] [ ";" ] EOF
field = id "." id
```

predicate is the existing SQL-J1 SQL0-based Boolean grammar with qualified field operands and existing exact literals/ordered slots. Two role aliases are mandatory and distinct after SQL0 lexical folding/unquoting; equality syntactic sides may be reversed but bind to opposite roles. Two same-object aliases remain two read roles. One qualified local volatile parent/cut only; inherited left-PK then right-PK ascending reference order, exact complete buffered result. No ORDER BY even redundant ASC and no LIMIT even zero, no wildcard/extra sources/implicit aliases/other join operators, no durable, remote, cross-model or index/optimizer. The broader existing SQL-J1 form remains intact and may parse to inert AST; explicit ORDER BY or LIMIT refuses sqlj1-local owner eligibility before opening either role.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [102-sqlj1-join-execution-and-order.md](102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](103-sqlj1-plan-parity-and-failures.md).

**REQ-7F6A72EF3672AF33C780-R170-01.** The selected sqlj1-local descriptor MUST use exactly the qualified two-AS-role effective grammar and one caller-owned local volatile parent/cut. Order/limit applicability MUST be refused on complete inert broader AST before source lookup when publicly knowable, and before role admission always; no primary-key ORDER exception.

**TEST-7F6A72EF3672AF33C780-R170-01 (NotRun; verifies REQ-7F6A72EF3672AF33C780-R170-01).** NotRun: Parse matching qualified INNER and LEFT references, then add otherwise valid ORDER BY l.id ASC,r.id ASC or LIMIT 0 to the same input; neither narrowed candidate opens a role. Existing broader fixtures retain their syntax.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
