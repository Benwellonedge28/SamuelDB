---
document_id: "SDB-DOC-9FC6C9A844B424187513"
title: "Rust contract: tests/integration/federation.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "tests/integration/federation.rs"
contract_level: 5
design_path: "tests/integration/federation.contract.md"
implementation_path: "tests/integration/federation.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9FC6C9A844B424187513-813FFB0E44","REQ-9FC6C9A844B424187513-6D2BA34116","REQ-9FC6C9A844B424187513-R154-01","REQ-9FC6C9A844B424187513-R154-02"]
test_ids: ["TEST-9FC6C9A844B424187513-A2E94225D0","TEST-9FC6C9A844B424187513-937C5C40E8","TEST-9FC6C9A844B424187513-D309996E76","TEST-9FC6C9A844B424187513-R154-01","TEST-9FC6C9A844B424187513-R154-02"]
referenced_requirement_ids: ["F23","F62"]
prior_document_sha256: "570674714a06de3aa99b9dfbefe56e815a245b3c3eee037a09f5364a9823b576"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "af416a8cdbfa358deecbe87414d4fc09c66697e088317594ed263aa3d2af14df"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9FC6C9A844B424187513-813FFB0E44","REQ-9FC6C9A844B424187513-6D2BA34116"],"dependency":["TEST-9FC6C9A844B424187513-D309996E76"],"verification":["TEST-9FC6C9A844B424187513-D309996E76"]}}
paired_requirement_tests: [{"requirement":"REQ-9FC6C9A844B424187513-R154-01","test":"TEST-9FC6C9A844B424187513-R154-01","status":"NotRun"},{"requirement":"REQ-9FC6C9A844B424187513-R154-02","test":"TEST-9FC6C9A844B424187513-R154-02","status":"NotRun"}]
---

# Rust contract: tests/integration/federation.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/federation.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** [26-universality-work-packages](../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F23](../../docs/implementation/features/F23.md), [F62](../../docs/implementation/features/F62.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Synthetic read-only PostgreSQL/file-equivalent connectors: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Filter/typed result equality, refused foreign write, declared terminal incomplete if required source lost.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Complete federated observations (R074)

Send duplicate exact page P2, then divergent P2 or mismatched continuation. At most one staged contribution; reject inconsistent observation without a Complete result. A succeeds while B returns zero rows then times out: no normal empty-B join effect. Repeat with qualified zero-page terminal and expect exact reference empty-B result.

## Independent integration oracles (R082)

Two eligible sources contribute equal projected values under distinct occurrences; preserve both under admitted bag operation. Drop completion evidence for source 2 after its final data page and require no complete result, even if buffered values equal a previously successful query.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use two registered per-source snapshots S1 and S2, with source 1 emitting [a=1] and source 2 [a=2]. An admitted qualified merge returns both typed occurrences only after both completion proofs. Replace S2 evidence with newer but matching row values; exact-cut operation refuses unless separately requalified under that cut.

## Paired interface R092 · V05

[Integration rule V05](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v05) · [Counterpart](../../tests/integration/external_read_language_profiles.contract.md).

V05 source half: for admitted projection, independently certify source S1 at c1 and S2 at c2, both yielding distinct typed outputs despite identical display. Stop S2 after last row but before required terminal proof; never produce a complete answer. Positive same-cut source certificates allow completed exact merge. Record adapter admission, per-source exhaustion and final governed release separately.

## Implementation acceptance R096-TESTS-12

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C12 fixture: two authorized sources each return Unicode text with identical display but distinct admitted source occurrences. Pause after both rows but before second source's complete witness. Exact result must not claim ordinary complete; no deduplication to hide missing evidence. Positive both source-cut proofs yield both occurrences if requested bag semantics. Emit source cuts and final projection separately.

## End-to-end schedule R101-V05-3

