---
document_id: "SDB-DOC-2B0F2E971C90C832696C"
title: "Build contract: examples/document/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "examples/document/Cargo.toml"
contract_level: 4
design_path: "examples/document/Cargo.toml.contract.md"
implementation_path: "examples/document/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2B0F2E971C90C832696C-074848E0F6","REQ-2B0F2E971C90C832696C-DEB313FDFD","REQ-2B0F2E971C90C832696C-5D5D127903","REQ-2B0F2E971C90C832696C-115803FCBB","REQ-2B0F2E971C90C832696C-BF4BC8F06B","REQ-2B0F2E971C90C832696C-8105E7E390","REQ-2B0F2E971C90C832696C-6B83857F5C","REQ-2B0F2E971C90C832696C-R154-01","REQ-2B0F2E971C90C832696C-R154-02","REQ-2B0F2E971C90C832696C-R197-01"]
test_ids: ["TEST-2B0F2E971C90C832696C-DFAA566E25","TEST-2B0F2E971C90C832696C-R154-01","TEST-2B0F2E971C90C832696C-R154-02","TEST-2B0F2E971C90C832696C-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "a9dcfdf4deeb1fcdd206d439c330ab65b55193c9c18620dd188f521d52495a32"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b49153cce8eb43847d8725c9dc7b7c1f13d45adf545b412a6ae467ae514d3bc1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-2B0F2E971C90C832696C-074848E0F6","REQ-2B0F2E971C90C832696C-DEB313FDFD"],"requirements":["REQ-2B0F2E971C90C832696C-5D5D127903","REQ-2B0F2E971C90C832696C-115803FCBB"],"dependency":["REQ-2B0F2E971C90C832696C-074848E0F6","REQ-2B0F2E971C90C832696C-DEB313FDFD"],"failure":["REQ-2B0F2E971C90C832696C-8105E7E390","REQ-2B0F2E971C90C832696C-6B83857F5C"],"verification":["TEST-2B0F2E971C90C832696C-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-2B0F2E971C90C832696C-R154-01","test":"TEST-2B0F2E971C90C832696C-R154-01","status":"NotRun"},{"requirement":"REQ-2B0F2E971C90C832696C-R154-02","test":"TEST-2B0F2E971C90C832696C-R154-02","status":"NotRun"},{"requirement":"REQ-2B0F2E971C90C832696C-R197-01","test":"TEST-2B0F2E971C90C832696C-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual document storage, query/Model path authority, protected/access policy and atomic patch remain outside example scope."}
---

# Ownership

This file owns the future manifest at `examples/document/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Typed document mode fixture: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/document target + profile activation
   ↓
examples/document/Cargo.toml
   ↓
locked target build and named acceptance fixture
```

[Workspace activation](../../docs/implementation/327-r048-workspace-activation-and-authority.md) and [build closure](../../docs/ci-cd/BUILD.md) control admission.

# Scalability

No semantic limit is imposed on qualified workloads, clients or test cases. Bound each actual build and case by a recorded budget, preserving a distinct incomplete result when limits prevent coverage.

# Determinism

Freeze exact target/profile, features, compiler, lock and fixture identity. Record independently the activated dependencies and output evidence; a different host or default feature set is a new evidence cell.

# Resource safety

Isolate build artifacts and inputs; use no production dataset or credentials. Include test, macro, host and generated units in Safe Rust evidence. Cancelled or failed work does not publish a release artifact.

# Errors

Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.

# Serialization

Cargo TOML selects package/target inputs; keep runtime data and protocol representation in their owners. Record manifest/lock hashes and resolved dependency evidence; do not serialize actual secrets or user data into build metadata.

# Testing

