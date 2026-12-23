---
document_id: "SDB-DOC-C472BFFAC5C51142F019"
title: "Contract: tests/fault/online_index_cutover.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "tests/fault/online_index_cutover.rs"
contract_level: 5
design_path: "tests/fault/online_index_cutover.contract.md"
implementation_path: "tests/fault/online_index_cutover.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C472BFFAC5C51142F019-R153-01","REQ-C472BFFAC5C51142F019-R153-02","REQ-C472BFFAC5C51142F019-R193-01","REQ-C472BFFAC5C51142F019-R197-01","REQ-C472BFFAC5C51142F019-R198-01"]
test_ids: ["TEST-C472BFFAC5C51142F019-17CB705FB6","TEST-C472BFFAC5C51142F019-1E280BA628","TEST-C472BFFAC5C51142F019-F5B96A5FE9","TEST-C472BFFAC5C51142F019-R153-01","TEST-C472BFFAC5C51142F019-R153-02","TEST-C472BFFAC5C51142F019-R193-01","TEST-C472BFFAC5C51142F019-R197-01","TEST-C472BFFAC5C51142F019-R198-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "215cb81c8b2a8ee11658eee3094242b98594d2fe1224f2a7a565878819e5f6a0"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "73d1991785880472926c6a392786f454e6c7e962c377c23bd72ea151711348c0"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-C472BFFAC5C51142F019-F5B96A5FE9"],"verification":["TEST-C472BFFAC5C51142F019-F5B96A5FE9"]}}
paired_requirement_tests: [{"requirement":"REQ-C472BFFAC5C51142F019-R153-01","test":"TEST-C472BFFAC5C51142F019-R153-01","status":"NotRun"},{"requirement":"REQ-C472BFFAC5C51142F019-R153-02","test":"TEST-C472BFFAC5C51142F019-R153-02","status":"NotRun"},{"requirement":"REQ-C472BFFAC5C51142F019-R193-01","test":"TEST-C472BFFAC5C51142F019-R193-01","status":"NotRun"},{"requirement":"REQ-C472BFFAC5C51142F019-R197-01","test":"TEST-C472BFFAC5C51142F019-R197-01","status":"NotRun"},{"requirement":"REQ-C472BFFAC5C51142F019-R198-01","test":"TEST-C472BFFAC5C51142F019-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified P071 commit-aligned capture/activation and stable generation pinning."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact private test attachment to approved IX-BTREE-F1. Real commit-aligned P071 capture, physical page update/CAS, root authority, generation pins and quarantine remain independently held. Rust NotRun."}
approved_design_scopes: ["VERIFY-ONLINE-INDEX-FIXTURE-CUTS: D4 scoped; runtime NotRun"]
---

# Contract: tests/fault/online_index_cutover.rs

**Proposed Safe Rust test source, not implemented.** Owner: testkit. [Controlling acceptance](../../docs/implementation/208-p071-online-index-qualification.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Independent fixtures
Require complete coverage through watermark and safe rollback with failed cutover or pinned readers. Include negative, interruption and recovery cases in the controlling design; assert no unauthorized output, duplicate effect or unaccounted resource where relevant.

## Commit-aligned online index cutover (R070)

Test duplicate postings and multirow delta, unchanged key with refreshed version, unrelated commit coverage, divergent duplicate replay and crash around coupled progress. Compare elective switch with integrity quarantine after a pinned reader starts; ensure separate admission, revocation and retention outcomes.

## Scoped compatibility and fault schedules (R082)

At W4 seed one posting; W5 retains the indexed key but changes row version, then W6 is a proved no-effect. Without W6 coverage refuse activation at W6 even with matching row count. After complete coverage, race stale candidate CAS against newer activation and verify old reader pin independently of new admission.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-020](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-020).

Allow index candidate enumeration independently of final authorization and visibility. Mark one posting stale after row supersession and another missing via unproved coverage; validate every admitted authoritative row/version upstream of release. Prefer exact authorized source fallback when qualified or explicit refusal, not silent omission nor treating index as data owner.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Run an admitted exact key ordering over source rows (1,A),(2,B),(3,C). Build W7, then at W8 replace row 2 payload with D without changing index key. Exact admitted reader observes D under verified W8 or still B under explicitly pinned W7; no W8 manifest with stale row-version witness. Simulate missing verified last delta and block promotion even if key counts match. Emit expected/observed coverage and catalog CAS evidence.

## Paired interface R089 · V04

[Integration rule V04](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v04) · [Counterpart](../../tests/fault/serializable_predicate_fences.contract.md).

V04 index half paired with serializable-predicate fixture: build from qualifying V3 root, then observe committed replacement V4 with key 25 unchanged. Incomplete reflected postings cannot certify V4 cut if only the old version witness is present; complete exact delta allows V4, old qualified snapshot may still use V3. Emit catalog generation, root cut, affected witness and public comparison result, plus stale activation refusal after competing publication.

## Implementation acceptance R094-TESTS-16

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A16 condition: candidate W8 has logically matching key set with one obsolete posting version, and W7 is verified for old pin. Interrupt before generation CAS and withhold required version refresh. No W8 promotion, W7 reader retained. Discard uncommitted candidate only after ownership resolution. Emit per-delta coverage and exact stale/unsupported refusal; positive all deltas activates only against correct predecessor.

## End-to-end schedule R099-V03-2

[Implementation schedule V03](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v03) · [Step 1](../../tests/integration/kv_cas_and_pinned_range.contract.md#end-to-end-schedule-r099-v03-1) · [Step 3](../../tests/integration/storage_reorganization_and_repair.contract.md#end-to-end-schedule-r099-v03-3). Documentary acceptance only; not executed.

V03 fault hook: build candidate at C1 and advance intended activation to C2 without applying exact c replacement delta. Pause at activation CAS; count of postings still two but expected row version witness differs. Refuse candidate activation, retain proven C1 pins, and clean losing private staging only under exact ownership. Positive complete delta and correct predecessor activate as specified.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

R099-V03 signoff requires source cuts C1/C2, same-target index provider/version and expected row-version delta digest independent of builder inventory. Stale posting evidence must not activate C2 merely because row/key counts match. Make positive eligible cutover and retained old pin separately observable; absent attempted-CAS or independent authoritative-scan evidence marks Incomplete.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-index-api/src/index_provider.rs and samueldb-catalog/src/metadata.rs plus separately authorized source scan before enabling the C1/C2 candidate-delta fixture. Build and prove coverage, then intercept current-generation activation only in test scope, and finally expose result to independent authoritative-scan consumer. Missing exact delta or activation guard observation blocks cutover signoff; do not add public stale-index or activation overrides.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R099-V03-2: unchanged indexed key and old posting witness cannot certify C2 without exact replacement delta. Reached activation under incomplete coverage is Fail even if query values resemble source. Missing CAS/current-cut observer is Incomplete, not assumed safe staging. Preserve immutable candidate and old reader pin evidence while authorized owner detaches failed stage; rerun fresh clone from original verified cut.

## Master clause reconciliation R120 M50-010

[Pinned master clause M50-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2990-L2990) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m50-010). Reviewed-partial; design only, runtime NotRun.

Concurrency evidence covers independent old reader pinned at C1, candidate build from C1, source mutation to C2 and competing activation. Schedule exact pauses before CAS and verify no new reader sees stale posting as C2, while C1 pin remains valid until drain. Match actual observed gates and authoritative scan outputs, not thread timing or row count. This optional index scenario cannot qualify every concurrent path or default pilot behavior.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later optional online index/cutover profile. Require candidate/source coverage with exact versions across applied deltas, current generation CAS and prior-reader pin accounting. If unavailable, keep static existing owner or exact authoritative scan only where already permitted, otherwise refuse; never expose stale index as completed current cut. No assumption that first G1-V needs or qualifies online index tooling.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Observe candidate coverage from samueldb-index-api/src/index_provider.rs and coherent activation through samueldb-catalog/src/metadata.rs with authoritative source versions. Test rig cannot swap actual catalog pointer to create a winning case or use candidate count as its own reference. Omit one complete changed version under same index key and require verified catalog refusal with old root/pin unchanged until valid CAS.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ12 coverage worksheet: base W4 posting key K has visible version v1; W5 keeps K but replaces value v2 and W6 has independent no-effect progress. Omit version replacement or W6 coverage separately; no exact W6 activation from two matching row counts. Preserve actual generation CAS, scan-based expected postings and independent old-reader retention evidence. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: Scoped compatibility and fault schedules (R082) | Review section |
| Ownership | L76: Dependency and authority boundary R126 | Review section |
| Does not own | L76: Dependency and authority boundary R126 | Review section |
| Requirements | L16: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L50: literal candidate | Review context |
| Dependencies | L52: Build prerequisites and handoff R109 | Review section |
| Data model | L86: literal candidate | Review context |
| Interfaces | L22: Implementation handoff R086 | Review section |
| Behaviour | L20: literal candidate | Review context |
| Integration | L22: Implementation handoff R086 | Review section |
| Concurrency | L32: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L26: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L58: Failure decisions R114 | Review section |
| Recovery | L58: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L12: Scoped compatibility and fault schedules (R082) | Review section |
| Observability | L46: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Contract: tests/fault/online_index_cutover.rs | Review section |
| Acceptance criteria | L34: Implementation acceptance R094-TESTS-16 | Review section |
| Traceability | L1: Contract: tests/fault/online_index_cutover.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-C472BFFAC5C51142F019-17CB705FB6 | 5 | evidence_group |
| TEST-C472BFFAC5C51142F019-1E280BA628 | 46 | evidence_group |
| TEST-C472BFFAC5C51142F019-F5B96A5FE9 | 82 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L23–28, Implementation handoff R086; L27: Run an admitted exact key ordering over source rows (1,A),(2,B),(3,C). Build W7, then at W8 replace row 2 payload with D without changing index key. Exact admitted reader observes D under verified W8 or still B under explicitly pinned W7; no W8 manifest with stale row-version witness. Simulate missing verified last delta and block promotion even if key counts match. Emit expected/observed coverage and catalog CAS evidence. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L77–82, Dependency and authority boundary R126; L81: Observe candidate coverage from samueldb-index-api/src/index_provider.rs and coherent activation through samueldb-catalog/src/metadata.rs with authoritative source versions. Test rig cannot swap actual catalog pointer to create a winning case or use candidate count as its own reference. Omit one complete changed version under same index key and require verified catalog refusal with old root/pin unchanged until valid CAS.; existing IDs TEST-C472BFFAC5C51142F019-F5B96A5FE9 | Review applicability and completeness |
| Failure/recovery | L59–64, Failure decisions R114; L63: R099-V03-2: unchanged indexed key and old posting witness cannot certify C2 without exact replacement delta. Reached activation under incomplete coverage is Fail even if query values resemble source. Missing CAS/current-cut observer is Incomplete, not assumed safe staging. Preserve immutable candidate and old reader pin evidence while authorized owner detaches failed stage; rerun fresh clone from original verified cut. | Review applicability and completeness |
| Acceptance evidence | L83–89, Implementation evidence packet R132; L87: VQ12 coverage worksheet: base W4 posting key K has visible version v1; W5 keeps K but replaces value v2 and W6 has independent no-effect progress. Omit version replacement or W6 coverage separately; no exact W6 activation from two matching row counts. Preserve actual generation CAS, scan-based expected postings and independent old-reader retention evidence. NotRun.; existing IDs TEST-C472BFFAC5C51142F019-F5B96A5FE9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Independent test fixture compares pinned source authoritative scan and complete delta-coverage interval against candidate index generations and activation evidence; old reader pins, expected predecessor, exact comparator and version basis remain visible.

Controlling and related design paths: [208-p071-online-index-qualification.md](../../docs/implementation/208-p071-online-index-qualification.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [lib.contract.md](../../crates/samueldb-index-api/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-C472BFFAC5C51142F019-R153-01.** MUST bind exact source cut, descriptor/comparator, complete delta interval and exact candidate-generation proof before activation; equal row counts/hashes without required key/version and no-effect progress coverage cannot establish complete current index.

**TEST-C472BFFAC5C51142F019-R153-01 (NotRun; verifies REQ-C472BFFAC5C51142F019-R153-01).** Base W4 key K v1, W5 replacement K v2, W6 independent no-effect progress. Omit W5 replacement or W6 coverage separately; each rejects W6 qualification although counts match. Positive all ordered required effects and version witness compare against independent authoritative scan.

**REQ-C472BFFAC5C51142F019-R153-02.** MUST prove activation is one compare-and-set against expected generation and preserve authorized old-reader pin until actual release. Partial/cancelled/stale candidate cannot displace selected predecessor or grant authoritative absence.

**TEST-C472BFFAC5C51142F019-R153-02 (NotRun; verifies REQ-C472BFFAC5C51142F019-R153-02).** Pause candidate validation, advance selected index generation via other owner, then submit old candidate; CAS refuses and prior/new selected reader views stay coherent. Restart validation under current expected generation; after successful activation old reader uses old pinned index or authorized same-cut scan, release only last pin.

### Applicability and remaining decisions

Index owner produces candidate evidence; catalog/transaction owner controls visibility and authoritative row predicates. No query/storage commit or fallback authorization inferred.

**Open before D4:** Actual P071 target profile, independent authoritative scan and delta/reader ownership instrumentation remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use independent base-plus-change history with exact captured index generation and pinned reader identity. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [208-p071-online-index-qualification.md](../../docs/implementation/208-p071-online-index-qualification.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [serializable_predicate_fences.contract.md](serializable_predicate_fences.contract.md) · [425-r094-implementation-acceptance-cards.md](../../docs/implementation/425-r094-implementation-acceptance-cards.md) · [430-r099-end-to-end-schedules-round-two.md](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md) · [kv_cas_and_pinned_range.contract.md](../integration/kv_cas_and_pinned_range.contract.md).

**REQ-C472BFFAC5C51142F019-R193-01.** A cutover MUST not promote an index missing any committed delta through its declared watermark.

**TEST-C472BFFAC5C51142F019-R193-01 (NotRun; verifies REQ-C472BFFAC5C51142F019-R193-01).** Base key 1→A followed by committed 2→B before watermark. Candidate omits B: deny activation and preserve old generation. Existing reader pin retains old generation; compare candidate coverage against independent map, not lookup of key 1 alone. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified P071 commit-aligned capture/activation and stable generation pinning..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-index-btree/src/lib.rs under exact default-off ix-btree-f1 selected native library/unit invocation, relative path ../../../tests/fault/online_index_cutover.rs resolves to original tests/fault/online_index_cutover.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun.

Use two separately admitted complete original fixture snapshots in approved IX-BTREE-F1. Reference oracle is an independent fixed row identity table, not the provider scan or output. W4 source rows R1:key b,version1; R2:key b,version1; R3:key c,version1. W5 committed delta fixture: R1 key b→d/version2; R2 removed; R3 same key c/version2; W6 independently explicit complete no-effect fixture. Original complete expected new inventory W6 R1:d,v2 and R3:c,v2. Test-only ledger reducer checks contiguous expected W5/W6 complete terminal records by exact ordered IDs, applies one final row change per stable row identity (before identity/version/key matches original fixture, after exact intended record), preserves unchanged key but refreshes version in independently expected truth table, explicit no-effect advances coverage; duplicate equal replay no-op, divergent replay invalid; missing W6 cannot supply complete cut. It does not implement actual online delta capture/publication. Invoke approved B-tree immutable bulk build separately over authoritative supplied complete snapshots W4 and W6, not via a hypothetical live cutover. At each, independent expected table yields exact ordered candidate IDs under key interval [b,e): W4=R1,R2,R3, W6=R3,R1; equality b W4=R1,R2, W6 empty; W6 equality c R3. Compare actual candidate list including original cut/generation witness, not provider-derived expected data. An old independently borrowed immutable W4 stage still reads W4; a W6 query bound to W4 stage refuses before result. Missing W6 terminal, missing R3 from actual W6 input, wrong expected generation or interruption before full result rejects completion. Row-version freshness verified in independent fixture truth/coverage, not claimed as IX-BTREE-F1 provider result field. No live pin or owner CAS, no mutation, no actual P071 requirement approval. Positive test demonstrates complete original-fixture order/set parity across two separately supplied cuts and refusal to treat stale stage as new cut.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [lib.contract.md](../../crates/samueldb-index-btree/src/lib.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-index-btree/Cargo.toml.contract.md) · [208-p071-online-index-qualification.md](../../docs/implementation/208-p071-online-index-qualification.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-C472BFFAC5C51142F019-R197-01.** Online-index verification leaf MUST exercise approved actual complete fixture B-tree retrieval at two independent closed cuts and compare against independent exact committed-delta truth, never claim live cutover.

**TEST-C472BFFAC5C51142F019-R197-01 (NotRun; verifies REQ-C472BFFAC5C51142F019-R197-01).** OI01 W4 range and equality vs W6 exact changed results; OI02 no-effect watermark and refreshed version in oracle; OI03 missing/foreign cut or stale stage fails; no claimed catalog CAS. Actual Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact private test attachment to approved IX-BTREE-F1. Real commit-aligned P071 capture, physical page update/CAS, root authority, generation pins and quarantine remain independently held. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/fault/online_index_cutover.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): VERIFY-ONLINE-INDEX-FIXTURE-CUTS. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C472BFFAC5C51142F019-R198-01.** Preserve exact approved role tests/fault/online_index_cutover.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C472BFFAC5C51142F019-R198-01 (NotRun; verifies REQ-C472BFFAC5C51142F019-R198-01).** RV198-APPROVAL: compare exact tests/fault/online_index_cutover.contract.md membership and scope VERIFY-ONLINE-INDEX-FIXTURE-CUTS with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Owner-approved actual Btree fixture verification

Actual selected verification exercises independent finite W4/W5/W6 fixture truth, contiguous complete terminals, same exact prior version/key, explicit no-effect W6, equal replay idempotence and divergent/missing terminal refusal. Genuine independent typed fixture values supplied to two separate immutable actual owner stages; W4 range R1/R2/R3, equality R1/R2; W6 range R3/R1, equality b empty and c R3. Exact candidate cut/generation, old stage survives, wrong generation, stale stage, missing row inventory and cancellation refuse. Checked stage/candidate/value releases and empty retained ledger. No live pin, provider delta ingestion, physical page mutation or catalog CAS/publish qualification.
