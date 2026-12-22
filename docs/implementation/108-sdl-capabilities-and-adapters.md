---
document_id: "SDB-DOC-71855B7883829B7E9D2F"
title: "SDL capability modules and external compatibility"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 169
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/108-sdl-capabilities-and-adapters"
contract_level: 3
design_path: "docs/implementation/108-sdl-capabilities-and-adapters.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-71855B7883829B7E9D2F-R167-01","REQ-71855B7883829B7E9D2F-R168-01","REQ-71855B7883829B7E9D2F-R169-01"]
test_ids: ["TEST-71855B7883829B7E9D2F-R167-01","TEST-71855B7883829B7E9D2F-R168-01","TEST-71855B7883829B7E9D2F-R169-01"]
referenced_requirement_ids: []
prior_document_sha256: "1db7628afc406dab2f628aacf2232aedf63c24c87e31d64be6b704b82bfacde4"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "875258f3537146aeac993df580a85df0e5f7cfa3c55a1a8a1c8240af01fb5702"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-71855B7883829B7E9D2F-R167-01","test":"TEST-71855B7883829B7E9D2F-R167-01","status":"NotRun"},{"requirement":"REQ-71855B7883829B7E9D2F-R168-01","test":"TEST-71855B7883829B7E9D2F-R168-01","status":"NotRun"},{"requirement":"REQ-71855B7883829B7E9D2F-R169-01","test":"TEST-71855B7883829B7E9D2F-R169-01","status":"NotRun"}]
---

# SDL capability modules and external compatibility

**Revision 039:** [SDL-POL1](176-sdl-pol1-syntax.md), [PEX1](180-pure-extension-interpreter-profile.md), and [W1](184-w1-capability-negotiation.md) advance three independently gated designs; the [integration gate](188-policy-extension-and-wire-authority.md) prevents authority leakage by composition.

**Revision 036:** [MEDIAQ1](164-sdl-mediaq1-exact-cross-modal-search.md) specifies authorized exact mixed retrieval. Approximate search, external processors and deployed provider qualification remain open.

**Revision 034:** [SDL-MEDIA1](156-sdl-media1-authorized-asset-reads.md) specifies native opaque asset metadata/ranges/annotations. Read syntax does not invoke models or external processors.

**Revision 031:** [SDL-TS1](141-sdl-ts1-time-series-profile.md) specifies fixed-width exact bucket summaries. Calendar and streaming window semantics are not enabled.

**Revision 029:** [SDL-V1](132-sdl-v1-exact-vector-profile.md) documents the exact native vector-search slice. Approximate providers, embeddings from models, and hybrid semantics remain separately qualified.

**Revision 027:** [SDL-STREAM1](124-sdl-stream1-profile.md) defines the first subscription syntax, exact transitions, scoped resume and explicit gaps. Windows, remote delivery and durable cursors are not implied.

**Revision 026:** [SDL-G1](120-sdl-g1-property-graph-profile.md) specifies a directed single-edge query, with explicit Missing vs Null and exact scope. Cypher and SPARQL adapters remain independently qualified.

**Revision 025:** [SDL-T1](116-sdl-t1-historical-query-profile.md) defines the initial exact commit/terminal historical read. Spatial, bitemporal and clock-based targeting remain later work.

**Revision 024:** [SDL-W1](112-sdl-w1-write-grammar-and-catalog.md) now supplies concrete optional DDL/DML/TCL grammar and [receipt handling](114-sdl-w1-durable-retry-and-receipts.md), with no changes to the default SDL-0/SQL profiles.

**Design roadmap, not a list of enabled operations.** These modules are capabilities of one language and one execution architecture, not 14 crates or separate databases. The streaming module is named **SDL-STREAM** to avoid confusing the proposed abbreviation SDL-SQL with the standard SQL frontend. Module names classify work; not all introduce separate grammar blocks.

