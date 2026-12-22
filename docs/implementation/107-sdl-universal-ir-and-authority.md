---
document_id: "SDB-DOC-0FE05A7574A552F540BC"
title: "Universal query IR, binder and authority boundaries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 6
package_revision: 169
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/107-sdl-universal-ir-and-authority"
contract_level: 3
design_path: "docs/implementation/107-sdl-universal-ir-and-authority.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0FE05A7574A552F540BC-R166-01","REQ-0FE05A7574A552F540BC-R167-01","REQ-0FE05A7574A552F540BC-R168-01","REQ-0FE05A7574A552F540BC-R169-01"]
test_ids: ["TEST-0FE05A7574A552F540BC-R166-01","TEST-0FE05A7574A552F540BC-R167-01","TEST-0FE05A7574A552F540BC-R168-01","TEST-0FE05A7574A552F540BC-R169-01"]
referenced_requirement_ids: []
prior_document_sha256: "531f855011b181e26ca8df156b23af53681595f74233e726b04317249ff1787f"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0352de4efbdb7ae781dcec3dad0b6dc336f2231c43bd5929b19735cbc98247ae"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-0FE05A7574A552F540BC-R166-01","test":"TEST-0FE05A7574A552F540BC-R166-01","status":"NotRun"},{"requirement":"REQ-0FE05A7574A552F540BC-R167-01","test":"TEST-0FE05A7574A552F540BC-R167-01","status":"NotRun"},{"requirement":"REQ-0FE05A7574A552F540BC-R168-01","test":"TEST-0FE05A7574A552F540BC-R168-01","status":"NotRun"},{"requirement":"REQ-0FE05A7574A552F540BC-R169-01","test":"TEST-0FE05A7574A552F540BC-R169-01","status":"NotRun"}]
---

# Universal query IR, binder and authority boundaries

**Revision 053:** [Scoped design refinement](361-r053-query-implementation-handoff.md); applies only to the named candidate profiles.

**Design candidate for shared execution.** Universal does not mean all frontends have identical nulls, name resolution, multiplicity, ordering, errors, partial outputs or transaction semantics. Frontends declare semantics before lowering; unverifiable mappings fail closed. This document adds no public serialization IDs, SQL dialect compatibility claims or alternate transaction protocol.

## Frontend input versus authorized IR

| Stage | Record | Trusted decisions and owner |
|---|---|---|
| Request | Language ID/edition, explicit capability profile, SQL/SDL text or host typed request, declared parameters and scoped operation grant | Host establishes session and scope. It may not pre-approve a plan from supplied bytes. |
| Parse/lower | Bounded tree of unbound names, logical shape, typed literal syntax, parameter references, source spans, lossless/unsupported notes | Frontend owns syntax only. No raw file handles, authorization tokens supplied by parser or executable arbitrary op IDs. |
| Bind | Sealed and single-use verified typed execution/command object | Shared query binder resolves immutable object/field and type IDs, registered comparator/version, catalog/policy epochs and scoped snapshot. Model and policy contracts validate every referenced resource, projection/filter/order/side effects. |
| Plan and run | Exact plans and typed ports | Query selects proven equivalent operators; command router uses authoritative catalog/transaction/policy/CDC/migration/extension ports. A renderer never decides privileges, durability or outcome. |

A bound node carries input schema, output schema, typed expression context and result shape (ordered rows, bounded match collection, stream with terminal status, or scoped command outcome). Required context includes read/transaction mode, precision and rounding rules, comparator version, tenant/resource scope, effect classification, profile, determinism requirements, and appropriate deadline/resource ownership. Effect class is re-derived from node and authoritative metadata, never trusted from client text. For a logical read prototype use Scan, Filter, Project, OrderedLimit and Join nodes, adding typed qualified graph/retrieval/window nodes in later profiles. DDL/DCL/TCL/ADM/MIG commands are separate checked requests; don't force them into algebra. Resolve a mutation using coordinator evidence, never from a language exception.

## Semantic mapping rules

- Preserve exact arbitrary-precision scalar values and distinct canonical type tags. Decimal lexical scale is optional display metadata, not equality. Rounded results require a named declared context and status. Relation NULL, missing document field, unbound RDF variable, absent graph property and field error paths are separate until an explicit interface-specific adapter maps them. Preserve bag vs set semantics, ordered vs unspecified results, visibility and cancellation.
- All added model-specific nodes reference the relevant authority and registered semantics; one universal value system does not force graph/SPARQL paths, vector approximate recall, intervals or spatial predicates into one comparator. Approximate capabilities must be requested and report their actual mode; deterministic replay records all qualified input, policy and numeric context evidence.
- Cache only where proved safe. SDL-0 binds single-use; later cached plans require versioned eligibility keys: language/grammar/semantic contract, schema and policy epochs, function/type/comparator versions, tenant and profile plus engine capability snapshot. At execution reauthorize current session and validate scope/epochs, otherwise rebind explicitly or refuse. No accepting an externally encoded UIR as a trusted execution object; future plan exchange needs authenticated admission and validation.
- For MVCC history, resolve valid time versus recorded commit cutoff; an ambiguous wall-clock timestamp never silently substitutes “latest.” Distributed execution validates a coherent snapshot/capability fan-out, negotiated node versions, and exact ordering or aggregate reduction; no local rewrite into weaker consistency. Federated pushdown needs source semantics and scope parity or safe local residual/refusal. Protocol acknowledgements, retry identities and commit guarantees retain [existing semantics](56-terminal-outcome-and-wal-decision-format.md).

