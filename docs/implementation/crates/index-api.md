---
document_id: "SDB-DOC-0972EF12C3F3589F3B83"
title: "Implementation contract: samueldb-index-api"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "index-api"
contract_level: 2
design_path: "docs/implementation/crates/index-api.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["types","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-0972EF12C3F3589F3B83-R153-01","REQ-0972EF12C3F3589F3B83-R153-02","REQ-0972EF12C3F3589F3B83-R196-01"]
test_ids: ["TEST-0972EF12C3F3589F3B83-EFF5EF978D","TEST-0972EF12C3F3589F3B83-R153-01","TEST-0972EF12C3F3589F3B83-R153-02","TEST-0972EF12C3F3589F3B83-R196-01"]
referenced_requirement_ids: ["F18","F46"]
prior_document_sha256: "2e12fadc598878a51a1ea96aad6039bc1d23e3e4ca2431c9f8b24787983853ef"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d6ad84feaa262d0a9fc27539098399909e9177cf1ca14e64b7f1af6a74255656"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"],"dependency":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"],"failure":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"],"verification":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-0972EF12C3F3589F3B83-R153-01","test":"TEST-0972EF12C3F3589F3B83-R153-01","status":"NotRun"},{"requirement":"REQ-0972EF12C3F3589F3B83-R153-02","test":"TEST-0972EF12C3F3589F3B83-R153-02","status":"NotRun"},{"requirement":"REQ-0972EF12C3F3589F3B83-R196-01","test":"TEST-0972EF12C3F3589F3B83-R196-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
---

# Implementation contract: samueldb-index-api

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** IndexPort,IndexDescriptor,ShadowBuild,ActiveIndex.
**Behavior:** Authorize query elsewhere; expose comparator/snapshot eligibility, stage/build/verify/activate and seeking typed candidates.
**Allowed direct internal dependencies:** [types](types.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F18](../FEATURE-REGISTER.md#f18), [F46](../FEATURE-REGISTER.md#f46).
**Authority contracts:** [07-query-runtime-and-indexes](../07-query-runtime-and-indexes.md).

## Acceptance and failure handling
Build not visible until qualified compare-and-set. Reject stale comparator and unavailable profile.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-index-api/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-index-api/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-index-api/src/index.rs` | **index:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-index-api/src/index_provider.rs` | **index provider:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-index-api/src/index_descriptor.rs` | **index descriptor:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-index-api/src/index_key.rs` | **index key:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-index-api/src/index_scan.rs` | **index scan:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-index-api/src/index_error.rs` | **index error:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L13: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: Implementation contract: samueldb-index-api | Review section |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | L13: literal candidate | Review context |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L13: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L1: Implementation contract: samueldb-index-api | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-0972EF12C3F3589F3B83-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `types`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** IndexPort,IndexDescriptor,ShadowBuild,ActiveIndex.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** IndexPort,IndexDescriptor,ShadowBuild,ActiveIndex.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Build not visible until qualified compare-and-set. Reject stale comparator and unavailable profile.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Build not visible until qualified compare-and-set. Reject stale comparator and unavailable profile.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

IndexPort, IndexDescriptor, ShadowBuild and ActiveIndex as abstract typed ports; query owner decides visibility and final result.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../07-query-runtime-and-indexes.md) · [lib.contract.md](../../../crates/samueldb-index-api/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-0972EF12C3F3589F3B83-R153-01.** Owner MUST keep provider eligibility evidence distinct from logical result completeness.

**TEST-0972EF12C3F3589F3B83-R153-01 (NotRun; verifies REQ-0972EF12C3F3589F3B83-R153-01).** NotRun — Integration returns full candidate list for cut 80 but one row is revoked; query refinement rejects row, API cannot certify final result.

**REQ-0972EF12C3F3589F3B83-R153-02.** Owner MUST retain prior pinned descriptors through qualified atomic generation switch.

**TEST-0972EF12C3F3589F3B83-R153-02 (NotRun; verifies REQ-0972EF12C3F3589F3B83-R153-02).** NotRun — Build and verify shadow G7, activate against expected G6; prior G6 cursor remains pinned and new admissions use G7 only.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

Five independent complete original-fixture index candidate scopes: Btree, Hash, Inverted, Spatial, Vector; each real family algorithm and static common API admission/coverage. IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [index.contract.md](../../../crates/samueldb-index-api/src/index.contract.md) · [index_descriptor.contract.md](../../../crates/samueldb-index-api/src/index_descriptor.contract.md) · [index_error.contract.md](../../../crates/samueldb-index-api/src/index_error.contract.md) · [index_key.contract.md](../../../crates/samueldb-index-api/src/index_key.contract.md) · [index_provider.contract.md](../../../crates/samueldb-index-api/src/index_provider.contract.md) · [index_scan.contract.md](../../../crates/samueldb-index-api/src/index_scan.contract.md) · [lib.contract.md](../../../crates/samueldb-index-api/src/lib.contract.md) · [index-btree.md](index-btree.md) · [index-hash.md](index-hash.md) · [index-inverted.md](index-inverted.md) · [index-spatial.md](index-spatial.md) · [index-vector.md](index-vector.md).

**REQ-0972EF12C3F3589F3B83-R196-01.** Fixture index owner MUST preserve separate local selectors, no live provider, public active-index or commit inference.

**TEST-0972EF12C3F3589F3B83-R196-01 (NotRun; verifies REQ-0972EF12C3F3589F3B83-R196-01).** Verify distinct 63- or 79-role closure and all named IX fixtures with independently closed inventory; actual Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
