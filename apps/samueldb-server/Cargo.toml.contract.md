---
document_id: "SDB-DOC-45C8C9BBA24FA3433837"
title: "Build contract: apps/samueldb-server/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "apps/samueldb-server/Cargo.toml"
contract_level: 4
design_path: "apps/samueldb-server/Cargo.toml.contract.md"
implementation_path: "apps/samueldb-server/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-45C8C9BBA24FA3433837-074848E0F6","REQ-45C8C9BBA24FA3433837-DEB313FDFD","REQ-45C8C9BBA24FA3433837-5D5D127903","REQ-45C8C9BBA24FA3433837-115803FCBB","REQ-45C8C9BBA24FA3433837-BF4BC8F06B","REQ-45C8C9BBA24FA3433837-8105E7E390","REQ-45C8C9BBA24FA3433837-6B83857F5C","REQ-45C8C9BBA24FA3433837-R154-01","REQ-45C8C9BBA24FA3433837-R154-02","REQ-45C8C9BBA24FA3433837-R196-01","REQ-45C8C9BBA24FA3433837-R237-01"]
test_ids: ["TEST-45C8C9BBA24FA3433837-DFAA566E25","TEST-45C8C9BBA24FA3433837-R154-01","TEST-45C8C9BBA24FA3433837-R154-02","TEST-45C8C9BBA24FA3433837-R196-01","TEST-45C8C9BBA24FA3433837-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "0f92d30017c32f8736ec6bdbdda26c289c841046886b8a45c02dad9d70f06978"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "335ae3df1b79580e025cb5caca2c863b573d135d29730968cf06257947be1f20"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-45C8C9BBA24FA3433837-074848E0F6","REQ-45C8C9BBA24FA3433837-DEB313FDFD"],"requirements":["REQ-45C8C9BBA24FA3433837-5D5D127903","REQ-45C8C9BBA24FA3433837-115803FCBB"],"dependency":["REQ-45C8C9BBA24FA3433837-074848E0F6","REQ-45C8C9BBA24FA3433837-DEB313FDFD"],"failure":["REQ-45C8C9BBA24FA3433837-8105E7E390","REQ-45C8C9BBA24FA3433837-6B83857F5C"],"verification":["TEST-45C8C9BBA24FA3433837-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-45C8C9BBA24FA3433837-R154-01","test":"TEST-45C8C9BBA24FA3433837-R154-01","status":"NotRun"},{"requirement":"REQ-45C8C9BBA24FA3433837-R154-02","test":"TEST-45C8C9BBA24FA3433837-R154-02","status":"NotRun"},{"requirement":"REQ-45C8C9BBA24FA3433837-R196-01","test":"TEST-45C8C9BBA24FA3433837-R196-01","status":"NotRun"},{"requirement":"REQ-45C8C9BBA24FA3433837-R237-01","test":"TEST-45C8C9BBA24FA3433837-R237-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun."}
---

# Ownership