| Module | Admitted scope or later target | Authoritative path and fail-closed gate |
|---|---|---|
| SDL-DQL | SDL-0 relational reads; later document/hierarchy, key-value, time series, binary/media slices and scientific/tensor data | Model descriptors, typed values and query; unsupported model/operator refuses. Media recognition, inline/streamed bytes and optional decoding are separate; never run embedded media content or silently lose bytes. |
| SDL-DDL | Later typed schema/collection creation and safe evolution | Catalog and schema, coordinated transaction; stable IDs, named type versions, validation, policy and no implicit rewrite. |
| SDL-DML | Later exact insert/update/delete | Authorized typed mutation and transaction; compare scope/constraints and emit actual outcome only from coordinator. |
| SDL-DCL and SDL-POL | Later permission and declarative policy requests | Security/governance; explicit policy evaluation/current epoch, no parse-time grant or “missing means allowed.” |
| SDL-TCL | Later atomic transaction blocks, rollback/trusted outcome resolve | Transaction authority; whole-block admission, safe cancel, retry window/identity; no arbitrary per-row commits or invisible downgrade. |
| SDL-GQL | Later property graph, relationship traversal and recursion | Model/graph + query; preserve endpoint authorization, explicit bounds and path/multiplicity semantics. |
| SDL-VQL | Later exact/approximate vector retrieval | Typed embedding space, metric/version and proven quality; request exactness explicitly, no silent approximation or external model traffic. |
| Spatial + temporal SDL-TQL | Later spatial reference-aware predicates, history/bitemporal and deterministic as-of | Spatial/temporal model, query and snapshot/history authority; no implicit CRS conversion or ambiguous timestamp guess. |
| SDL-STREAM | Later time windows and committed change subscriptions | CDC and stream; cursor scope, retention, backpressure and declared resume guarantees. Tentative device changes are not committed events. |
| SDL-PROC | Later registered typed functions/procedures | Qualified extension host; bounded safe execution and explicit deterministic capability. No ambient I/O, dynamic native modules or privilege escalation. |
| SDL-ADM | Later administration and verified operations | Existing admin, deployment and restore protocols; parse success never authorizes destructive operation or writer authority. |
| SDL-FED | Later remote and distributed reads, declared consistency | Federated and distributed ports; authorized egress and typed pushdown equivalence; fail on incomplete scope if exactness required. |
| SDL-MIG | Later reviewed schema/data migrations and import | Migration owns staging, validation, provenance; transaction owns final cutover. Preserve exact source data unless an explicit conversion is authorized. |

Hierarchical and document path expressions preserve Missing separately from relational NULL. Binary/large composites use supported length/resource and streaming profiles, not arbitrary parser buffers. Units, interval/scientific operations use registered exact/explicitly rounded semantics and reproducible reference contexts. For distributed, off-grid and offline deployment, grammar edition can be negotiated locally without mandatory registry network calls; unsupported provider capabilities refuse, never fall through to a different meaning.

## Other interfaces, kept independent

