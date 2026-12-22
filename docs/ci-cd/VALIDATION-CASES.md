---
document_id: "SDB-DOC-084C411321A1FB962B99"
title: "Merge and CI validation acceptance cases"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/VALIDATION-CASES"
contract_level: 1
design_path: "docs/ci-cd/VALIDATION-CASES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "377100bb85ee1fad594a0618f930095e5e979bfb5a5541fef63c7a873c460a91"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "90a2e6aebbb9eb5e6368d494c8ad531f5aeb994e909a3029a7f99afa4a43980f"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Merge and CI validation acceptance cases

**Revision 137 · design only · NotRun.** One documentary acceptance case for each original control. Paired controls use synthetic state and do not involve an actual GitHub run, target, publish channel or credential. Read [evidence custody and inter-workflow cases](ACCEPTANCE.md).

## CASE-VAL-001

[Controlling requirement VAL-001](VALIDATION.md#val-001). **NotRun.**

- **Paired fixture:** Synthetic PR R from head H onto protected base B, evaluated integrated commit C/tree T; control lane artifact binds C/T. Negative changes only evaluated checkout identity to head H while keeping visible fixture outcomes identical.
- **Expected observations:** C/T evidence is eligible for the integrated gate if all other required checks qualify. H-only evidence is ineligible for C and must not turn aggregator green or overwrite the recorded PR head.
- **Reviewer evidence:** Retain expected repository/base/head/target and observed checkout digest plus acceptance decision; no ref updates or run. NotRun.

## CASE-VAL-002

[Controlling requirement VAL-002](VALIDATION.md#val-002). **NotRun.**

- **Paired fixture:** Approved synthetic merge group G=(B,H1,H2) at composite C; attach exact group evidence. Negative changes group membership once, yielding C′, but reuses C's passing packet.
- **Expected observations:** Exact C packet eligible only for current G. After membership changes old result superseded; new group remains blocked/pending until matching C′ evidence, even if one PR's prior checks stay green.
- **Reviewer evidence:** Retain both group/tree IDs and expected context; no queue operation or merge. NotRun.

## CASE-VAL-003

[Controlling requirement VAL-003](VALIDATION.md#val-003). **NotRun.**

- **Paired fixture:** Protected-policy fixture expects stable check Q from reporting source S at C and separate shard names. Negative changes only source to S2 while result/status label remains Q on C.
- **Expected observations:** Matching source/context/SHA can satisfy identity check; same-name wrong source cannot satisfy configured required check. No publication of a qualifying decision under ambiguous attribution.
- **Reviewer evidence:** Keep pinned source/expected status context, observed app and candidate IDs; no ruleset/API edit. NotRun.

## CASE-VAL-004

[Controlling requirement VAL-004](VALIDATION.md#val-004). **NotRun.**

- **Paired fixture:** Docs-only synthetic candidate aggregator receives approved not-applicable runtime lanes and a completed required docs row. Negative removes only the final aggregator event (simulated cancellation).
- **Expected observations:** Complete plan may yield docs-scope positive verdict. Canceled/missing reporter leaves blocked/pending despite its child results; cannot be replaced by green no-op.
- **Reviewer evidence:** Retain required context, event schedule, terminal lane statuses and absent report marker; no actual workflow or branch change. NotRun.

## CASE-VAL-005

[Controlling requirement VAL-005](VALIDATION.md#val-005). **NotRun.**

- **Paired fixture:** Known complete diff and scope registry assign candidate to docs-only decisions, with a separately recorded optional runtime exclusion. Negative adds one changed path with no approved ownership mapping.
- **Expected observations:** First emits stable docs plan digest and reviewed exclusions. Unknown changed path needs qualified widened matrix or blocked impact classification; cannot reuse docs-only decision.
- **Reviewer evidence:** Preserve diff digest, registry version and expected lane set; no command execution or provider startup. NotRun.

## CASE-VAL-006

[Controlling requirement VAL-006](VALIDATION.md#val-006). **NotRun.**

- **Paired fixture:** Pinned documentation stage has Markdown-only inventory, no approved Cargo targets, and documentary checks complete. Negative adds a claimed runtime check result without adding approved workspace targets.
- **Expected observations:** Control can satisfy design-artifact scope only and labels Rust lanes NotRun/inapplicable under policy. Added claimed runtime pass cannot qualify empty design candidate and must be rejected as unsupported evidence.
- **Reviewer evidence:** Retain stage declaration, approved source inventory, docs-only manifest and record of zero executed Rust jobs; no placeholder files. NotRun.

## CASE-VAL-007

[Controlling requirement VAL-007](VALIDATION.md#val-007). **NotRun.**

- **Paired fixture:** Approved matrix lists host compilation plus distinct target compile and execution rows; control supplies exact qualified cross-target execution evidence. Negative removes only execution runner for cross target while compile remains green.
- **Expected observations:** Control completes the approved rows if all evidence qualifies. Missing required runner marks cross-target runtime row Incomplete; compilation cannot fill it and host success cannot claim cross-target coverage.
- **Reviewer evidence:** Retain approved target/feature matrix, observed runner capability and separate build/run records; no host invocation. NotRun.

## CASE-VAL-008

[Controlling requirement VAL-008](VALIDATION.md#val-008). **NotRun.**

- **Paired fixture:** Approved compiler/toolchain and lock digest L match candidate checkout and selected target closure. Negative changes only actual resolved closure/lock digest to L2 before any tool work.
- **Expected observations:** Matching environment passes its identity precondition, not runtime proof. Drift fails closed before accepted work; no implicit lock update or replacement dependency resolution can satisfy expected tuple.
- **Reviewer evidence:** Record requested/actual digests and zero subordinate command events for refused branch; no tool run or lockfile edit. NotRun.

## CASE-VAL-009

[Controlling requirement VAL-009](VALIDATION.md#val-009). **NotRun.**

- **Paired fixture:** Required shard returns one terminal row for exact C, plan P and case X with artifact A verified. Negative duplicates terminal X with a conflicting outcome in same accepted attempt.
- **Expected observations:** Exactly one matching row eligible for aggregation. Conflicting duplicated evidence blocks claim; aggregator cannot choose greener terminal or infer membership from log lines.
- **Reviewer evidence:** Retain original and contradictory rows, tuple/digest and exact occurrence count; no publishing an accepted verdict on conflicting evidence. NotRun.

## CASE-VAL-010

[Controlling requirement VAL-010](VALIDATION.md#val-010). **NotRun.**

- **Paired fixture:** All required rows contain matched accepted observations including one expected-refusal control. Negative changes one required positive case to Skipped despite an overall job Success label.
- **Expected observations:** All actual applicable required cases may pass with exact proof; skipped positive case makes gate non-passing and recorded Incomplete unless independent assessed failure exists. Other accepted rows do not repair it.
- **Reviewer evidence:** Keep plan, case taxonomy, first actionable blocker and passed/failed/incomplete/excluded counts; no merge approval. NotRun.

## CASE-VAL-011

[Controlling requirement VAL-011](VALIDATION.md#val-011). **NotRun.**

- **Paired fixture:** Re-run one failed lane on same C/P under explicit attempt 2; preserve attempt 1 and valid same-policy rows. Negative changes evaluated base so current candidate is C′ while offered attempt 2 still binds C.
- **Expected observations:** Eligible same-tuple retry can replace selected case only per attempt policy with original failure retained. Different evaluated tree requires regenerated exact plan and evidence; no cross-candidate green rewrite.
- **Reviewer evidence:** Retain both attempt identities and retry reason, base/tree/plan digest and selected artifact set; no destructive erasure of failed observation. NotRun.

## CASE-VAL-012

[Controlling requirement VAL-012](VALIDATION.md#val-012). **NotRun.**

- **Paired fixture:** Approved applicable Rust inventory matches pinned formatter's expected bytes for all owned files. Negative one opted-in source differs from expected formatting.
- **Expected observations:** Control formatting lane may pass for exact inventory only; reached difference is Fail with affected path, no auto-format or modification of reviewed tree. Missing tool would instead be Incomplete, not row success.
- **Reviewer evidence:** Record formatter tuple, fixture inventory and pre/post candidate digest equal for both control paths; no source rewrite. NotRun.

## CASE-VAL-013

[Controlling requirement VAL-013](VALIDATION.md#val-013). **NotRun.**

- **Paired fixture:** Exact workspace/approved extra target compile manifest includes main crate, test target and its build input. Negative removes only verified build input from observed coverage while host compile result stays green.
- **Expected observations:** Control compile lane supports named target inventory. Missing required input makes exact target evidence unqualified/Incomplete; no claim of cross-target runtime or compiler proof by majority target success.
- **Reviewer evidence:** Retain planned and observed resolved target inventories, command/tool IDs and missing input path; no synthetic execution claim. NotRun.

## CASE-VAL-014

[Controlling requirement VAL-014](VALIDATION.md#val-014). **NotRun.**

- **Paired fixture:** Chosen approved Clippy fixture, pinned policy and actual lint results contain no disallowed warnings. Negative raises one unapproved warning in a selected test target.
- **Expected observations:** Control exact lint case can pass; reached unapproved warning is Fail even if library lint passes. No post-result lint-suppression acceptance or global Safe Rust assertion.
- **Reviewer evidence:** Preserve lint category, bounded file/target output and lint policy digest without modifying candidate; not a security closure result. NotRun.

## CASE-VAL-015

[Controlling requirement VAL-015](VALIDATION.md#val-015). **NotRun.**

- **Paired fixture:** Markdown-only candidate has exact companion mapping and one relative link to existing anchor; Rust docs explicitly NotRun by stage. Negative changes only the anchor spelling to a nonexistent section.
- **Expected observations:** Valid document package satisfies docs controls; broken anchor fails docs and does not become warning because Rust docs are absent. Both remain silent on runtime qualification.
- **Reviewer evidence:** Retain read-only link/check inventory, manifest/normalized path digest and broken reference; no code build or package/source rewrite. NotRun.

## CASE-VAL-016

[Controlling requirement VAL-016](VALIDATION.md#val-016). **NotRun.**

- **Paired fixture:** Independent case manifest expects U1 and U2, then observed unit output names both and correctly matches result. Negative unit filter discovers U1 only but exits zero.
- **Expected observations:** Exact discovered required set allows reviewing both outcomes; missing U2 makes Incomplete even with zero exit, and counts cannot stand in for named expected list.
- **Reviewer evidence:** Record expected/discovered case IDs, run counts, filter identity and no fabricated test result; no executable test run. NotRun.

## CASE-VAL-017

[Controlling requirement VAL-017](VALIDATION.md#val-017). **NotRun.**

- **Paired fixture:** G1-V integration fixture expects coherent root switch observed in stable control and cancelled-before reach with no visible effect in negative control; both recorded. Changed candidate removes controlled pre-switch reach observer only.
- **Expected observations:** Full eligible positive and refusal controls may prove this case. Missing reached phase marks Incomplete, not evidence of safe cancellation despite zero output. D1C receipt proof absent/purposefully irrelevant to this volatile row.
- **Reviewer evidence:** Retain selected profile, independent old/new root oracle, hook and effect trace and zero durable calls; no fixture changes to real engine. NotRun.

## CASE-VAL-018

[Controlling requirement VAL-018](VALIDATION.md#val-018). **NotRun.**

- **Paired fixture:** Same candidate has separately attributed debug and release test observations from matching artifacts and effective features. Negative replaces only observed release execution with release compile success record.
- **Expected observations:** Both exact runtime lanes can qualify with distinct observations. Compile-only release evidence leaves required release-runtime row Incomplete; debug success cannot fill it.
- **Reviewer evidence:** Keep distinct command/optimization/target artifact and observed assertion records, plus missing run marker; no test runtime claim. NotRun.

## CASE-VAL-019

[Controlling requirement VAL-019](VALIDATION.md#val-019). **NotRun.**

- **Paired fixture:** Approved safe pure harness build fixture includes exact harness target and independently approved build/dep closure. Negative marks one required harness build dependency unqualified while build text reports success.
- **Expected observations:** Exact approved closure may pass build only; unqualified dependency blocks proposed harness despite reported output. Neither branch supplies smoke execution, network coverage or runtime handling claims.
- **Reviewer evidence:** Record target ID, approved tool/dependency tuple, build category and unavailable-proof class. No execution, native fallback or connection. NotRun.

## CASE-VAL-020

[Controlling requirement VAL-020](VALIDATION.md#val-020). **NotRun.**

- **Paired fixture:** Bounded approved offline smoke replay records seeds F1,F2 and exact consumption grant; both observed within bounds with expected refusal where applicable. Negative leaves F2 unobserved while command reports all replay jobs success.
- **Expected observations:** Control can attest this corpus's bounded smoke. Missing F2 makes required smoke Incomplete, not generalized robustness; an observed wrong refusal or unexpected crash would be distinct Fail.
- **Reviewer evidence:** Archive synthetic seed/digest, work budget, run case/observation counters and expected classes only; no external-target traffic, no fuzz runner started. NotRun.

## CASE-VAL-021

[Controlling requirement VAL-021](VALIDATION.md#val-021). **NotRun.**

- **Paired fixture:** Exact old/new typed carrier pair and independent expected wide integer 9007199254740993 plus unsupported required-variant control; old/new handlers preserve qualified domains. Negative changes new decoded value to 9007199254740992 with same formatting style.
- **Expected observations:** Matching strict value and agreed refusal may qualify that pair only. Narrowed typed result is Fail even if UI display/test process says success; no implication about absent compatibility pairs.
- **Reviewer evidence:** Keep producer/consumer versions, fixture bytes, canonical expected/observed typed value and zero unintended mutation ledger; no conversion or deploy action. NotRun.

## CASE-VAL-022

[Controlling requirement VAL-022](VALIDATION.md#val-022). **NotRun.**

- **Paired fixture:** Evidence custody fixture binds artifact digest A to exact C, plan P and evaluated attempt 2, with documentary/synthetic categories isolated. Negative swaps manifest attempt ID to 1 without changing bytes.
- **Expected observations:** Exact approved binding makes artifact eligible. Attempt mismatch blocks custody proof regardless of hash equality, and cannot qualify runtime from a documentary package.
- **Reviewer evidence:** Preserve both immutable references and failed-binding reason without rewriting evidence; no real publication. NotRun.

## CASE-VAL-023

[Controlling requirement VAL-023](VALIDATION.md#val-023). **NotRun.**

- **Paired fixture:** Proposed protection adoption packet lists exact context/source plus matching observed docs-only, source-PR and merge-group kept/blocked cases and required fail-closed negatives. Negative removes that last stale-candidate control observation only.
- **Expected observations:** Complete qualified observed packet would be eligible for owner adoption review, not automatic configuration. Missing one required negative control leaves approval blocked/Incomplete regardless of healthy green examples.
- **Reviewer evidence:** Retain case register with exact configured gate, expected/observed comparison and missing-control marker; illustrative worksheet is NotRun, no workflow/ruleset creation. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L34: literal candidate | Review context |
| Scope | L34: literal candidate | Review context |
| Ownership | L186: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L114: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L66: literal candidate | Review context |
| Data model | L51: literal candidate | Review context |
| Interfaces | L105: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L49: literal candidate | Review context |
| Integration | L171: literal candidate | Review context |
| Concurrency | L65: literal candidate | Review context |
| Scalability | L115: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L171: literal candidate | Review context |
| Resource safety | L163: literal candidate | Review context |
| Security | L34: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L50: literal candidate | Review context |
| Reliability | L82: literal candidate | Review context |
| Recovery | L90: literal candidate | Review context |
| Persistence | L9: literal candidate | Review context |
| Serialization | L98: literal candidate | Review context |
| Compatibility | L43: literal candidate | Review context |
| Extensibility | L41: literal candidate | Review context |
| Configuration | L25: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Interoperability | L163: literal candidate | Review context |
| Compliance | L25: literal candidate | Review context |
| Testing | L1: Merge and CI validation acceptance cases | Review section |
| Implementation plan | L59: literal candidate | Review context |
| Acceptance criteria | L1: Merge and CI validation acceptance cases | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L82: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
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
