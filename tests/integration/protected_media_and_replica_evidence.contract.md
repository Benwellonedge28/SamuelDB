---
document_id: "SDB-DOC-CD3286F65B9A58CE948A"
title: "Contract: tests/integration/protected_media_and_replica_evidence.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "tests/integration/protected_media_and_replica_evidence.rs"
contract_level: 5
design_path: "tests/integration/protected_media_and_replica_evidence.contract.md"
implementation_path: "tests/integration/protected_media_and_replica_evidence.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CD3286F65B9A58CE948A-R154-01","REQ-CD3286F65B9A58CE948A-R154-02","REQ-CD3286F65B9A58CE948A-R193-01","REQ-CD3286F65B9A58CE948A-R197-01","REQ-CD3286F65B9A58CE948A-R198-01"]
test_ids: ["TEST-CD3286F65B9A58CE948A-440AC05233","TEST-CD3286F65B9A58CE948A-C0A1699B44","TEST-CD3286F65B9A58CE948A-E92D4DB7BD","TEST-CD3286F65B9A58CE948A-R154-01","TEST-CD3286F65B9A58CE948A-R154-02","TEST-CD3286F65B9A58CE948A-R193-01","TEST-CD3286F65B9A58CE948A-R197-01","TEST-CD3286F65B9A58CE948A-R198-01"]
referenced_requirement_ids: ["P015","P017","P018"]
prior_document_sha256: "aac6b37db40f4c1f194c915e026f8308e09a1c373e7b5764ad16f724a9113f42"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "68926dc56ba8534b381436c6d1a9a6c5db3766b5e33917ee04afb8a3df7edcbe"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-CD3286F65B9A58CE948A-E92D4DB7BD"],"verification":["TEST-CD3286F65B9A58CE948A-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-CD3286F65B9A58CE948A-R154-01","test":"TEST-CD3286F65B9A58CE948A-R154-01","status":"NotRun"},{"requirement":"REQ-CD3286F65B9A58CE948A-R154-02","test":"TEST-CD3286F65B9A58CE948A-R154-02","status":"NotRun"},{"requirement":"REQ-CD3286F65B9A58CE948A-R193-01","test":"TEST-CD3286F65B9A58CE948A-R193-01","status":"NotRun"},{"requirement":"REQ-CD3286F65B9A58CE948A-R197-01","test":"TEST-CD3286F65B9A58CE948A-R197-01","status":"NotRun"},{"requirement":"REQ-CD3286F65B9A58CE948A-R198-01","test":"TEST-CD3286F65B9A58CE948A-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P015 media retention, P017 replica repair and P018 protected backup."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact verification-only attachment to approved BKP-CUT-V1. Actual protected restore, physical replica repair, media extraction, cryptographic digest/tag/key custody and real reader adoption remain unqualified. Rust NotRun."}
approved_design_scopes: ["VERIFY-PROTECTED-MEDIA-CUSTODY: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/protected_media_and_replica_evidence.rs

**Proposed test source, design only.** Owner: testkit. [P015](../../docs/implementation/252-p015-media-payload-retention.md) · [P017](../../docs/implementation/253-p017-replica-repair-evidence.md) · [P018](../../docs/implementation/254-p018-portable-protected-backup.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Hold approved artifact revision at R1 while enrolling a candidate replica carrying matching payload but different claimed lineage. Digest match alone does not allow repair; require exact admitted object and proof scope. Verify zero new extractors invoked during authorized restore and distinguish staged from active custody.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Stage same byte digest under distinct asset revisions, with only named R1 approved by replica manifest and R2 described by untrusted local alias. Recover and read R1 under independently authorized target scope; no alias can attach that custody proof to R2. Hold old replica during adoption and retain its exact charge until qualified close. Emit object, revision, scope, and target-readiness checks independently.

## Paired interface R090 · E12

[Integration rule E12](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e12) · [Counterpart](../../tests/integration/governance_authority.contract.md).

E12 restore half paired with governance_authority: positive verified restore reconstructs named R1 without invoking a processor, and admitted target retention is proved before old custody release. A same-byte but wrong-lineage candidate cannot establish R1 recovery; refuse adoption while preserving source pin even if opening raw ciphertext structurally succeeds. Emit source/candidate revision witnesses, exact processor-call count and authorized readiness without leaking raw protected bytes.

## Implementation acceptance R096-TESTS-19

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C19 fixture: two protected revisions have byte-equal payload but independent custody records. Restore R1 under approved manifest; attempt to install R2's otherwise valid evidence as R1 proof at readiness fence. Refuse without touching source pins or invoking extractors. Positive exact lineage and target authority reconstruct R1; disclose only scoped witness class, not source secret metadata.

## End-to-end schedule R099-V06-1

[Implementation schedule V06](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v06) · [Step 2](../../tests/fault/protected_storage.contract.md#end-to-end-schedule-r099-v06-2) · [Step 3](../../tests/integration/governance_authority.contract.md#end-to-end-schedule-r099-v06-3). Documentary acceptance only; not executed.

V06 setup: independently approved protected R1 original-byte object and separate same-byte R2 with different custody/typed lineage. Freeze R1 exact scope, target root intent and source retention pin. Trusted evidence inventory expects R1 wrapper/proof and matching adopt lineage, not just byte digest.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V06-1 attach exact protected-provider target/custody profile, distinct immutable R1/R2 and independently expected wrapper proof and retained pin. Same-byte R2 cannot act as R1 provenance when target staging accepts bytes. Missing independent target-authority or pin retention observer yields Incomplete, not confirmation that cryptographic content equality establishes approved custody.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require exact media lineage through samueldb-model/src/media/revision.rs and physical replica verification at samueldb-replication/src/verification.rs under independently admitted protection/custody profiles. Freeze R1/R2 same-byte but distinct identity fixture before restore staging and authorized adoption gates. Recovery/governance consumers read matching proof, actual target scope and retained source pin separately; unavailable custody or exact lineage transfer observation blocks repair adoption.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R099-V06-1: admit R1 only with exact authorized scoped lineage; same-byte R2 witness correctly refuses target custody/adoption. Reached Ready or release of R1 pin under substituted proof is Fail. Missing current target authority or retention observer makes Incomplete. Preserve independent scoped R1/R2 proof custody and rerun on fresh isolated target under same exact verified source, never rewrite lineage for a passed result.

## Master clause reconciliation R119 M44-009

[Pinned master clause M44-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2881-L2881) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m44-009). Reviewed-partial; design only, runtime NotRun.

Backup confidentiality fixture owner gives matching media bytes separate authorized protected scopes and stages one verified R1 archive under its declared target custody. No-key or wrong-scope verifier may report only admitted structural observations; it cannot read typed data, confirmation of inaccessible media, or plaintext-derived proof. Independent approved custody grants permit only scoped authorized verification without processing or rewrapping under an older trust fallback.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later protection plus media/replica scopes, separately admitted. Custody and revision owners must prove exact target scope, current immutable lineage, matching cut and retained outcomes independent of equal bytes. Missing evidence keeps target staged or affected repair unavailable with source pins protected. Requalify keys/provider/current membership or revision custody changes before activation; read verification never grants writable promotion.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Observe immutable revision under samueldb-model/src/media/revision.rs and exact repair evidence via samueldb-replication/src/verification.rs. Synthetic bytes and matching selector values do not authorize reattachment of R2 custody to R1, access to source vault or a direct target installation. Missing exact scoped lineage/current protection witness keeps staged target unavailable and retains original custody resources.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR18 fixture: synthetic R1/R2 byte-equal originals with distinct protected lineage. Restore authorized R1 using trusted scoped cut; R2 candidate proof cannot establish R1 restoration or clear old pin. Keep protected artifact identity/digest, matched authority, distinct target-readiness and zero processor invocation evidence. Test working copies remain synthetic and isolated. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L66: Dependency and authority boundary R129 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L52: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R111 | Review section |
| Data model | L34: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R086 | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/protected_media_and_replica_evidence.rs | Review section |
| Concurrency | L28: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L22: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R116 | Review section |
| Recovery | L48: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L1: Contract: tests/integration/protected_media_and_replica_evidence.rs | Review section |
| Testing | L1: Contract: tests/integration/protected_media_and_replica_evidence.rs | Review section |
| Acceptance criteria | L1: Contract: tests/integration/protected_media_and_replica_evidence.rs | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CD3286F65B9A58CE948A-440AC05233 | 5 | evidence_group |
| TEST-CD3286F65B9A58CE948A-C0A1699B44 | 36 | evidence_group |
| TEST-CD3286F65B9A58CE948A-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R086; L17: Stage same byte digest under distinct asset revisions, with only named R1 approved by replica manifest and R2 described by untrusted local alias. Recover and read R1 under independently authorized target scope; no alias can attach that custody proof to R2. Hold old replica during adoption and retain its exact charge until qualified close. Emit object, revision, scope, and target-readiness checks independently. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: Observe immutable revision under samueldb-model/src/media/revision.rs and exact repair evidence via samueldb-replication/src/verification.rs. Synthetic bytes and matching selector values do not authorize reattachment of R2 custody to R1, access to source vault or a direct target installation. Missing exact scoped lineage/current protection witness keeps staged target unavailable and retains original custody resources.; existing IDs TEST-CD3286F65B9A58CE948A-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R116; L53: R099-V06-1: admit R1 only with exact authorized scoped lineage; same-byte R2 witness correctly refuses target custody/adoption. Reached Ready or release of R1 pin under substituted proof is Fail. Missing current target authority or retention observer makes Incomplete. Preserve independent scoped R1/R2 proof custody and rerun on fresh isolated target under same exact verified source, never rewrite lineage for a passed result. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R134; L77: WR18 fixture: synthetic R1/R2 byte-equal originals with distinct protected lineage. Restore authorized R1 using trusted scoped cut; R2 candidate proof cannot establish R1 restoration or clear old pin. Keep protected artifact identity/digest, matched authority, distinct target-readiness and zero processor invocation evidence. Test working copies remain synthetic and isolated. NotRun.; existing IDs TEST-CD3286F65B9A58CE948A-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Protected media/replica/backup harness compares exact lineage, proof scope, retained hold and staged versus active custody before isolated restore/repair.

Controlling and related design paths: [252-p015-media-payload-retention.md](../../docs/implementation/252-p015-media-payload-retention.md) · [253-p017-replica-repair-evidence.md](../../docs/implementation/253-p017-replica-repair-evidence.md) · [254-p018-portable-protected-backup.md](../../docs/implementation/254-p018-portable-protected-backup.md).

### Normative behaviour and paired acceptance

**REQ-CD3286F65B9A58CE948A-R154-01.** Matching payload digest MUST NOT suffice for replica repair when object lineage differs.

**TEST-CD3286F65B9A58CE948A-R154-01 (NotRun; verifies REQ-CD3286F65B9A58CE948A-R154-01).** NotRun: Supply source artifact R1 and replica candidate with identical bytes but unrelated lineage claim; assert repair refusal and no active custody enrollment.

**REQ-CD3286F65B9A58CE948A-R154-02.** Protected backup restore MUST distinguish staging from active custody and invoke no extraction.

**TEST-CD3286F65B9A58CE948A-R154-02 (NotRun; verifies REQ-CD3286F65B9A58CE948A-R154-02).** NotRun: Restore approved protected artifact to private staging; withhold required active custody proof and spy extractor; assert no active target, no publication and zero calls.

### Applicability and remaining decisions

P015/P017/P018 each preserve separate qualification; no real keys or replica writes.

**Open before D4:** Live replica repair, key custody and archive recovery evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Scope payload reference, replica frontier and backup verification independently; no valid digest alone proves authorization. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [252-p015-media-payload-retention.md](../../docs/implementation/252-p015-media-payload-retention.md) · [253-p017-replica-repair-evidence.md](../../docs/implementation/253-p017-replica-repair-evidence.md) · [254-p018-portable-protected-backup.md](../../docs/implementation/254-p018-portable-protected-backup.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [governance_authority.contract.md](governance_authority.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../docs/implementation/427-r096-negative-controls-and-acceptance.md) · [430-r099-end-to-end-schedules-round-two.md](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md).

**REQ-CD3286F65B9A58CE948A-R193-01.** A replica repair or protected restore MUST not substitute an unrelated media revision or expand readable scope.

**TEST-CD3286F65B9A58CE948A-R193-01 (NotRun; verifies REQ-CD3286F65B9A58CE948A-R193-01).** Asset A@v1 and A@v2 have distinct byte identities; hold v1 pin, simulate missing required v2 object, offer v1 digest match to a different descriptor. No v2 repair/publish success; compare exact retained identities and authorization evidence. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P015 media retention, P017 replica repair and P018 protected backup..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-backup/src/protected_cut.rs under exact default-off bkp-cut-v1 selected native library/unit invocation, relative path ../../../tests/integration/protected_media_and_replica_evidence.rs resolves to original tests/integration/protected_media_and_replica_evidence.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun.

Positive approved protected_cut pure custody evidence planning on isolated synthetic media revision fixture. Independently expected origin asset A, revision R1, source cut C1, object ID O1 at exact original header/ciphertext-declared digest D1 and original wrapper W1; distinct R2/O2 has same opaque digest D1 (fixture metadata only, no hash claim). Complete source inventory from independent expected manifest: one exact authorized R1/O1 entry and original operation Q confirmed, source/cut matching. Expected destination isolated archive D, destination epoch3, wrapper ID WD1 bound to original O1/C1, complete verification evidence from separate synthetic cold-target authority. Call actual approved BKP-CUT-V1 protected_cut pure compare; returns positive complete custody-evidence Match for exact source/destination and member inventory, not real recoverability. Substitute R2/O2 with same supplied digest D1, keep source expected R1: mismatch/no plan. Alter destination wrapper scope/epoch or omit required cold-target proof while source wrapper still available: no match. Replace confirmed source Q with unresolved: no complete proposal. Supply independent complete two-revision fixture with both exact expected objects/wrappers to demonstrate positive coverage of N=2 and distinguish N−1 omission; result preserves source hold evidence and no actual old wrapper retirement or adoption operation. Do not run processor, actual media read, replica repair, decrypt, network or writer; parent pure library has no such edge. Independent observation verifies exact revision/identity/cut/target wrapper coverage, not raw digest or self-produced expected result. No key/credential/plaintext in fixture.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [protected_cut.contract.md](../../crates/samueldb-backup/src/protected_cut.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-backup/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-backup/src/lib.contract.md) · [252-p015-media-payload-retention.md](../../docs/implementation/252-p015-media-payload-retention.md) · [253-p017-replica-repair-evidence.md](../../docs/implementation/253-p017-replica-repair-evidence.md) · [254-p018-portable-protected-backup.md](../../docs/implementation/254-p018-portable-protected-backup.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-CD3286F65B9A58CE948A-R197-01.** Verification MUST exercise actual approved protected-cut custody matcher for exact synthetic media revisions and original destination evidence, not infer repair from equal digest.

**TEST-CD3286F65B9A58CE948A-R197-01 (NotRun; verifies REQ-CD3286F65B9A58CE948A-R197-01).** PC01 exact R1/O1 with cold WD1 positive Match; PC02 same-digest R2/O2 mismatch; PC03 foreign/missing cold proof or unresolved Q; PC04 complete N=2 positive vs missing last wrapper. Actual Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact verification-only attachment to approved BKP-CUT-V1. Actual protected restore, physical replica repair, media extraction, cryptographic digest/tag/key custody and real reader adoption remain unqualified. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/integration/protected_media_and_replica_evidence.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): VERIFY-PROTECTED-MEDIA-CUSTODY. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-CD3286F65B9A58CE948A-R198-01.** Preserve exact approved role tests/integration/protected_media_and_replica_evidence.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-CD3286F65B9A58CE948A-R198-01 (NotRun; verifies REQ-CD3286F65B9A58CE948A-R198-01).** RV198-APPROVAL: compare exact tests/integration/protected_media_and_replica_evidence.contract.md membership and scope VERIFY-PROTECTED-MEDIA-CUSTODY with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Selected private unit attachment

Exact independently supplied cold destination fixture compares wrapper/member inventory and wrong epoch/missing evidence refuses. Private selected BKP-CUT-V1 child only. Actual local test and selected unit source evidence recorded separately.
