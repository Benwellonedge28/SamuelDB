---
document_id: "SDB-DOC-72DD20EB5411321A52B8"
title: "Contract: tests/integration/physical_adaptation.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "tests/integration/physical_adaptation.rs"
contract_level: 5
design_path: "tests/integration/physical_adaptation.contract.md"
implementation_path: "tests/integration/physical_adaptation.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-72DD20EB5411321A52B8-R154-01","REQ-72DD20EB5411321A52B8-R154-02","REQ-72DD20EB5411321A52B8-R193-01","REQ-72DD20EB5411321A52B8-R196-01","REQ-72DD20EB5411321A52B8-R197-01","REQ-72DD20EB5411321A52B8-R233-01"]
test_ids: ["TEST-72DD20EB5411321A52B8-440AC05233","TEST-72DD20EB5411321A52B8-9A4EC0A2BE","TEST-72DD20EB5411321A52B8-E92D4DB7BD","TEST-72DD20EB5411321A52B8-R154-01","TEST-72DD20EB5411321A52B8-R154-02","TEST-72DD20EB5411321A52B8-R193-01","TEST-72DD20EB5411321A52B8-R196-01","TEST-72DD20EB5411321A52B8-R197-01","TEST-72DD20EB5411321A52B8-R233-01"]
referenced_requirement_ids: ["P072","P073","P074"]
prior_document_sha256: "a73641f7c7155eaae742eaaf0ca019722cf4c8246892b31042ad0a8d03c1a7bc"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "10b77f335a8b80aaa555546607ae505f64ebc0807c1fbb28244a3829df84e8ab"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-72DD20EB5411321A52B8-E92D4DB7BD"],"verification":["TEST-72DD20EB5411321A52B8-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-72DD20EB5411321A52B8-R154-01","test":"TEST-72DD20EB5411321A52B8-R154-01","status":"NotRun"},{"requirement":"REQ-72DD20EB5411321A52B8-R154-02","test":"TEST-72DD20EB5411321A52B8-R154-02","status":"NotRun"},{"requirement":"REQ-72DD20EB5411321A52B8-R193-01","test":"TEST-72DD20EB5411321A52B8-R193-01","status":"NotRun"},{"requirement":"REQ-72DD20EB5411321A52B8-R196-01","test":"TEST-72DD20EB5411321A52B8-R196-01","status":"NotRun"},{"requirement":"REQ-72DD20EB5411321A52B8-R197-01","test":"TEST-72DD20EB5411321A52B8-R197-01","status":"NotRun"},{"requirement":"REQ-72DD20EB5411321A52B8-R233-01","test":"TEST-72DD20EB5411321A52B8-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P072–P074 storage migration, qualified lossless compression and scoped cache."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual codec, lossless migration, cache owner activation held."}
approved_design_scopes: ["VERIFY-PHYSICAL_ADAPTATION: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/physical_adaptation.rs

**Proposed test source, design only.** Owner: testkit. [P072](../../docs/implementation/223-p072-adaptive-storage-migration.md) · [P073](../../docs/implementation/224-p073-adaptive-lossless-compression.md) · [P074](../../docs/implementation/225-p074-scoped-cache-admission.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Change only physical layout or qualified lossless scheme and independently compare same-cut permitted values byte-for-byte under canonical representation. A mismatched dictionary revision fails deterministically without interpreting bytes under default codec. Cache warming in tenant A cannot change tenant B's observed hit/absence.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Migrate physical layout from L1 to L2 for same read cut and compare independently canonical rows plus tombstone coverage. Corrupt layout-candidate completeness by omitting one tombstone: refuse activation even if current visible live rows match. Record root acceptance and retired-layout pins independently of efficiency score.

## Paired interface R090 · E08

[Integration rule E08](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e08) · [Counterpart](../../tests/integration/adaptive_shadow_and_rollback.contract.md).

E08 physical half paired with adaptive_shadow_and_rollback: with shadow parity matched at C, independently compare authorized layout completeness for all visible and required retained versions. Remove tombstone T from candidate though output remains [K1,K1,K2]; reject promotion, preserving original root. Positive retains T and requires qualified seal and exact predecessor CAS. Emit semantic parity, physical completeness, and route/manifest activation as separate evidence.

## Implementation acceptance R095-TESTS-22

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B22 setup: candidate physical layout reorganization L2 with same authorized live rows as L1, but missing retained predecessor row version under old pin. Interrupt at conditional switch after live row parity. Stale/incomplete candidate cannot become active; L1 visibility and charge unchanged. Remove only private candidate after exact cleanup. Emit canonical logical coverage and active root proof separately from row equality.

## End-to-end schedule R102-S01-3

[Implementation schedule S01](../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s01) · [Step 1](../../crates/samueldb-platform/src/filesystem.contract.md#end-to-end-schedule-r102-s01-1) · [Step 2](../../crates/samueldb-storage-native/src/segment.contract.md#end-to-end-schedule-r102-s01-2). Documentary acceptance only; not executed.

S01 evidence phase 3: compare two runs at same named source cut with live rows and a retained tombstone: control preserves all required versions, obtains exact predecessor comparison and conclusively qualifies R2, while fault loses the parent barrier response after local install. Readable bytes or equal rows do not qualify activation on uncertain branch. Verify old reader can finish against protected R1 and only known-private detached work cleans; retained resources credited after confirmed release. Neither case qualifies broader native durability or a new media profile.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R102-S01-3 bind same layout/provider build and source cut, expected retained tombstone inventory and observed install plus parent barrier result. Loss of the required barrier observation yields no activation evidence; missing instrumentation specifically marks Incomplete instead of equating silence with known refusal. Confirm old R1 pin and qualified cleanup separately from readable bytes or equal live rows.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-adaptive/src/controllers.rs for qualified proposal evaluation and samueldb-storage-native/src/manifest.rs for physical switch ownership, together with independent logical retained-set and current predecessor fixture. Sequence shadow eligibility, candidate persistence, authority and retained-pin cleanup separately for readiness consumers. Missing durable barrier or root-switch witness blocks qualified activation, not an alternate optimizer-owned root change.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R102-S01-3, missing parent-barrier response observation is Incomplete only when instrumentation was absent; explicitly observed uncertain barrier is a reached case with required safe non-adoption. Report Fail if reached uncertainty is converted into verified activation, and Unsupported for disabled layout migration. Retain original candidate/root and pin evidence, rerun after exact authority resolution on isolated reproduction rather than reclaiming ambiguous stage.

## Master clause reconciliation R121 M07-006

[Pinned master clause M07-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L276-L276) · [Reconciliation register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m07-006). Reviewed-partial; design only, runtime NotRun.

Require shadow plan report, independently verified exact source/candidate equivalence, current move/maintenance authority and final conditional root/route evidence as separate records. An adaptation recommendation cannot authorize retirement of held versions or shadow metadata even when it costs less and shows same latest rows. Deliberately fail owner CAS and verify adaptation remains recommendation only, not an alternative transaction or protected storage decision.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later physical migration/compression/cache profile. Storage owner must validate equivalent exact logical coverage including retained dependencies and current conditional authority; matching visible rows insufficient. If barrier/root outcome unproved keep affected promotion unavailable and prior ready path only where still verified. Requalify provider/layout/dictionary/comparer or retained-cut proof before activation, independent of advice, throughput or benchmark parity.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Test may observe candidate proposal from samueldb-adaptive/src/controllers.rs and exact guarded manifest publication in samueldb-storage-native/src/manifest.rs, never install layout using optimizer success or patch source directly for parity. Missing full retained-version coverage, predecessor or authoritative barrier keeps candidate private/fenced; independently valid current source may remain active under its own scope. Unobserved install is not a cleanup permit.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR14 fixture: L1→L2 preserves new live row and required tombstone T under retained W pin. Candidate missing T has equal latest row set but fails independently enumerated retained coverage before manifest CAS. Retain exact root identities, old pin and activation/cleanup proof; no performance or restorable history warranted from live parity or readable artifacts alone. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L66: Dependency and authority boundary R129 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L70: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R109 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R087 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/physical_adaptation.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L28: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R112 | Review section |
| Recovery | L48: Failure decisions R112 | Review section |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/physical_adaptation.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-72DD20EB5411321A52B8-440AC05233 | 5 | evidence_group |
| TEST-72DD20EB5411321A52B8-9A4EC0A2BE | 36 | evidence_group |
| TEST-72DD20EB5411321A52B8-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R087; L17: Migrate physical layout from L1 to L2 for same read cut and compare independently canonical rows plus tombstone coverage. Corrupt layout-candidate completeness by omitting one tombstone: refuse activation even if current visible live rows match. Record root acceptance and retired-layout pins independently of efficiency score. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: Test may observe candidate proposal from samueldb-adaptive/src/controllers.rs and exact guarded manifest publication in samueldb-storage-native/src/manifest.rs, never install layout using optimizer success or patch source directly for parity. Missing full retained-version coverage, predecessor or authoritative barrier keeps candidate private/fenced; independently valid current source may remain active under its own scope. Unobserved install is not a cleanup permit.; existing IDs TEST-72DD20EB5411321A52B8-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R112; L53: For R102-S01-3, missing parent-barrier response observation is Incomplete only when instrumentation was absent; explicitly observed uncertain barrier is a reached case with required safe non-adoption. Report Fail if reached uncertainty is converted into verified activation, and Unsupported for disabled layout migration. Retain original candidate/root and pin evidence, rerun after exact authority resolution on isolated reproduction rather than reclaiming ambiguous stage. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R134; L77: WR14 fixture: L1→L2 preserves new live row and required tombstone T under retained W pin. Candidate missing T has equal latest row set but fails independently enumerated retained coverage before manifest CAS. Retain exact root identities, old pin and activation/cleanup proof; no performance or restorable history warranted from live parity or readable artifacts alone. NotRun.; existing IDs TEST-72DD20EB5411321A52B8-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified migration/codec/cache proposal and independent protected coverage oracle → observed integration evidence. Design boundary, not a verified Rust API.

Controlling and related design paths: [223-p072-adaptive-storage-migration.md](../../docs/implementation/223-p072-adaptive-storage-migration.md) · [224-p073-adaptive-lossless-compression.md](../../docs/implementation/224-p073-adaptive-lossless-compression.md) · [225-p074-scoped-cache-admission.md](../../docs/implementation/225-p074-scoped-cache-admission.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md).

### Normative behaviour and paired acceptance

**REQ-72DD20EB5411321A52B8-R154-01.** MUST assess retained dependency/reader coverage and exact typed parity before owner activation

**TEST-72DD20EB5411321A52B8-R154-01 (NotRun; verifies REQ-72DD20EB5411321A52B8-R154-01).** Migration latest rows equal but required historical c4 missing; fail parity despite speed improvement, verify old root/pin remains. (NotRun).

**REQ-72DD20EB5411321A52B8-R154-02.** MUST treat unknown publication/barrier outcome as unresolved and protect both candidates until owner resolution

**TEST-72DD20EB5411321A52B8-R154-02 (NotRun; verifies REQ-72DD20EB5411321A52B8-R154-02).** Inject lost activation response for M7→M8; no test-runner repoint, reclaim or declared rollback before exact owner resolution. (NotRun).

### Applicability and remaining decisions

Later physical migration/compression/cache. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Compare before/after logical row oracle, exact bytes after decompression and independently owned cache scope. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [223-p072-adaptive-storage-migration.md](../../docs/implementation/223-p072-adaptive-storage-migration.md) · [224-p073-adaptive-lossless-compression.md](../../docs/implementation/224-p073-adaptive-lossless-compression.md) · [225-p074-scoped-cache-admission.md](../../docs/implementation/225-p074-scoped-cache-admission.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [adaptive_shadow_and_rollback.contract.md](adaptive_shadow_and_rollback.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [433-r102-complete-end-to-end-coverage-and-first-build.md](../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md).

**REQ-72DD20EB5411321A52B8-R193-01.** A physical migration or compression advisory MUST NOT change visible semantics or grant cross-scope cache access.

**TEST-72DD20EB5411321A52B8-R193-01 (NotRun; verifies REQ-72DD20EB5411321A52B8-R193-01).** Freeze rows [(1,9),(2,7)] and a pin on generation A; candidate B omits key 2 or fails lossless roundtrip, no promotion. A-cache entry cannot hit for unrelated B scope merely because key matches. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P072–P074 storage migration, qualified lossless compression and scoped cache..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

ADVISORY-LOCAL1 exact synthetic compression and cache eligibility observations only. New independently proposed verification-only attachment: existing source tests/integration/physical_adaptation.rs as one private child module of crates/samueldb-adaptive/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector adaptive-local1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/physical_adaptation.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-adaptive/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-adaptive/src/lib.contract.md) · [compression_advisor.contract.md](../../crates/samueldb-adaptive/src/compression_advisor.contract.md).

**REQ-72DD20EB5411321A52B8-R196-01.** Compression/caching advice MUST bind verified parity and current tenant-scoped evidence, no actual provider state.

**TEST-72DD20EB5411321A52B8-R196-01 (NotRun; verifies REQ-72DD20EB5411321A52B8-R196-01).** NotRun: AL09 baseline100+10=110 and candidate60+25+20=105 yields 5-byte saving advice with complete reader/parity evidence; cost115 no saving. AL08 A,B,A reuse distance1 for last A, first A/B Unknown; pinned80 target70 ineligible. Independent sums and reuse count, zero mutation. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual codec, lossless migration, cache owner activation held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/physical_adaptation.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-PHYSICAL_ADAPTATION. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-72DD20EB5411321A52B8-R197-01.** Preserve exact approved role tests/integration/physical_adaptation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-72DD20EB5411321A52B8-R197-01 (NotRun; verifies REQ-72DD20EB5411321A52B8-R197-01).** RV197-APPROVAL: compare exact tests/integration/physical_adaptation.contract.md membership and scope VERIFY-PHYSICAL_ADAPTATION with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-72DD20EB5411321A52B8-R233-01.** Private lib child invokes actual cache and compression advisory owner transforms. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-72DD20EB5411321A52B8-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL08 independent recency count and cross-tenant/pinned veto; AL09 exact measured totals, missing/invalid evidence. Verify selected actual source and default-off graph separately, no production qualification.
