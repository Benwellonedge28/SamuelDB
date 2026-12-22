---
document_id: "SDB-DOC-507EEDBF43F74E8C1FB7"
title: "Required checks and CI validation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/VALIDATION"
contract_level: 1
design_path: "docs/ci-cd/VALIDATION.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "3522d5c926b7b657e5124c172c37148eac4dc1257c97e30ea972eb1fc1db02af"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "27cc3f35e22d0112f9edb1fdf7c80d7171a9433266d728537907347c6708a142"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Required checks and CI validation

**Revision 136 · design only · NotRun.** Scope: check.yml, format.yml, clippy.yml, test.yml and fuzz.yml. These are contract requirements for future workflow implementation, not executable job definitions. See [workflow topology](PIPELINE.md) for events, required check ownership, and enablement order.

## VAL-001

**Pr subject.**

- **Input:** Proposed change opened, synchronized or reopened against a protected base
- **Required behavior:** Resolve the exact repository, base, submitted head and evaluated integrated commit/tree before scheduling; bind the run to that change and re-read actual checkout identity before accepting any lane result.
- **Evidence or refusal:** A head-only run or artifact from a different candidate cannot satisfy the integrated merge check; retain both proposed and evaluated identities.

## VAL-002

**Merge group.**

- **Input:** Merge queue requests checks for a candidate group
- **Required behavior:** Run the same required-check contract on the exact merge-group commit, using the group's base and full evaluated tree; do not reuse one member's green PR result or substitute the default branch.
- **Evidence or refusal:** If group identity changes, previous evidence becomes superseded for this gate. Record resolved group commit and required check context. See [GitHub merge-group event](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#merge_group).

## VAL-003

**Check identity.**

- **Input:** Repository protection config designates the validation aggregator
- **Required behavior:** Use one stable required check context from its configured reporting source for both PR and merge-group triggers, and give shard jobs distinct non-required identifiers. Bind check ownership and assessed exact SHA in the final report.
- **Evidence or refusal:** Missing or unexpected check source, duplicate ambiguous context, or wrong SHA blocks merging; a successful manually dispatched or differently scoped run is not a substitute for the configured check. See [GitHub required-status troubleshooting](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).

## VAL-004

**Always report.**

- **Input:** PR/merge-group candidate is otherwise eligible, including a proven docs-only change
- **Required behavior:** Run required-check aggregation even when an upstream lane fails, cancels, or is intentionally not selected. Place impact selection inside the always-eligible validation workflow; avoid path/branch filters that skip the required workflow on protected candidates.
- **Evidence or refusal:** Missing job is not a green no-op. A platform suppression or cancellation with no current exact result leaves merge evidence pending/blocked; retain cause and intended check. See [GitHub required-status troubleshooting](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).

## VAL-005

**Frozen plan.**

- **Input:** Candidate checkout verified and configured target/profile registry loaded
- **Required behavior:** Construct deterministic required-lane list before running commands, using approved stage, changed-surface impact, profiles, targets and fixture revisions. Emit plan digest and exact case identities; preserve absent optional capabilities as excluded rows, not hidden omissions.
- **Evidence or refusal:** Unknown path/target ownership, unavailable diff/base, or registry inconsistency widens to qualified safe matrix or blocks classification; cannot turn into docs-only green.

## VAL-006

**Design only.**

- **Input:** Pinned stage explicitly has only design artifacts, no approved implementation targets
- **Required behavior:** Require documentation and artifact checks against the actual Markdown/source inventory. Mark Rust format/check/test/fuzz lanes NotRun or inapplicable only under that declared stage, with explicit proof of absent approved targets. Fail an empty build/test advertisement.
- **Evidence or refusal:** A successful design gate approves documentation only; do not add placeholder Cargo targets, accept zero test execution as runtime proof or change stage without approved manifest decision.

## VAL-007

**Matrix coverage.**

- **Input:** Eligible implementation workspace and precomputed required-lane plan
- **Required behavior:** Select exact host or target triples, effective feature sets, profiles and debug/release lanes per approved matrix; compilation and executed tests remain different rows on cross targets. Track fixture/profile pairing per shard before test dispatch.
- **Evidence or refusal:** Unsupported hardware/runner or absent tool finishes the affected required row Incomplete, not pass; optional future modes are explicitly excluded rather than silently downgraded.

## VAL-008

**Exact environment.**

- **Input:** Every planned Rust verification row prior to tools executing
- **Required behavior:** Verify actual compiler, Cargo and tool versions against pinned inputs, exact lock and resolved target/features/dependency closure, and checkout digest. Commands must not silently update lock, fetch undeclared replacement dependencies or run against stale generated input.
- **Evidence or refusal:** Record requested and actual environment tuple and dependency digests. Drift or missing approved inputs blocks that row before it can attest a candidate.

## VAL-009

**Lane contract.**

- **Input:** Each shard returns a result to the required gate
- **Required behavior:** Report stable lane/case ID, evaluated commit/tree, plan digest, target/profile tuple, attempt ID, result taxonomy and evidence reference; produce actual observed phase separately from expected fixture. Collect terminal records independent of log rendering.
- **Evidence or refusal:** Missing required lane, missing artifact, wrong tuple/digest, duplicate terminal evidence or conflicting attempts makes gate Incomplete/Fail as appropriate, never silently ignored.

## VAL-010

**No false green.**

- **Input:** Aggregator evaluates required lane vector
- **Required behavior:** Accept only every planned applicable row with exact trusted evidence and accepted outcome, including positive controls and expected refusal where named. Treat unexpected failure, cancellation, timeouts, missing tests or unsupported required target as non-passing; exclusion requires recorded policy rationale.
- **Evidence or refusal:** Retain one first actionable blocker per lane plus counts of passed/failed/incomplete/excluded. Upstream skip/neutral/success labels alone do not constitute evidence or a usable qualified target.

## VAL-011

**Rerun.**

- **Input:** Maintainer reruns a failed/cancelled job or candidate changes during run
- **Required behavior:** Bind reruns to exact candidate and verification-plan tuple, report incremented attempt identity, and define accepted evidence set without mixing old unqualified outputs. After new source, base, profile or required fixture changes, regenerate plan and invalidate affected prior results.
- **Evidence or refusal:** Preserve prior failures and retry reasons; do not substitute old green logs for missing current job or count latest child from a different candidate as passed.

## VAL-012

**Format.**

- **Input:** Implementation source closure is applicable
- **Required behavior:** Run named workspace formatting check read-only, across intended approved targets' source inventory and documented generated-source ownership boundary. Preserve formatter version and sanitized changed-path evidence rather than writing replacements into candidate.
- **Evidence or refusal:** Difference is Fail with affected paths; unavailable tool/target/generation witness is Incomplete. Docs-only success cannot be labelled Rust formatter pass.

## VAL-013

**Check compile.**

- **Input:** Implementation target or feature tuple selected
- **Required behavior:** Run workspace/all-targets compilation checking as declared in baseline and check each approved extra target with intended features, including relevant build, test and generated inputs. Keep compile-only outputs separate from runnable target evidence.
- **Evidence or refusal:** Stale or omitted optional compilation input leaves its claim unqualified; retain actual compiled target inventory, command/tool versions and first compile failure rather than a host-default green headline.

## VAL-014

**Clippy.**

- **Input:** Qualified lint closure selected
- **Required behavior:** Run pinned workspace/all-targets Clippy with warnings denied under approved feature matrix. Record lint policy digest; any allowed exception must be explicit, owner-reviewed and scope/version-bound, not introduced ad hoc on command failure or to suppress a test-only dependency.
- **Evidence or refusal:** Warnings or unreviewed exceptions block the exact check. Include lint category, file and target (with bounded output), and distinguish Clippy pass from independent Safe Rust closure proof.

## VAL-015

**Doc build.**

- **Input:** Documentation/public API and examples target selected
- **Required behavior:** Validate exact companion mapping, internal links/anchors, Markdown-only design-artifact rules where applicable and public Rust docs under approved present targets. Check documented examples against declared feature support and compile/run status separately; inspect renamed/deleted target links.
- **Evidence or refusal:** Broken linkage, misleading runtime example status or orphan/missing companion blocks docs lane. If no Rust target exists, rustdoc NotRun is documented, not docs proof of behavior.

## VAL-016

**Unit discovery.**

- **Input:** Unit lane planned for an implemented target
- **Required behavior:** Compare discovered named tests and counts to approved expected target/case manifest before accepting results. Run the scoped unit checks with exact compile profile and capture actual passed/failed/skipped counts; avoid test filter accidentally making no tests execute.
- **Evidence or refusal:** Unexpected zero discovery or missing required case is Incomplete/Fail, not a passing process exit. Preserve applicable named case identifiers and any approved skip reason.

## VAL-017

**Integration fixtures.**

- **Input:** Named integration or scenario lane for selected profile
- **Required behavior:** Freeze independent fixture/oracle version and target activation before running. Verify required positive and negative controls actually reached owner boundary; distinguish G1-V volatile from D1C and separately qualified optional suites. Record effect/receipt/output evidence only observed under exact profile.
- **Evidence or refusal:** Missing required hook, observed scope drift, unresolved authority or fixture mismatch cannot satisfy lane even if outer process succeeds; unavailable optional profile is separately reported.

## VAL-018

**Runtime build modes.**

- **Input:** Approved debug/release runtime lanes selected
- **Required behavior:** Run and record debug and release runtime checks distinctly according to baseline, with exact artifact and plan tuple per run. A debug fixture result, release compilation, or equivalent-looking command logs do not stand for release-optimized executed behavior.
- **Evidence or refusal:** Retain command/profile identity and actual run outcomes; unsupported execution environment blocks required runtime evidence for named target.

## VAL-019

**Fuzz build.**

- **Input:** Fuzz harness compilation lane selected
- **Required behavior:** Compile the identified approved Safe Rust harnesses under pinned tool/target, corpus and resource policy; record exact harness/entry target and dependency edges. Distinguish compilation success from smoke or coverage and keep no production handles attached.
- **Evidence or refusal:** Missing harness/provider closure or disallowed dependency blocks compilation evidence; do not add unsafe/native harness support or report over-the-wire fuzz execution from compilation.

## VAL-020

**Fuzz smoke.**

- **Input:** Separately qualified bounded offline fuzz-smoke execution planned
- **Required behavior:** Verifiably replay approved seeds with exact target/harness/seed/budget and check execution reached planned cases. Retain bounded repro inputs, expected refusal category and all crash/timeout observations without widening to external targets.
- **Evidence or refusal:** Zero replay, interrupted required smoke or missing seed/budget trace is Incomplete. Unexpected crash/contradiction is Fail; passing smoke is not coverage for other seeds, longer runs or deployment.

## VAL-021

**Compatibility fixtures.**

- **Input:** A carrier, schema, storage, query or protocol compatibility lane is applicable
- **Required behavior:** Choose explicit producer/consumer versions and admitted read/write/resolve semantics before checking exact old/new known vectors, including one meaningful refusal. Compare independent expected byte/type/closed-outcome oracle and zero unintended effects rather than only identical display or command pass.
- **Evidence or refusal:** Missing side of matrix, legitimate Unsupported for a required pair, or unmatched fixture digest cannot certify compatibility; retain per-pair exact verdict and admission proof.

## VAL-022

**Artifact custody.**

- **Input:** Lane or final aggregator publishes reviewer evidence
- **Required behavior:** Use immutable result references/digests scoped to evaluated commit, plan and attempt; retain expected/observed case data with bounded redacted logs and separate documentary, simulated, and actual execution categories. Record lost or inaccessible artifacts and retention policy.
- **Evidence or refusal:** Missing, conflicting, unverifiable or cross-attempt artifact blocks its proof. A successful artifact upload or reproduced docs ZIP does not qualify runtime or establish deployment readiness.

## VAL-023

**Check acceptance.**

- **Input:** Before recording CI contract adoption or requiring its status in repository protection
- **Required behavior:** Document control exercises for docs-only, ordinary source PR and (if in use) merge-group candidate, including injected upstream skip/failure, missing artifact and stale commit. Independent expected conclusion enumerates stable aggregator identity, candidate tuple and selected cases.
- **Evidence or refusal:** Do not claim workflows installed or protection effective from design; recorded observations of real configured check paths and fail-closed controls are required before adopting status as a gate.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L114: literal candidate | Review context |
| Scope | L41: literal candidate | Review context |
| Ownership | L114: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L115: literal candidate | Review context |
| Invariants | L31: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L66: literal candidate | Review context |
| Data model | L19: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L42: literal candidate | Review context |
| Algorithms | L130: literal candidate | Review context |
| State management | L42: literal candidate | Review context |
| Integration | L34: literal candidate | Review context |
| Concurrency | L66: literal candidate | Review context |
| Scalability | L115: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L42: literal candidate | Review context |
| Resource safety | L154: literal candidate | Review context |
| Security | L114: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L11: literal candidate | Review context |
| Reliability | L82: literal candidate | Review context |
| Recovery | L91: literal candidate | Review context |
| Persistence | L10: literal candidate | Review context |
| Serialization | L50: literal candidate | Review context |
| Compatibility | L41: literal candidate | Review context |
| Extensibility | L42: literal candidate | Review context |
| Configuration | L25: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | L155: literal candidate | Review context |
| Compliance | L82: literal candidate | Review context |
| Testing | L42: literal candidate | Review context |
| Implementation plan | L50: literal candidate | Review context |
| Acceptance criteria | L74: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
| Design decisions | L51: literal candidate | Review context |
| Risks | L82: literal candidate | Review context |
| Open issues | L35: literal candidate | Review context |
| References | L19: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