Direct source integration: existing [logical plan](../../crates/samueldb-query/src/logical_plan.contract.md), [query validation](../../crates/samueldb-query/src/validation.contract.md), [statement](../../crates/samueldb-query/src/statement.contract.md) and registered [type descriptors](../../crates/samueldb-types/src/type_descriptor.contract.md). No second binder inside either proposed language crate.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L1: Universal query IR, binder and authority boundaries | Review section |
| Does not own | L1: Universal query IR, binder and authority boundaries | Review section |
| Requirements | L18: Semantic mapping rules | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L16: literal candidate | Review context |
| Interfaces | L16: literal candidate | Review context |
| Behaviour | L22: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L22: literal candidate | Review context |
| Scalability | L16: literal candidate | Review context |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L16: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | L23: literal candidate | Review context |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L16: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [121-sdl-g1-identity-and-policy.md](121-sdl-g1-identity-and-policy.md).

**REQ-0FE05A7574A552F540BC-R166-01.** UIR lowering MUST carry the originating semantics/profile witness for operations where absence, result multiplicity or ordered boundaries differ and refuse unqualified rewrites before execution.

**TEST-0FE05A7574A552F540BC-R166-01 (NotRun; verifies REQ-0FE05A7574A552F540BC-R166-01).** NotRun: A G1 graph Missing property and SQL NULL cannot be combined by a shared normalized null-test rewrite without separately proved semantic parity.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Syntax yields inert surface only. Established binding owner maps an independently checked supported request into existing typed one-shot Q0 shape, no new UIR node or execution path. For candidate SDL0 map case-sensitive named inputs to contiguous internal Q0 slots by first lexical occurrence; repeated name reuses slot, missing/extra refused. SQL0 numbered conventions remain separate.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md).

**REQ-0FE05A7574A552F540BC-R167-01.** Lowering MUST preserve exact values, projection order, original source spans and fully bound input set, never providing authority.

**TEST-0FE05A7574A552F540BC-R167-01 (NotRun; verifies REQ-0FE05A7574A552F540BC-R167-01).** NotRun: References $A twice and $a once map to slots [A,a]. Extra $X, missing $a or same-named relation in foreign Book fails before scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Freeze mapping in independent binder and host: inert selected syntax and neutral exact literal/source roles, pinned original borrowed Read, contributor-neutral request shape, then owning Q0 transfer only. No second staged output or activation. Caller source names/positions stay available for diagnostics but are not authority or object IDs.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [lowering.contract.md](../../crates/languages/samueldb-sdl/src/lowering.contract.md).

**REQ-0FE05A7574A552F540BC-R168-01.** Bridge MUST hold when the exact carrier/selector/host relationship is unproved and never infer access, rebind to another snapshot or relax exact parameter roles.

**TEST-0FE05A7574A552F540BC-R168-01 (NotRun; verifies REQ-0FE05A7574A552F540BC-R168-01).** NotRun: Pin two snapshots with matching display name for different objects. Change later alias while binding earlier request; only original authorized ID may qualify, else refuse before scan; no dialect fallback.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Candidate SDL-0 edition 0.1 → local G1-V-Q0 only. Existing native Q0, SQL0 bridge, wider SDL design and dependency graph unchanged. No runtime admission or result qualification claimed.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [frontend.contract.md](../../crates/languages/samueldb-language-api/src/frontend.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md).

**REQ-0FE05A7574A552F540BC-R169-01.** MUST accept only host-forwarded contributor-neutral inert shape and exactly one owner-qualified typed RelationID descriptor capability on the same borrowed Q0 read. Compare bare ASCII-folded identifier spelling or exact backtick-quoted bytes only after descriptor admission. Never enumerate, rebind by name, or trust client IDs or external UIR. Hold bridge if existing authorized owner port cannot supply this descriptor without a new lookup surface or dependency.

**TEST-0FE05A7574A552F540BC-R169-01 (NotRun; verifies REQ-0FE05A7574A552F540BC-R169-01).** NotRun: Capability contains exact relation foo (Book A, pinned S1). FROM FOO admits name match, but FROM backtick Foo and an absent quoted spelling produce indistinguishable scoped refusal with no metadata discovery even if Book B or S2 has that relation.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