[Implementation schedule V05](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v05) · [Step 1](../../tests/integration/external_read_language_profiles.contract.md#end-to-end-schedule-r101-v05-1) · [Step 2](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#end-to-end-schedule-r101-v05-2). Documentary acceptance only; not executed.

V05 independent observable: positive complete original two-source proof yields two occurrences where declared bag semantics admit both. Missing or substituted source-cut witness cannot yield partial ordinary complete output. Record authorized adapter dispatch count, exact map/cut binding and output completeness independently; no SQL fallback on denied original request. NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R101-V05-3 sign-off names exact adapter versions, profiles and per-source cut certificates against independently expected two occurrences. Equal values in newer replacement snapshot cannot authorize original read cut, and partial source completion cannot emit exact completed result. Missing independent source-exhaustion or final released-envelope witness is Incomplete, not allowed result deduplication or inferred domain support.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-client/src/foreign_source.rs yields the registered source session and samueldb-query/src/federation.rs requires independent cut/completion proof per source. Register immutable two-source fixtures and ordered target-source mapping before allowing exact merge. Query readiness consumes per-source coverage plus final emission separately; absent source completion or route qualification cannot be bypassed with a matching cached result.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R101-V05-3: substituted source cut or missing required complete outflow under reached schedule cannot produce ordinary complete result; doing so is Fail despite correct displayed values. Missing actual source-completion or final merge observer yields Incomplete; unsupported provider remains separate. Retain independent cut proofs and payload-free evidence, join and release private workers, then rerun fresh exact source-bound fixture.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/23-read-only-federation.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Measure source-contract scope before dispatch and final composite completeness independently. A qualified source permits only its explicitly named snapshot or declared foreign consistency; a completed source 1 row set cannot supply missing cut/authorization for source 2. Positive record identifies each exact authorized source and continuation/result binding without claiming stronger uniform cross-source atomicity than the admitted federation profile.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later scoped read-only federation. Each chosen source policy, route, exact cut and completion certificate is a separate blocking witness before ordinary complete result; missing one refuses or waits under declared profile without fallback to unrelated later snapshot or raw cached rows. G1-V isolation evidence cannot qualify cross-source visibility or atomicity anywhere.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Synthetic foreign sources may expose scoped immutable completion evidence through samueldb-client/src/foreign_source.rs, while cross-source cut verification remains owned by samueldb-query/src/federation.rs. Test cannot seal success by combining apparently matching rows, invent per-source EOF or bypass authorized selected origin. Missing original-scope cut or source completion blocks exact merged result and report; preserve already admitted source identity for retry.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP20 full-source witness worksheet: two authorized sources emit equal displayed value x with distinct qualifying occurrences; last row from S2 arrives but terminal proof missing. Independent exact bag oracle expects two occurrences only when both complete witnesses exist; no successful merged prefix on missing evidence. Retain source/version/cut vector, authorization and final completeness separate from rows. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/federation.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | L69: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R123 | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Rust contract: tests/integration/federation.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9FC6C9A844B424187513-813FFB0E44 | 12 | requirement_group |
| REQ-9FC6C9A844B424187513-6D2BA34116 | 17 | requirement_group |
| TEST-9FC6C9A844B424187513-A2E94225D0 | 22 | evidence_group |
| TEST-9FC6C9A844B424187513-937C5C40E8 | 59 | evidence_group |
| TEST-9FC6C9A844B424187513-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: Use two registered per-source snapshots S1 and S2, with source 1 emitting [a=1] and source 2 [a=2]. An admitted qualified merge returns both typed occurrences only after both completion proofs. Replace S2 evidence with newer but matching row values; exact-cut operation refuses unless separately requalified under that cut. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-9FC6C9A844B424187513-813FFB0E44, REQ-9FC6C9A844B424187513-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R129; L94: Synthetic foreign sources may expose scoped immutable completion evidence through samueldb-client/src/foreign_source.rs, while cross-source cut verification remains owned by samueldb-query/src/federation.rs. Test cannot seal success by combining apparently matching rows, invent per-source EOF or bypass authorized selected origin. Missing original-scope cut or source completion blocks exact merged result and report; preserve already admitted source identity for retry.; existing IDs TEST-9FC6C9A844B424187513-D309996E76 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: R101-V05-3: substituted source cut or missing required complete outflow under reached schedule cannot produce ordinary complete result; doing so is Fail despite correct displayed values. Missing actual source-completion or final merge observer yields Incomplete; unsupported provider remains separate. Retain independent cut proofs and payload-free evidence, join and release private workers, then rerun fresh exact source-bound fixture. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R133; L100: VP20 full-source witness worksheet: two authorized sources emit equal displayed value x with distinct qualifying occurrences; last row from S2 arrives but terminal proof missing. Independent exact bag oracle expects two occurrences only when both complete witnesses exist; no successful merged prefix on missing evidence. Retain source/version/cut vector, authorization and final completeness separate from rows. NotRun.; existing IDs TEST-9FC6C9A844B424187513-D309996E76 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9FC6C9A844B424187513-813FFB0E44, REQ-9FC6C9A844B424187513-6D2BA34116 and existing verification identifiers TEST-9FC6C9A844B424187513-D309996E76 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Federation harness drives synthetic read-only connectors, qualified typed results and source terminal evidence; compares given bag semantics.

Controlling and related design paths: [26-universality-work-packages.md](../../docs/implementation/26-universality-work-packages.md) · [F62.md](../../docs/implementation/features/F62.md).

### Normative behaviour and paired acceptance

**REQ-9FC6C9A844B424187513-R154-01.** Admitted federation bag result MUST preserve occurrence identity even when values equal.

**TEST-9FC6C9A844B424187513-R154-01 (NotRun; verifies REQ-9FC6C9A844B424187513-R154-01).** NotRun: Return value 4 once from distinct sources A and B in bag query; assert two occurrences rather than one value silently deduplicated.

**REQ-9FC6C9A844B424187513-R154-02.** Missing required source terminal evidence MUST NOT mark combined output complete.

**TEST-9FC6C9A844B424187513-R154-02 (NotRun; verifies REQ-9FC6C9A844B424187513-R154-02).** NotRun: Receive final page from A and B then suppress B terminal; assert terminal incomplete despite same two buffered values, no implicit success.

### Applicability and remaining decisions

No actual remote connectors or writes; authorized read-only admission required.

**Open before D4:** Exact provider pushdown and source proof execution remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
