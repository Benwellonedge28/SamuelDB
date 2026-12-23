---
document_id: "SDB-DOC-52820F3C2E78EC6D6602"
title: "Build contract: apps/samueldb-admin/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "apps/samueldb-admin/Cargo.toml"
contract_level: 4
design_path: "apps/samueldb-admin/Cargo.toml.contract.md"
implementation_path: "apps/samueldb-admin/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-52820F3C2E78EC6D6602-074848E0F6","REQ-52820F3C2E78EC6D6602-DEB313FDFD","REQ-52820F3C2E78EC6D6602-5D5D127903","REQ-52820F3C2E78EC6D6602-115803FCBB","REQ-52820F3C2E78EC6D6602-BF4BC8F06B","REQ-52820F3C2E78EC6D6602-8105E7E390","REQ-52820F3C2E78EC6D6602-6B83857F5C","REQ-52820F3C2E78EC6D6602-R154-01","REQ-52820F3C2E78EC6D6602-R154-02","REQ-52820F3C2E78EC6D6602-R196-01","REQ-52820F3C2E78EC6D6602-R235-01"]
test_ids: ["TEST-52820F3C2E78EC6D6602-DFAA566E25","TEST-52820F3C2E78EC6D6602-R154-01","TEST-52820F3C2E78EC6D6602-R154-02","TEST-52820F3C2E78EC6D6602-R196-01","TEST-52820F3C2E78EC6D6602-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "54c415afd13240d4f9c5f05389b542a12f97a9e6eef075fbeb6bcd646a46990f"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "633941036a097f8e947d0514d699c4f0d92945999dccf3aa440353bc42ae558e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-52820F3C2E78EC6D6602-074848E0F6","REQ-52820F3C2E78EC6D6602-DEB313FDFD"],"requirements":["REQ-52820F3C2E78EC6D6602-5D5D127903","REQ-52820F3C2E78EC6D6602-115803FCBB"],"dependency":["REQ-52820F3C2E78EC6D6602-074848E0F6","REQ-52820F3C2E78EC6D6602-DEB313FDFD"],"failure":["REQ-52820F3C2E78EC6D6602-8105E7E390","REQ-52820F3C2E78EC6D6602-6B83857F5C"],"verification":["TEST-52820F3C2E78EC6D6602-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-52820F3C2E78EC6D6602-R154-01","test":"TEST-52820F3C2E78EC6D6602-R154-01","status":"NotRun"},{"requirement":"REQ-52820F3C2E78EC6D6602-R154-02","test":"TEST-52820F3C2E78EC6D6602-R154-02","status":"NotRun"},{"requirement":"REQ-52820F3C2E78EC6D6602-R196-01","test":"TEST-52820F3C2E78EC6D6602-R196-01","status":"NotRun"},{"requirement":"REQ-52820F3C2E78EC6D6602-R235-01","test":"TEST-52820F3C2E78EC6D6602-R235-01","status":"NotRun"}]
r196_review: {"disposition":"ADM0-WORKFLOW-PLAN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Ownership

This file owns the future manifest at `apps/samueldb-admin/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Scoped command request and effective operator profile → preview/result/outcome receipt. Design only. [main.contract.md](src/main.contract.md), [workflow_runner.contract.md](src/workflow_runner.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed apps/samueldb-admin target + profile activation
   ↓
apps/samueldb-admin/Cargo.toml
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

**Proposed, NotRun:** TARGET-APPS-SAMUELDB-ADMIN-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Scoped command request and effective operator profile → preview/result/outcome receipt. TARGET-APPS-SAMUELDB-ADMIN-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-APPS-SAMUELDB-ADMIN-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| Interfaces | L3: literal candidate | Review context |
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
| Observability | L3: literal candidate | Review context |
| Testing | L47: Testing | Review section |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L35: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-52820F3C2E78EC6D6602-074848E0F6 | 1 | requirement_group |
| REQ-52820F3C2E78EC6D6602-DEB313FDFD | 5 | requirement_group |
| REQ-52820F3C2E78EC6D6602-5D5D127903 | 9 | requirement_group |
| REQ-52820F3C2E78EC6D6602-115803FCBB | 15 | requirement_group |
| REQ-52820F3C2E78EC6D6602-BF4BC8F06B | 35 | requirement_group |
| REQ-52820F3C2E78EC6D6602-8105E7E390 | 39 | requirement_group |
| REQ-52820F3C2E78EC6D6602-6B83857F5C | 43 | requirement_group |
| TEST-52820F3C2E78EC6D6602-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `apps/samueldb-admin/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Scoped command request and effective operator profile → preview/result/outcome receipt. Design only. [main.contract.md](src/main.contract.md), [workflow_runner.contract.md](src/workflow_runner.contract.md); existing IDs REQ-52820F3C2E78EC6D6602-074848E0F6, REQ-52820F3C2E78EC6D6602-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-52820F3C2E78EC6D6602-5D5D127903, REQ-52820F3C2E78EC6D6602-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `apps/samueldb-admin/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Scoped command request and effective operator profile → preview/result/outcome receipt. Design only. [main.contract.md](src/main.contract.md), [workflow_runner.contract.md](src/workflow_runner.contract.md); existing IDs REQ-52820F3C2E78EC6D6602-074848E0F6, REQ-52820F3C2E78EC6D6602-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-52820F3C2E78EC6D6602-8105E7E390, REQ-52820F3C2E78EC6D6602-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-APPS-SAMUELDB-ADMIN-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Scoped command request and effective operator profile → preview/result/outcome receipt. TARGET-APPS-SAMUELDB-ADMIN-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-APPS-SAMUELDB-ADMIN-03: compare independent target evidence after an altered  […]; existing IDs TEST-52820F3C2E78EC6D6602-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-52820F3C2E78EC6D6602-5D5D127903, REQ-52820F3C2E78EC6D6602-115803FCBB and existing verification identifiers TEST-52820F3C2E78EC6D6602-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected scoped operator command app manifest plan, no runtime guarantee.

Controlling and related design paths: [main.contract.md](src/main.contract.md) · [workflow_runner.contract.md](src/workflow_runner.contract.md).

### Normative behaviour and paired acceptance

**REQ-52820F3C2E78EC6D6602-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this scoped operator command app package; no private bypass.

**TEST-52820F3C2E78EC6D6602-R154-01 (NotRun; verifies REQ-52820F3C2E78EC6D6602-R154-01).** NotRun: Propose direct WAL mutation dependency for command apply absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-52820F3C2E78EC6D6602-R154-02.** MUST preserve narrow target semantics: preview-only operator profile must not enable an apply writer; refuse unsupported cells instead of expanding defaults.

**TEST-52820F3C2E78EC6D6602-R154-02 (NotRun; verifies REQ-52820F3C2E78EC6D6602-R154-02).** NotRun: Install recorded preview profile, inspect selected targets and verify no apply writer selected.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

### ADM0-WORKFLOW-PLAN sterile offline preview of next workflow transition

Existing admin application and workflow runner own current step/lease/receipt adaptation. Select a standalone read-only preview executable for exact fixed local workflow state; actual authenticated job state, durable cursor/outbox, CLI apply and current tenant authority separately gated. Typed WorkflowInput {job:u64, step:u64, expected_cursor:u64, observed_cursor:u64, expected_lease:u64, observed_lease:u64, original_operation:u64, observed_operation:u64, effect: NotSubmitted|Pending|Committed|Aborted|Unknown}; all numbers nonzero except cursor, no display names or strings. IDs local model labels, not durable IDs. Shape expected_cursor equal step (next step), compare observed cursor and lease, then exact original/observed operation. Stale lease/cursor or mismatched operation ⇒ Refused; never rebase. If NotSubmitted => ProposedDispatch(original op) only; Pending/Unknown => ResolveOriginal; Committed => AdvanceProposal{old cursor,checked old+1,op}; Aborted => KnownAborted (no advance/no automatic retry). Exhaustion checked before advance. No effect initiated or job mutated. A lost effect reply never becomes retry; a committed effect receipt permits a proposal only, no actual cursor update. Owner who supplied actual durable evidence remains only permitted publication authority. Caller-supplied argv is expressly untrusted illustrative input, not proof. Fixed typed scalar state and no heap during reducer. No network, store, provider or credential. No durable tokens, wire encodings or actual workflow authority. Native argv adapter only under host qualification analogous CLI1: one verb + job, step, expected_cursor, observed_cursor, expected_lease, observed_lease, original_operation, observed_operation, effect (10 tokens excluding executable). Require exact arity 10; first token "preview"; eight number tokens exact canonical ASCII unsigned u64 decimal (1–20 chars, no leading zero except 0, no sign, checked arithmetic; IDs nonzero; cursor may zero; step nonzero); effect exact not-submitted|pending|committed|aborted|unknown. Wrong arity before decoding; parse positions left to right, then effect. Static output "workflow-preview-v1|UNVERIFIED_INPUT|<outcome>
" using tags proposed-dispatch/resolve-original/advance-proposal/known-aborted/refused; no supplied values echoed. Valid parsed planning refusal output code 0 because preview delivered; syntax invalid static stderr code2; any sink local failure code7. Bounded static sink writes and one flush; zero/interrupted/error no retry. Actual argv qualification requires admitted host startup extent; no claim of fallible std allocation. Exact existing two source positions app main and workflow_runner, one binary only, default-off adm0-workflow-plan, no package edges, no external deps or real command ingress. Native prior target/edition/resolver/toolchain proposal. No actual runtime/build evidence.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [main.contract.md](src/main.contract.md) · [workflow_runner.contract.md](src/workflow_runner.contract.md) · [cli.md](../../docs/implementation/crates/cli.md) · [197-scope-preserving-cli-rest.md](../../docs/implementation/197-scope-preserving-cli-rest.md) · [retry.contract.md](../../crates/samueldb-transaction/src/retry.contract.md).

**REQ-52820F3C2E78EC6D6602-R196-01.** ADM0 existing binary manifest MUST select only two source roles for read-only offline workflow planning, no owner dispatch dependencies.

**TEST-52820F3C2E78EC6D6602-R196-01 (NotRun; verifies REQ-52820F3C2E78EC6D6602-R196-01).** ADM0-GRAPH: exact admin main+workflow_runner only, zero package edges, injected CLI runtime or transaction provider invalidates graph; no live target.

**Design handoff disposition:** ADM0-WORKFLOW-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Actual ADM0 default-off bin manifest

**REQ-52820F3C2E78EC6D6602-R235-01.** Exact one existing source binary target adm0-workflow-plan, explicit required feature, no dependencies or implicit targets; default off. No actual workflow dispatch or provider.

**TEST-52820F3C2E78EC6D6602-R235-01 (NotRun; verifies REQ-52820F3C2E78EC6D6602-R235-01).** Native exact selected unit+process tests, no default operation.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
