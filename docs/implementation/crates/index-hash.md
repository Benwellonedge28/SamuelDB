---
document_id: "SDB-DOC-12B2840B3504FF9BEB5B"
title: "Implementation contract: samueldb-index-hash"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "index-hash"
contract_level: 2
design_path: "docs/implementation/crates/index-hash.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["index-api","types","encoding","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-12B2840B3504FF9BEB5B-R153-01","REQ-12B2840B3504FF9BEB5B-R153-02","REQ-12B2840B3504FF9BEB5B-R196-01"]
test_ids: ["TEST-12B2840B3504FF9BEB5B-EFF5EF978D","TEST-12B2840B3504FF9BEB5B-R153-01","TEST-12B2840B3504FF9BEB5B-R153-02","TEST-12B2840B3504FF9BEB5B-R196-01"]
referenced_requirement_ids: ["F18"]
prior_document_sha256: "51cd45a93467da177ce1daf963c942bca0eb0c5905406487a8c8afcd98aff2da"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a53f130b57cdc8c5541d92ac4ce2a5c587536db1d84803900944ec99357a4138"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-12B2840B3504FF9BEB5B-EFF5EF978D"],"dependency":["TEST-12B2840B3504FF9BEB5B-EFF5EF978D"],"failure":["TEST-12B2840B3504FF9BEB5B-EFF5EF978D"],"verification":["TEST-12B2840B3504FF9BEB5B-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-12B2840B3504FF9BEB5B-R153-01","test":"TEST-12B2840B3504FF9BEB5B-R153-01","status":"NotRun"},{"requirement":"REQ-12B2840B3504FF9BEB5B-R153-02","test":"TEST-12B2840B3504FF9BEB5B-R153-02","status":"NotRun"},{"requirement":"REQ-12B2840B3504FF9BEB5B-R196-01","test":"TEST-12B2840B3504FF9BEB5B-R196-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
---

# Implementation contract: samueldb-index-hash

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** EqualityIndex,BucketDigest,CandidateSet.
**Behavior:** Hash canonical key bytes, then verify typed equality; updates staged with transaction.
**Allowed direct internal dependencies:** [index-api](index-api.md), [types](types.md), [encoding](encoding.md), [resource](resource.md), [error](error.md).
**Feature work:** [F18](../FEATURE-REGISTER.md#f18).
**Authority contracts:** [07-query-runtime-and-indexes](../07-query-runtime-and-indexes.md).

## Acceptance and failure handling
Deliberate digest collision oracle returns correct candidates, persistence never overrides row.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-index-hash/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-index-hash/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L8: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L1: Implementation contract: samueldb-index-hash | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-12B2840B3504FF9BEB5B-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `index-api`, `types`, `encoding`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** EqualityIndex,BucketDigest,CandidateSet.; existing IDs TEST-12B2840B3504FF9BEB5B-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** EqualityIndex,BucketDigest,CandidateSet.; existing IDs TEST-12B2840B3504FF9BEB5B-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Deliberate digest collision oracle returns correct candidates, persistence never overrides row.; existing IDs TEST-12B2840B3504FF9BEB5B-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Deliberate digest collision oracle returns correct candidates, persistence never overrides row.; existing IDs TEST-12B2840B3504FF9BEB5B-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

EqualityIndex, bucket digest and scoped candidates; transaction owner authorizes publication.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../07-query-runtime-and-indexes.md) · [lib.contract.md](../../../crates/samueldb-index-hash/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-12B2840B3504FF9BEB5B-R153-01.** Hash index generation qualification MUST preserve canonical equality semantics despite digest collision.

**TEST-12B2840B3504FF9BEB5B-R153-01 (NotRun; verifies REQ-12B2840B3504FF9BEB5B-R153-01).** NotRun — Use test digest with Text("2") and Int(2) collisions; typed lookup for Text returns only Text candidates.

**REQ-12B2840B3504FF9BEB5B-R153-02.** Owner MUST gate staged index changes on transaction-authorized generation, not local bucket persistence alone.

**TEST-12B2840B3504FF9BEB5B-R153-02 (NotRun; verifies REQ-12B2840B3504FF9BEB5B-R153-02).** NotRun — Stage deletion in shadow bucket then interrupt owner commit; old admitted equality view remains unchanged.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

IX-HASH-F1 local owner chooses hash positive immutable synthetic construction/query; family leaf specifies exact key/operation, proof and complete candidate order; not physical provider or live update/cutover. IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [lib.contract.md](../../../crates/samueldb-index-hash/src/lib.contract.md) · [index-api.md](index-api.md) · [Cargo.toml.contract.md](../../../crates/samueldb-index-hash/Cargo.toml.contract.md) · [index_descriptor.contract.md](../../../crates/samueldb-index-api/src/index_descriptor.contract.md).

**REQ-12B2840B3504FF9BEB5B-R196-01.** IX-HASH-F1 owner contract MUST keep exact family algorithm separate from public provider activation and all other selectors.

**TEST-12B2840B3504FF9BEB5B-R196-01 (NotRun; verifies REQ-12B2840B3504FF9BEB5B-R196-01).** IH01 same length Text ab/ba have equal Sum64 because same frame header and same octet sum; collision lookup ab returns only ab rows, all retained; range unsupported. Owner additionally checks fixture coverage with no active publication. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