**Proposed, NotRun:** TARGET-EXAMPLES-DOCUMENT-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Typed document mode fixture: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-DOCUMENT-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-DOCUMENT-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L5: Does not own | Review section |
| Requirements | L9: Invariants | Review section |
| Invariants | L9: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | L15: Integration | Review section |
| Concurrency | L33: literal candidate | Review context |
| Scalability | L27: Scalability | Review section |
| Determinism | L31: Determinism | Review section |
| Resource safety | L35: Resource safety | Review section |
| Security | L37: literal candidate | Review context |
| Errors | L39: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L43: Serialization | Review section |
| Compatibility | L12: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L47: Testing | Review section |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L35: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2B0F2E971C90C832696C-074848E0F6 | 1 | requirement_group |
| REQ-2B0F2E971C90C832696C-DEB313FDFD | 5 | requirement_group |
| REQ-2B0F2E971C90C832696C-5D5D127903 | 9 | requirement_group |
| REQ-2B0F2E971C90C832696C-115803FCBB | 15 | requirement_group |
| REQ-2B0F2E971C90C832696C-BF4BC8F06B | 35 | requirement_group |
| REQ-2B0F2E971C90C832696C-8105E7E390 | 39 | requirement_group |
| REQ-2B0F2E971C90C832696C-6B83857F5C | 43 | requirement_group |
| TEST-2B0F2E971C90C832696C-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `examples/document/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Typed document mode fixture: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-2B0F2E971C90C832696C-074848E0F6, REQ-2B0F2E971C90C832696C-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-2B0F2E971C90C832696C-5D5D127903, REQ-2B0F2E971C90C832696C-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `examples/document/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Typed document mode fixture: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-2B0F2E971C90C832696C-074848E0F6, REQ-2B0F2E971C90C832696C-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-2B0F2E971C90C832696C-8105E7E390, REQ-2B0F2E971C90C832696C-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-EXAMPLES-DOCUMENT-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Typed document mode fixture: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-DOCUMENT-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-DOCUMENT-03: compare […]; existing IDs TEST-2B0F2E971C90C832696C-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2B0F2E971C90C832696C-5D5D127903, REQ-2B0F2E971C90C832696C-115803FCBB and existing verification identifiers TEST-2B0F2E971C90C832696C-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected typed document example manifest plan, no runtime guarantee.

Controlling and related design paths: [main.contract.md](src/main.contract.md).

### Normative behaviour and paired acceptance

**REQ-2B0F2E971C90C832696C-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this typed document example package; no private bypass.

**TEST-2B0F2E971C90C832696C-R154-01 (NotRun; verifies REQ-2B0F2E971C90C832696C-R154-01).** NotRun: Propose private document storage mutator for patch success absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-2B0F2E971C90C832696C-R154-02.** MUST preserve narrow target semantics: read-only document profile independently of qualified patch; refuse unsupported cells instead of expanding defaults.

**TEST-2B0F2E971C90C832696C-R154-02 (NotRun; verifies REQ-2B0F2E971C90C832696C-R154-02).** NotRun: Select document-read example target with no patch profile; verify patch remains excluded without broad workspace features.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 197 — Candidate design closure

Proposed separate existing example package samueldb-example-document, binary document at src/main.rs only; native x86_64-unknown-linux-gnu edition2021 resolver2, default-off isolated doc1-carrier-example selector forwards types/doc1-typed and core/g1-v, numeric/g1-v, registry/g1-v, resource/g1-v, error/g1-v, exactly these six normal direct edges, zero dev/build/external edges and no provider. Types inherits exact approved 12+46 source closure; other edges only already selected dependencies within it. One new example source role over inherited library graph and no runtime reverse path, no Model path/patch, no ordinary Value recursive type. Fixture caller explicitly admits synthetic local resource/scope through existing Core/Registry/Resource interfaces, binds original owner descriptor, never manufactures grant.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [main.contract.md](src/main.contract.md).

**REQ-2B0F2E971C90C832696C-R197-01.** Document example manifest MUST select sole document binary and exact six declared owner edges, no Model/Query/Storage/provider or testkit route.

**TEST-2B0F2E971C90C832696C-R197-01 (NotRun; verifies REQ-2B0F2E971C90C832696C-R197-01).** NotRun: compare samueldb-example-document src/main.rs target and exact Types doc1-typed + Core/Numeric/Registry/Resource/Error g1-v normal edges against approved carrier closure; inject Model→runtime or testkit edge and reject this example selection.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual document storage, query/Model path authority, protected/access policy and atomic patch remain outside example scope..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — exact selected native implementation handoff

Exact approved DOC1 typed carrier host manifest: direct Types DOC1-TYPED and Core/Numeric/Registry/Resource/Error G1-V; default-off one named binary, no dev/build edges.

**REQ-R237-EXAMPLES-DOCUMENT-CARGO-TOML-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-EXAMPLES-DOCUMENT-CARGO-TOML-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
