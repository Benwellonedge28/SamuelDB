---
document_id: "SDB-DOC-3D0E3094DD91566774B1"
title: "Contract: tests/integration/storage_reorganization_and_repair.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/storage_reorganization_and_repair.rs"
contract_level: 5
design_path: "tests/integration/storage_reorganization_and_repair.contract.md"
implementation_path: "tests/integration/storage_reorganization_and_repair.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3D0E3094DD91566774B1-R154-01","REQ-3D0E3094DD91566774B1-R154-02","REQ-3D0E3094DD91566774B1-R193-01","REQ-3D0E3094DD91566774B1-R196-01","REQ-3D0E3094DD91566774B1-R197-01"]
test_ids: ["TEST-3D0E3094DD91566774B1-440AC05233","TEST-3D0E3094DD91566774B1-C1C70FE99F","TEST-3D0E3094DD91566774B1-EE18F1FF61","TEST-3D0E3094DD91566774B1-R154-01","TEST-3D0E3094DD91566774B1-R154-02","TEST-3D0E3094DD91566774B1-R193-01","TEST-3D0E3094DD91566774B1-R196-01","TEST-3D0E3094DD91566774B1-R197-01"]
referenced_requirement_ids: ["P013","P014","P016","P099"]
prior_document_sha256: "e5c832ce87a1e862c26a9e9d66134e527e44f8996e6feb5da7414bc02213d186"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "855c896b47d0bd088afc4f1f4a4c9b8d0a38ca6023240cd1f735ced1122b1b33"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-3D0E3094DD91566774B1-EE18F1FF61"],"verification":["TEST-3D0E3094DD91566774B1-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-3D0E3094DD91566774B1-R154-01","test":"TEST-3D0E3094DD91566774B1-R154-01","status":"NotRun"},{"requirement":"REQ-3D0E3094DD91566774B1-R154-02","test":"TEST-3D0E3094DD91566774B1-R154-02","status":"NotRun"},{"requirement":"REQ-3D0E3094DD91566774B1-R193-01","test":"TEST-3D0E3094DD91566774B1-R193-01","status":"NotRun"},{"requirement":"REQ-3D0E3094DD91566774B1-R196-01","test":"TEST-3D0E3094DD91566774B1-R196-01","status":"NotRun"},{"requirement":"REQ-3D0E3094DD91566774B1-R197-01","test":"TEST-3D0E3094DD91566774B1-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P013/P014/P016 protected reorg, compaction and corruption isolation."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"protected page reorg, physical repair and durable compaction provider held."}
approved_design_scopes: ["VERIFY-STORAGE_REORGANIZATION_AND_REPAIR: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/storage_reorganization_and_repair.rs

**Proposed test source, design only.** Owner: testkit. [P013](../../docs/implementation/233-p013-protected-page-reorganization.md) · [P014](../../docs/implementation/234-p014-compaction-retention-proof.md) · [P016](../../docs/implementation/235-p016-corruption-isolation.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent boundary fixtures (R080)

Independently enumerate logical records across byte-distinct predecessor and replacement under old reader pin; test reclaim refuses while pinned. A missing required published member cannot silently trigger retired-root selection; distinguish stale-before-compare from damage-after-publication.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M41-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m41-001), [M13-012](../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-012), [M13-013](../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-013), [M12-047](../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-047).

Run qualified provider conversion with a pinned prior root, a tombstone, and an exact large decimal at a named cutoff. Inject crash before/after conditional publication; verify only unchanged logical versions at either eligible root and no retirement while old pin remains. A replacement that preserves visible row count but changes decimal precision or retained tombstone is not promotable.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Snapshot old root with two live retention pins and qualified replacement byte map. Break candidate exact-copy proof for one required version; no new root or old-object retirement. Verify successful candidate on separate cloned run, release only one pin and assert required predecessor remains. Emit CAS evidence plus precise blocking class.

## Paired interface R092 · V01

[Integration rule V01](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v01) · [Counterpart](../../tests/compatibility/storage_formats.contract.md).

V01 cutover half: build a qualified candidate readable by both compatible fixtures with current key K=7; discard only one retained tombstone T in negative clone. Root CAS may activate only exact complete verified candidate, despite both clones decoding and showing K=7. Emit source/candidate root, logical dependency coverage, barrier, pin and activation separately. No automatic fallback to a retired root on proven newer corruption.

## Implementation acceptance R097-TESTS-17

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D17 positive: candidate layout L2 proves old pin's retained row version as well as newest row, then verified install CAS advances root once. Negative replace L2 with readable same-latest-row image missing retained version before install; refuse swap, preserve old root and pin accounting. Unknown install demands authority resolution rather than cleanup by pathname. Emit logical evidence and physical generation separately.

## End-to-end schedule R099-V03-3

[Implementation schedule V03](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v03) · [Step 1](../../tests/integration/kv_cas_and_pinned_range.contract.md#end-to-end-schedule-r099-v03-1) · [Step 2](../../tests/fault/online_index_cutover.contract.md#end-to-end-schedule-r099-v03-2). Documentary acceptance only; not executed.

V03 independent observable: verify old reader c=2 and new qualified C2 reader c=3; use an independently authoritative typed scan, not index lookup as its own oracle. In withheld-delta case compare valid fallback only where admitted or explicit refusal, never stale index masquerading as latest cut. Emit old/new manifest activation and retirement blockers separately.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R099-V03-3 capture exact layout/provider target and independently typed authoritative scans at old C1 and admitted C2: c=2 and c=3 respectively. A withheld delta cannot use c=2 as C2; only separately eligible same-cut fallback or refusal is permitted. Unobserved activation CAS, actual reader cut, or retention/cleanup witness marks Incomplete, not passed based on current index counts or equal key coverage.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-storage-native/src/manifest.rs publication and samueldb-replication/src/repair.rs or separately admitted layout owner for exact stage/repair semantics. Freeze independent old root/history/receipt coverage and physical target proof before candidate building, then compare complete verified closure and conditional activate. Storage readiness consumes proof and cleanup separately; missing expected root or retained-dependency evidence blocks adoption even when ordinary values agree.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R099-V03-3: old reader sees c=2 and authorized fresh C2 sees c=3; stale index/manifest proof cannot advertise newest view. A reached wrong-cut result, speculative retired-root fallback or old-pin retirement is Fail. Missing independent authoritative scan, activation or retirement witness is Incomplete. Retain original root evidence and cleanup via exact detached identity; rerun against fresh verified candidate, not repairing original trace.

## Master clause reconciliation R117 M41-010

[Pinned master clause M41-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2832-L2832) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m41-010). Reviewed-partial; design only, runtime NotRun.

Compaction fixture owner independently enumerates live, tombstone and receipt dependencies at the exact source cut; use one live value where latest read succeeds and an older tombstone needed by retained replay. Omitting that tombstone cannot pass logical-equivalence proof just because latest rows agree. Demand observed old-reader/recovery pin retention and qualified replacement activation as distinct build/run artifacts.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later exact physical reorganization and repair. Storage/replication owners must jointly establish source and replacement owned identity, all required versions/pins, authority CAS and provider confirmation. Missing dependency or uncertain install keeps newly staged root unqualified, no promotion or speculative reclaim. Requalify manifest/provider or authority/retained-cut change independently; same live rows or old readable root cannot supply current Ready.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Observe coherent protected replacement via samueldb-storage-native/src/manifest.rs and qualified repair from samueldb-replication/src/repair.rs with independent expected retained set. Runner cannot directly repoint live root, recycle predecessor with pin active, or infer authorized transfer from byte equality. Missing current publication/proof or disposition observer fences candidate and retains exact pending custody, not provider cleanup by path.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR25 fixture: successor layout retains same visible k but positive requires an older retained tombstone plus required origin receipt under old pin. Candidate missing one dependency cannot activate even if base row parity holds. Keep old/new object identities, independent retained-set manifest, CAS/authority and exact private cleanup receipt; no deleted-content inference from attempted reclaim. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R130 | Review section |
| Does not own | L8: Independent boundary fixtures (R080) | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L40: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L40: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R087 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/storage_reorganization_and_repair.rs | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R116 | Review section |
| Recovery | L54: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R126 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/storage_reorganization_and_repair.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-3D0E3094DD91566774B1-440AC05233 | 5 | evidence_group |
| TEST-3D0E3094DD91566774B1-C1C70FE99F | 42 | evidence_group |
| TEST-3D0E3094DD91566774B1-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: Snapshot old root with two live retention pins and qualified replacement byte map. Break candidate exact-copy proof for one required version; no new root or old-object retirement. Verify successful candidate on separate cloned run, release only one pin and assert required predecessor remains. Emit CAS evidence plus precise blocking class. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R130; L77: Observe coherent protected replacement via samueldb-storage-native/src/manifest.rs and qualified repair from samueldb-replication/src/repair.rs with independent expected retained set. Runner cannot directly repoint live root, recycle predecessor with pin active, or infer authorized transfer from byte equality. Missing current publication/proof or disposition observer fences candidate and retains exact pending custody, not provider cleanup by path.; existing IDs TEST-3D0E3094DD91566774B1-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R116; L59: R099-V03-3: old reader sees c=2 and authorized fresh C2 sees c=3; stale index/manifest proof cannot advertise newest view. A reached wrong-cut result, speculative retired-root fallback or old-pin retirement is Fail. Missing independent authoritative scan, activation or retirement witness is Incomplete. Retain original root evidence and cleanup via exact detached identity; rerun against fresh verified candidate, not repairing original trace. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R134; L83: WR25 fixture: successor layout retains same visible k but positive requires an older retained tombstone plus required origin receipt under old pin. Candidate missing one dependency cannot activate even if base row parity holds. Keep old/new object identities, independent retained-set manifest, CAS/authority and exact private cleanup receipt; no deleted-content inference from attempted reclaim. NotRun.; existing IDs TEST-3D0E3094DD91566774B1-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Protected source and candidate versions/pins, owner CAS/confirmation → observed repair verdict. Design boundary, not a verified Rust API.

Controlling and related design paths: [457-r126-complete-release-index-and-dependency-boundaries.md](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [233-p013-protected-page-reorganization.md](../../docs/implementation/233-p013-protected-page-reorganization.md) · [234-p014-compaction-retention-proof.md](../../docs/implementation/234-p014-compaction-retention-proof.md) · [235-p016-corruption-isolation.md](../../docs/implementation/235-p016-corruption-isolation.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md).

### Normative behaviour and paired acceptance

**REQ-3D0E3094DD91566774B1-R154-01.** MUST require exact identity and all retained versions, not latest checksum parity

**TEST-3D0E3094DD91566774B1-R154-01 (NotRun; verifies REQ-3D0E3094DD91566774B1-R154-01).** Candidate copy correct latest value but omits historical value under live pin; fail repair qualification, retain predecessor. (NotRun).

**REQ-3D0E3094DD91566774B1-R154-02.** MUST observe independently confirmed owner activation or report uncertain; runner never repoints live root

**TEST-3D0E3094DD91566774B1-R154-02 (NotRun; verifies REQ-3D0E3094DD91566774B1-R154-02).** Lose promotion acknowledgement with replacement candidate ready; check old/candidate protected and no reclamation; only recorded owner resolution establishes chosen root. (NotRun).

### Applicability and remaining decisions

Later exact reorganization/repair. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Record pinned history frontier and old/new object evidence independent of candidate success labels. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [233-p013-protected-page-reorganization.md](../../docs/implementation/233-p013-protected-page-reorganization.md) · [234-p014-compaction-retention-proof.md](../../docs/implementation/234-p014-compaction-retention-proof.md) · [235-p016-corruption-isolation.md](../../docs/implementation/235-p016-corruption-isolation.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

**REQ-3D0E3094DD91566774B1-R193-01.** Compaction MUST NOT discard data needed by a live qualified pin or publish corrupted replacement.

**TEST-3D0E3094DD91566774B1-R193-01 (NotRun; verifies REQ-3D0E3094DD91566774B1-R193-01).** Two roots old r1 x=7, new r2 x=8; hold reader pin r1. Reorg candidate missing required version r1 is not promotable for claimed coverage, and corrupt required object yields scoped unavailable, not invented current value. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P013/P014/P016 protected reorg, compaction and corruption isolation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

LSM-V1 immutable supplied run compaction reference candidate only. New independently proposed verification-only attachment: existing source tests/integration/storage_reorganization_and_repair.rs as one private child module of crates/samueldb-storage-lsm/src/compaction.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector lsm-v1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/storage_reorganization_and_repair.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-storage-lsm/Cargo.toml.contract.md) · [compaction.contract.md](../../crates/samueldb-storage-lsm/src/compaction.contract.md).

**REQ-3D0E3094DD91566774B1-R196-01.** Pure candidate compaction MUST preserve exact visible winners at required captured generation, with no live root publication or reclamation.

**TEST-3D0E3094DD91566774B1-R196-01 (NotRun; verifies REQ-3D0E3094DD91566774B1-R196-01).** NotRun: LS-04 K versions10=Put100,8=Delete,5=Put50,2=Put20 at F6 retain10,8,5; H6,7→50; H8,9→absence; H10→100. F0 retains all. Divergent duplicate v8 invalid; second-pass denied retains predecessor intact. Independent winning sequence, no actual publisher. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** protected page reorg, physical repair and durable compaction provider held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/storage_reorganization_and_repair.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-STORAGE_REORGANIZATION_AND_REPAIR. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3D0E3094DD91566774B1-R197-01.** Preserve exact approved role tests/integration/storage_reorganization_and_repair.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3D0E3094DD91566774B1-R197-01 (NotRun; verifies REQ-3D0E3094DD91566774B1-R197-01).** RV197-APPROVAL: compare exact tests/integration/storage_reorganization_and_repair.contract.md membership and scope VERIFY-STORAGE_REORGANIZATION_AND_REPAIR with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — exact LSM-V1 private verification child

**REQ-3D0E3094DD91566774B1-R234-01.** Attach this existing registered source position only as private selected LSM-V1 unit module in compaction.rs. Verify actual complete immutable run compaction, exact retained-floor visibility, conflict and canonical frame controls; no live reclamation or publisher.

**TEST-3D0E3094DD91566774B1-R234-01 (NotRun in design; verifies REQ-3D0E3094DD91566774B1-R234-01).** Exact visible boundary sequence and same-run Bloom/duplicate controls, checked resource settlement; actual execution evidence separate.