| Interface | Purpose and safe lowering boundary |
|---|---|
| SQL | Retain [SQL0](97-sql0-dialect-and-entry.md) and [SQL-J1](101-sqlj1-dialect-and-binding.md) as separate proposed profiles with their existing SQL rules, independent SQL lexer/parser and tests. Broader standards/dialects remain compatibility targets, not claimed. No SQL source automatically translated through SDL text. |
| GraphQL | Application adapter validates operations/fragments/variables against its published selection schema; map field-level null/errors and response ordering explicitly. Exact large values use explicitly documented custom scalars/serialized exact forms, not host floating-point coercion. Subscriptions and mutations need separately qualified behavior. Pin [GraphQL September 2025](https://spec.graphql.org/September2025/) as an initial reference edition, not a claim of the latest or full compliance. |
| SPARQL | Candidate read-only RDF profile must preserve IRIs, blank-node scope, RDF term identity, multiset solutions, and unbound bindings. OPTIONAL/filter semantics cannot be a blind substitution with SQL outer join. Pin [W3C SPARQL 1.1](https://www.w3.org/TR/sparql11-query/) for mapping evidence; RDF entailment, updates and SERVICE are separate capabilities. |
| Cypher | Candidate property-graph read profile must preserve path/relationship uniqueness, graph identity, null/property semantics and exact selected feature rules. Pin a specific source grammar and conformance suite through [openCypher resources](https://opencypher.org/resources/) before claiming support; do not claim Neo4j-specific compatibility. |
| Native Rust and SDKs | Submit declared typed requests without parsing language text. SDKs use existing scoped wire/API + exact value codecs. Native Rust remains Safe Rust and no C ABI, unsafe bridge or provider bypass is approved. |

## Illustrative future SDL, not SDL-0 grammar

- `CREATE COLLECTION accounts { id: UUID PRIMARY KEY, name: TEXT, balance: DECIMAL(ARBITRARY), created_at: TIMESTAMP }` illustrates later DDL; UUID and timestamp semantics must be registered and validated. “Arbitrary” means exact representational semantics subject to budget, not unlimited physical capacity.
- `FROM accounts AS OF TIMESTAMP "2026-01-01T00:00:00Z" SELECT id, name, balance` must resolve a declared temporal axis and verifiable cut; wall-clock uncertainty refuses.
- `MATCH (customer)-[OWNS]->(account) RETURN customer.name, account.balance` uses registered relationship kinds, bound authorized endpoints and qualified traversal semantics.
- `TRANSACTION { ... }` performs atomic mutations under admitted isolation. A debit/credit example is synthetic application data, not an accounting engine: balance checks, currencies, precision and posting rules are supplied by the consumer; the coordinator alone decides whether either write happened.
- `SUBSCRIBE accounts WHERE balance > DEC "1000000" EMIT CHANGES` is later CDC; define starting snapshot/cursor, backpressure, entitlement, delivery mode and terminal status before exposing it.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L55: literal candidate | Review context |
| Ownership | L55: literal candidate | Review context |
| Does not own | L39: literal candidate | Review context |
| Requirements | L53: literal candidate | Review context |
| Invariants | L39: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L41: Other interfaces, kept independent | Review section |
| Behaviour | L55: literal candidate | Review context |
| Integration | L56: literal candidate | Review context |
| Concurrency | L56: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | L39: literal candidate | Review context |
| Resource safety | L39: literal candidate | Review context |
| Security | L55: literal candidate | Review context |
| Errors | L39: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L1: SDL capability modules and external compatibility | Review section |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–51, Other interfaces, kept independent; L44: &#124; Interface &#124; Purpose and safe lowering boundary &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Keep grammar capability distinct from separately qualified Q0 target, both default off. No broader SDL profile enabled through overlap.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [109-sdl-evolution-and-conformance.md](109-sdl-evolution-and-conformance.md).

**REQ-71855B7883829B7E9D2F-R167-01.** Registry MUST not report executable bridge solely because syntax described or Q0 available.

**TEST-71855B7883829B7E9D2F-R167-01 (NotRun; verifies REQ-71855B7883829B7E9D2F-R167-01).** NotRun: One build advertises described syntax and independent typed Q0 but no qualified bridge: syntax discovery returns its explicit grade, execution refuses.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Keep visible separate grades for defined grammar, selected inert frontend and independently qualified read execution. The initial typed Q0 build remains unchanged and neither syntax nor matching registry label activates an adapter.

Controlling design references: [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [109-sdl-evolution-and-conformance.md](109-sdl-evolution-and-conformance.md).

**REQ-71855B7883829B7E9D2F-R168-01.** Capability reporting MUST distinguish unavailable feature, unsupported bridge operation and unqualified execution without automatically selecting another dialect.

**TEST-71855B7883829B7E9D2F-R168-01 (NotRun; verifies REQ-71855B7883829B7E9D2F-R168-01).** NotRun: Host sees SDL syntax schema and independently qualified typed Q0 but no selected bridge; returns unavailable for execution with zero Q0 calls.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Candidate SDL-0 edition 0.1 → local G1-V-Q0 only. Existing native Q0, SQL0 bridge, wider SDL design and dependency graph unchanged. No runtime admission or result qualification claimed.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [frontend.contract.md](../../crates/languages/samueldb-language-api/src/frontend.contract.md).

**REQ-71855B7883829B7E9D2F-R169-01.** MUST select only explicit SDL-0 identity, grammar edition 0.1 and the separately requested/approved local bridge before work. Wider SDL read/D1C/order/limit and module capabilities do not follow syntax; no fallback to SQL0 or native API decoding from SDL bytes.

**TEST-71855B7883829B7E9D2F-R169-01 (NotRun; verifies REQ-71855B7883829B7E9D2F-R169-01).** NotRun: Recognized ORDER BY id ASC and LIMIT 0 remain unsupported in this bridge; a missing LIMIT operand is malformed after full parsing; unknown edition refuses without retrying a different frontend. No Q0 scan in any case.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