This file owns the future manifest at `apps/samueldb-server/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Validated profile, trusted host, data root and transport grants → service lifecycle. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed apps/samueldb-server target + profile activation
   ↓
apps/samueldb-server/Cargo.toml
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

**Proposed, NotRun:** TARGET-APPS-SAMUELDB-SERVER-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Validated profile, trusted host, data root and transport grants → service lifecycle. TARGET-APPS-SAMUELDB-SERVER-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-APPS-SAMUELDB-SERVER-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| Data model | L33: literal candidate | Review context |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: Integration | Review section |
| Concurrency | L33: literal candidate | Review context |
| Scalability | L27: Scalability | Review section |
| Determinism | L31: Determinism | Review section |
| Resource safety | L35: Resource safety | Review section |
| Security | L37: literal candidate | Review context |
| Errors | L39: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L43: Serialization | Review section |
| Compatibility | L3: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L47: Testing | Review section |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L35: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-45C8C9BBA24FA3433837-074848E0F6 | 1 | requirement_group |
| REQ-45C8C9BBA24FA3433837-DEB313FDFD | 5 | requirement_group |
| REQ-45C8C9BBA24FA3433837-5D5D127903 | 9 | requirement_group |
| REQ-45C8C9BBA24FA3433837-115803FCBB | 15 | requirement_group |
| REQ-45C8C9BBA24FA3433837-BF4BC8F06B | 35 | requirement_group |
| REQ-45C8C9BBA24FA3433837-8105E7E390 | 39 | requirement_group |
| REQ-45C8C9BBA24FA3433837-6B83857F5C | 43 | requirement_group |
| TEST-45C8C9BBA24FA3433837-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `apps/samueldb-server/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Validated profile, trusted host, data root and transport grants → service lifecycle. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-45C8C9BBA24FA3433837-074848E0F6, REQ-45C8C9BBA24FA3433837-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-45C8C9BBA24FA3433837-5D5D127903, REQ-45C8C9BBA24FA3433837-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `apps/samueldb-server/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Validated profile, trusted host, data root and transport grants → service lifecycle. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-45C8C9BBA24FA3433837-074848E0F6, REQ-45C8C9BBA24FA3433837-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-45C8C9BBA24FA3433837-8105E7E390, REQ-45C8C9BBA24FA3433837-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-APPS-SAMUELDB-SERVER-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Validated profile, trusted host, data root and transport grants → service lifecycle. TARGET-APPS-SAMUELDB-SERVER-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-APPS-SAMUELDB-SERVER-03: compare independent target evidence after an altered  […]; existing IDs TEST-45C8C9BBA24FA3433837-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-45C8C9BBA24FA3433837-5D5D127903, REQ-45C8C9BBA24FA3433837-115803FCBB and existing verification identifiers TEST-45C8C9BBA24FA3433837-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected qualified service lifecycle app manifest plan, no runtime guarantee.

Controlling and related design paths: [main.contract.md](src/main.contract.md).

### Normative behaviour and paired acceptance

**REQ-45C8C9BBA24FA3433837-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this qualified service lifecycle app package; no private bypass.

**TEST-45C8C9BBA24FA3433837-R154-01 (NotRun; verifies REQ-45C8C9BBA24FA3433837-R154-01).** NotRun: Propose direct storage-native implementation dependency to bypass recovery absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-45C8C9BBA24FA3433837-R154-02.** MUST preserve narrow target semantics: private/unready service target must not activate a weaker listener; refuse unsupported cells instead of expanding defaults.

**TEST-45C8C9BBA24FA3433837-R154-02 (NotRun; verifies REQ-45C8C9BBA24FA3433837-R154-02).** NotRun: Build a proposed target matrix with unqualified transport; mark that cell excluded rather than enabling workspace-wide transport.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

SERVER-LOCAL1 is a separate proposed default-off actual local service composition on existing apps/samueldb-server/src/main.rs binary target samueldb-server, package proposed samueldb-server-app (distinct from owner library samueldb-server). Explicit compile selector server-local1-reference only; no automatic feature union with server-life0-reference, W1-HELLO-CODEC0, W1-INERT0, W1-HSSTEP0, TLS, G2/ID1, Q0 or protected runtime. App direct normal edges exactly server (server-local1-reference), core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security (each g1-v defaults off), identical approved host-owner factory basis as existing embedded example plus explicit Server edge. Core/registry/resource/error serve vetted admission/scope/budget, transaction/storage-memory provide actual injected owner adapter/provider, types/numeric/model/schema provide actual exact declaration/key/value/read carriers, security provides approved synthetic local principal/policy. App has no direct encoding, platform, WAL, protocol, query or other storage edge. Server library selects exactly lib.rs, server.rs, admission.rs, request.rs, shutdown.rs, only Core/g1-v and Error/g1-v direct normal edges within existing owner ceiling. Core supplies existing Resource RequestGrant identity via Core re-export; no new Resource edge or duplicate authority. Included Server branch statically receives already admitted core generic DatabaseHandle, delegates read End and close, does not import concrete types, transaction, security, storage or listener. All inherited sixteen G1-V native owner packages use exactly Rev156 graph + Rev157 selected source roles (135 normal library roles, excluding 9 verification-only testkit); no direct dev/external/build/proc-macro dependencies; normal/test private same-source tests only. Native x86_64-unknown-linux-gnu, Rust/Cargo1.97.1 proposed, edition2021/resolver2; exact source closure 135+5+1=141 roles. No embedded example, no executable transport, no paths, no actual build. Existing host and prior selector preserved, no active manifest/lock/runtime.
No unqualified binary target or implicit startup under default features; exact normal invocation --local-reference is not a publicly exposed production service. Source/main.rs only plus selected owner closure.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [368-r054-first-server-handoff.md](../../docs/implementation/368-r054-first-server-handoff.md) · [main.contract.md](src/main.contract.md) · [server.md](../../docs/implementation/crates/server.md) · [Cargo.toml.contract.md](../../crates/samueldb-server/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-server/src/lib.contract.md) · [server.contract.md](../../crates/samueldb-server/src/server.contract.md) · [admission.contract.md](../../crates/samueldb-server/src/admission.contract.md) · [request.contract.md](../../crates/samueldb-server/src/request.contract.md) · [shutdown.contract.md](../../crates/samueldb-server/src/shutdown.contract.md).

**REQ-45C8C9BBA24FA3433837-R196-01.** Standalone app manifest MUST select this exact native local composition binary and explicit owner graph only, not combine it with any network/server-model/default selector.

**TEST-45C8C9BBA24FA3433837-R196-01 (NotRun; verifies REQ-45C8C9BBA24FA3433837-R196-01).** SL1-05: selector selects exactly 141 planned role paths, no testkit/Protocol/listener/external/build edges; wrong args refuse before factory. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Approved minimal local fixture host graph and selected implementation

Owner-approved Rev237 minimal host graph correction adds Platform/g1-v and StorageApi/g1-v direct optional normal edges only to this default-off server-local1-reference binary; both already inherited in approved native G1-V closure and used for actual owner factory qualification. Exact prior 11 edges plus these two, no external/dev/build edge or transport. No change to actual Server library normal scope.

**REQ-45C8C9BBA24FA3433837-R237-01.** Preserve exact owner-approved local fixture scope, first-party host-only dependency correction, and fail-closed runtime boundary.

**TEST-45C8C9BBA24FA3433837-R237-01 (NotRun contract register; verifies REQ-45C8C9BBA24FA3433837-R237-01).** Independently reproduce the exact native selected fixture and graph checks; local evidence is recorded separately. No production or hosted activation follows.
