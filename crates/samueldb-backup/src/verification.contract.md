---
document_id: "SDB-DOC-5CC3C7E83AC9AE3D3437"
title: "Rust contract: crates/samueldb-backup/src/verification.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 173
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/verification.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/verification.contract.md"
implementation_path: "crates/samueldb-backup/src/verification.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5CC3C7E83AC9AE3D3437-C6867AC191","REQ-5CC3C7E83AC9AE3D3437-7DB322AFFE","REQ-5CC3C7E83AC9AE3D3437-R154-01","REQ-5CC3C7E83AC9AE3D3437-R154-02","REQ-5CC3C7E83AC9AE3D3437-R160-01","REQ-5CC3C7E83AC9AE3D3437-R162-01","REQ-5CC3C7E83AC9AE3D3437-R163-01","REQ-5CC3C7E83AC9AE3D3437-R173-01"]
test_ids: ["TEST-5CC3C7E83AC9AE3D3437-1190F25CA0","TEST-5CC3C7E83AC9AE3D3437-04764D1721","TEST-5CC3C7E83AC9AE3D3437-5225FCB55C","TEST-5CC3C7E83AC9AE3D3437-R154-01","TEST-5CC3C7E83AC9AE3D3437-R154-02","TEST-5CC3C7E83AC9AE3D3437-R160-01","TEST-5CC3C7E83AC9AE3D3437-R162-01","TEST-5CC3C7E83AC9AE3D3437-R163-01","TEST-5CC3C7E83AC9AE3D3437-R173-01"]
referenced_requirement_ids: ["F19","F58","F64","F75","P099"]
prior_document_sha256: "ff5af95c71e3a483c1d583ada5bb287c5a1b060e089dd3e1063747712805afe2"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c6ae8bbcb77900dbf542d9ee387f0060c7e159bf6848aac9d7fc2e0c55977c1b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5CC3C7E83AC9AE3D3437-C6867AC191","REQ-5CC3C7E83AC9AE3D3437-7DB322AFFE"],"dependency":["TEST-5CC3C7E83AC9AE3D3437-5225FCB55C"],"verification":["TEST-5CC3C7E83AC9AE3D3437-5225FCB55C"]}}
paired_requirement_tests: [{"requirement":"REQ-5CC3C7E83AC9AE3D3437-R154-01","test":"TEST-5CC3C7E83AC9AE3D3437-R154-01","status":"NotRun"},{"requirement":"REQ-5CC3C7E83AC9AE3D3437-R154-02","test":"TEST-5CC3C7E83AC9AE3D3437-R154-02","status":"NotRun"},{"requirement":"REQ-5CC3C7E83AC9AE3D3437-R160-01","test":"TEST-5CC3C7E83AC9AE3D3437-R160-01","status":"NotRun"},{"requirement":"REQ-5CC3C7E83AC9AE3D3437-R162-01","test":"TEST-5CC3C7E83AC9AE3D3437-R162-01","status":"NotRun"},{"requirement":"REQ-5CC3C7E83AC9AE3D3437-R163-01","test":"TEST-5CC3C7E83AC9AE3D3437-R163-01","status":"NotRun"},{"requirement":"REQ-5CC3C7E83AC9AE3D3437-R173-01","test":"TEST-5CC3C7E83AC9AE3D3437-R173-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-backup/src/verification.rs

**H1 seam:** Verify first header binding to B1, complete sealed members and chain, exact terminal bounds and independent expected archive digests. File hashes alone do not establish source custody or coverage. [H1 design](../../../docs/implementation/94-d1c-h1-binary-extent.md).

**D1C-B1 seam:** Distinguish structural success, confirmed cut/receipt coverage and restored-state equality. The expected digest cannot derive solely from the bytes under verification. [B1 specification](../../../docs/implementation/78-d1c-backup-state-and-receipts.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/verification.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized bounded artifact and expected identity, cut, custody and qualified profile → phase-labelled backup verification evidence.

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check exact manifest/artifact and required dependency coverage; separate structural proof from restoring or promoting a target.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse invalid, out-of-scope or incomplete covered artifact without rewriting bytes. Missing semantic proof is not a passed restore drill.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A structurally valid artifact with a wrong expected scope/identity fails qualification even though its own digest matches its manifest.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## B1 verification evidence classes (R061)

Separate structurally valid bytes, verified B1 membership/cut, independently restored typed state, and separately authorized writer eligibility. Verify ordered scope/canonical member inventory, object lengths/digests, both catalog/row assertions and terminal outcome coverage for the named cut. Missing abort-only evidence can invalidate restore even if all rows/digests independently appear reasonable. An independent oracle binds expected source outcomes before fault/test generation; repeating one decoder is repeatability only. Each result carries exact archive/profile/target scope and refusal reason, never a generic pass from matching checksum. Fixture internally consistent export with wrong declared exact scalar metadata or missing abort witness fails against independently frozen typed expectations.

## D1C descriptor-to-receipt reconciliation (R065)

Apply D1C descriptor/receipt reconciliation before qualified B1 restore or promotion. Equal inventory digest alone verifies no semantic link or independent source frontier. Keep verified local consistency, expected source-cut provenance and promotion eligibility separate.

## Current governance at restore publication (R067)

Report historical cut integrity, governed visible view and derived-target digest separately. Verify every applicable current erasure fence and derivative path before ordinary release, without equating suppressed data with exact historical projection. Old signature or stale governance authority cannot qualify readiness.

## Shared backup bytes and independent archive authority (R076)

Record bytes/closure verified for exact archive digest, current use authorization for exact scope/custody generation, and isolated drill evidence for named cut as separate observations. A recorded structural check cannot grant unwrap, placement or current availability. Revalidate backing identity and provider eligibility after custody change.

## Portable archive and independently witnessed drills (R078)

DrillPass binds a precomputed independently controlled oracle, exact artifact digest, target cut/profile, failure scenario and named probes. Two repeats of same decoder show repeatability only. Matching typed rows but missing authorized abort receipt is not successful drill.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M23-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m23-006), [M13-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-010).

Verify exact archived raw bytes against externally trusted descriptor scope and run restore evidence separately. Reject reordered or omitted sealed members even if their local checksums pass. A successful byte verification is not a successful restore drill; fixture compares declared terminal coverage plus authorized receipts and exact rows at the requested H1 cutoff.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input separately trusted intended artifact identity and bounded verification workspace; output structural and semantic evidence separately from restore-drill outcome. Verify role/member completeness and exact bundle digest, then run qualified isolated inspection and compare named expected row and receipt evidence. Release scratch after scoped inspection. A byte-perfect bundle with wrong expected receipt oracle is not a drill pass; same expected bytes from an untrusted manifest alone do not prove intended artifact identity.

## Paired interface R089 · S08

[Integration rule S08](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s08) · [Counterpart](../../../crates/samueldb-backup/src/restore.contract.md).

S08 producer to backup/src/restore: verify expected artifact identity and exact format/coverage independently, emitting structural/provenance/semantic facts as required by selected backup contract, not a drill pass or a promotion permit. Pass original descriptor, coordinate and exact verified dependency inventory to restore. On failure drain verification scratch and preserve supplied artifacts. Fixture good pack bytes paired with another scope's expected digest/cut refuse.

## Implementation acceptance R095-STORAGE-22

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate INDEPENDENT-ORACLE: validate exact byte membership against independently trusted expected digest and maintain distinct qualified inspection/drill results. Two successful runs using same bad expected row oracle do not prove recovery correctness; independently compare original scoped receipt evidence. Fixture pack passes structural checks with a mismatched expected source receipt, so no verified semantic result/drill pass. Release scratch workspace and preserve immutable artifact.

## End-to-end schedule R099-S08-3

[Implementation schedule S08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s08) · [Step 1](../../../crates/samueldb-backup/src/distributed_cut.contract.md#end-to-end-schedule-r099-s08-1) · [Step 2](../../../crates/samueldb-backup/src/backup.contract.md#end-to-end-schedule-r099-s08-2). Documentary acceptance only; not executed.

S08 verification, phase 3: verify control exact artifact and independently expected compatible-cut/participant oracle before any separately qualified isolated inspection; separately mark byte proof, semantic cut proof and drill result. Negative fixture all bytes/digests pass but one promised applied participant is absent: no recoverability success from matching shard-local rows. Release isolated scratch and retain authorized unresolved evidence; no broader multi-region or production claims.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: synthetic B1/H1 verification target measures packet/member integrity against independently trusted expected digest, then compares isolated receipt/row oracle separately. Positive structural control with a deliberately wrong original abort receipt expectation cannot qualify semantic verification or report drill pass. Any equation of valid footer with authority/custody, logical proof or real recovery evidence is no-go; scratch cleanup leaves source untouched.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume independently authorized expected artifact identity/cut and bounded read-only source; qualify format and role coverage first, then use independently scoped recovery/isolated inspection where that profile demands. Return distinct structural/provenance/semantic/drill evidence to caller. A parser cannot issue an independent witness about its own digest choice, and missing receipt oracle blocks semantic success even where exact bytes pass.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: exact approved artifact digest/membership may qualify structural evidence, while wrong provenance/receipt oracle blocks semantic/drill verdict independently. Read-only verifier releases scratch without editing reported damage or retrying source publication. A retry needs independently qualified scope and exact artifact/output expectations; never choose the artifact's own unauthenticated digests as provenance or report a byte pass as recovery.

## Master clause reconciliation R117 M23-011

[Pinned master clause M23-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1130-L1130) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m23-011). Reviewed-partial; design only, runtime NotRun.

Keep an explicit independent expectation for the intended frozen artifact and its required terminal/cut scope before reading the backup, separate from any manifest inside that same artifact. Repeated successful decode or transport hash cannot upgrade missing independently anchored identity to authorized integrity. Preserve a separate structurally valid but identity-unverified verdict and restrict it to the exact authorized inspection scope; it cannot satisfy restore readiness.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic B1/H1 byte verification needs independently expected scoped artifact and complete required member evidence; exact semantic inspection or pass of private restore drill additionally needs approved independent expected rows/receipts and isolated custody. Block stronger status if any phase unproved; no operator claim of recoverability on digest alone. Requalify same artifact/cut and oracle, not a selected similar-row archive.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: backup uses authorized expected artifact identity, eligible format evidence and scoped recovery/security inputs for qualified inspection. Keep logical AP1 interchange separate; don't bundle migration/import authorization or use restore result to manufacture archive proof. Structurally exact pack still fails named drill if independent receipt/cut oracle or destination custody missing. No new authority from verifier's self-derived expected digest.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet B1-INDEPENDENT-RECEIPT-ORACLE, NotRun: valid exact artifact bytes and expected row digest, but independently named eligible abort receipt omitted in observed semantic inspection. Structure can pass, semantic/restore-drill verdict fails. Control exact rows and all receipts measured in fresh isolated target. Reviewer retains independent precomputed artifact/cut/scope oracle, phase verdicts and no-write/no-redispatch witnesses; repeated same decoder is not an independent oracle.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-022

**B1 large value inspection.**

- **Input and exact expected result:** Qualified synthetic B1 exact cut fixture has one admitted inline value Integer 10^10000 (when granted exact extent) and a durable abort at unchanged logical cut. Independent restore oracle expects 10001 digits with final 10000 zeros and eligible original outcome. Negative artifact/report omits required abort while rows match; no verified semantic/drill verdict.
- **Scope, failure and reviewer evidence:** Reviewer separates approved B1 bytes, independent typed restore comparisons and appropriate scope/size checks. Over-budget or unsupported inline framing refuses before exposure, with no AP1 interchange substitution, writable promotion or durability beyond synthetic scope.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L43: Shared backup bytes and independent archive authority (R076) | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L87: Build prerequisites and handoff R110 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L57: Implementation handoff R085 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L93: Failure decisions R114 | Review section |
| Serialization | L67: literal candidate | Review context |
| Compatibility | L105: Release qualification relevance R123 | Review section |
| Observability | L31: B1 verification evidence classes (R061) | Review section |
| Testing | L1: Rust contract: crates/samueldb-backup/src/verification.rs | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L51: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5CC3C7E83AC9AE3D3437-C6867AC191 | 16 | requirement_group |
| REQ-5CC3C7E83AC9AE3D3437-7DB322AFFE | 21 | requirement_group |
| TEST-5CC3C7E83AC9AE3D3437-1190F25CA0 | 26 | evidence_group |
| TEST-5CC3C7E83AC9AE3D3437-04764D1721 | 81 | evidence_group |
| TEST-5CC3C7E83AC9AE3D3437-5225FCB55C | 117 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L58–63, Implementation handoff R085; L62: Input separately trusted intended artifact identity and bounded verification workspace; output structural and semantic evidence separately from restore-drill outcome. Verify role/member completeness and exact bundle digest, then run qualified isolated inspection and compare named expected row and receipt evidence. Release scratch after scoped inspection. A byte-perfect bundle with wrong expected receipt oracle is not a drill pass; same expected bytes from an untrusted manifest alone do not prove […] | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Check exact manifest/artifact and required dependency coverage; separate structural proof from restoring or promoting a target.; existing IDs REQ-5CC3C7E83AC9AE3D3437-C6867AC191, REQ-5CC3C7E83AC9AE3D3437-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L112–117, Dependency and authority boundary R127; L116: Dependency and authority boundary: backup uses authorized expected artifact identity, eligible format evidence and scoped recovery/security inputs for qualified inspection. Keep logical AP1 interchange separate; don't bundle migration/import authorization or use restore result to manufacture archive proof. Structurally exact pack still fails named drill if independent receipt/cut oracle or destination custody missing. No new authority from verifier's self-derived expected digest.; existing IDs TEST-5CC3C7E83AC9AE3D3437-5225FCB55C | Review applicability and completeness |
| Failure/recovery | L94–99, Failure decisions R114; L98: Failure decision: exact approved artifact digest/membership may qualify structural evidence, while wrong provenance/receipt oracle blocks semantic/drill verdict independently. Read-only verifier releases scratch without editing reported damage or retrying source publication. A retry needs independently qualified scope and exact artifact/output expectations; never choose the artifact's own unauthenticated digests as provenance or report a byte pass as recovery. | Review applicability and completeness |
| Acceptance evidence | L118–123, Implementation evidence packet R132; L122: Worksheet B1-INDEPENDENT-RECEIPT-ORACLE, NotRun: valid exact artifact bytes and expected row digest, but independently named eligible abort receipt omitted in observed semantic inspection. Structure can pass, semantic/restore-drill verdict fails. Control exact rows and all receipts measured in fresh isolated target. Reviewer retains independent precomputed artifact/cut/scope oracle, phase verdicts and no-write/no-redispatch witnesses; repeated same decoder is not an independent oracle.; existing IDs TEST-5CC3C7E83AC9AE3D3437-5225FCB55C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5CC3C7E83AC9AE3D3437-C6867AC191, REQ-5CC3C7E83AC9AE3D3437-7DB322AFFE and existing verification identifiers TEST-5CC3C7E83AC9AE3D3437-5225FCB55C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized artifact and expected exact cut/scope/custody/format -> independent verification phases.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [archive.contract.md](archive.contract.md) · [restore.contract.md](restore.contract.md).

### Normative behaviour and paired acceptance

**REQ-5CC3C7E83AC9AE3D3437-R154-01.** Verification MUST fail expected-identity mismatch even if internal artifact checksum and manifest agree.

**TEST-5CC3C7E83AC9AE3D3437-R154-01 (NotRun; verifies REQ-5CC3C7E83AC9AE3D3437-R154-01).** NotRun: Pass valid self-consistent artifact from store Q under restore plan targeting source P; reject qualification.

**REQ-5CC3C7E83AC9AE3D3437-R154-02.** Verification MUST distinguish structural completeness from isolated readable recovery and writer-promotion proof.

**TEST-5CC3C7E83AC9AE3D3437-R154-02 (NotRun; verifies REQ-5CC3C7E83AC9AE3D3437-R154-02).** NotRun: Accept complete manifest/member structure under missing restore key authorization; no restore drill success or promotion.

### Applicability and remaining decisions

Verification is read-only and phase-specific; no archive rewrite or promotion authority.

**Open before D4:** Independent byte reader and semantic restoration evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Same-scope restore verification MUST compare ordered allocation identity and source coordinates, not merely high-water, entry count or row totals; distinct StoreID import has no continuity claim. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-5CC3C7E83AC9AE3D3437-R160-01.** Same-scope restore verification MUST compare ordered allocation identity and source coordinates, not merely high-water, entry count or row totals; distinct StoreID import has no continuity claim.

**TEST-5CC3C7E83AC9AE3D3437-R160-01 (NotRun; verifies REQ-5CC3C7E83AC9AE3D3437-R160-01).** Two snapshots both H=3 and count2 but 02 points to another scope; refuse comparability.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md).

**REQ-5CC3C7E83AC9AE3D3437-R162-01.** Verification MUST compare exact allocation ledger, physical coverage and F/E/policy/H against trusted external expectation and source-selected evidence, not just a valid bundle or matching H. Detached well-formed capsule remains inspectable only.

**TEST-5CC3C7E83AC9AE3D3437-R162-01 (NotRun; verifies REQ-5CC3C7E83AC9AE3D3437-R162-01).** NotRun: Use a fully readable archive with correct H and counts but same-size locator mismatch, and another with no trusted expectation; neither yields qualified state or writable readiness.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected archive design only. Verification MUST distinguish complete authenticated membership, provenance/freshness, custody availability, and read-only publication; no single positive result overrides another failed dimension. No new algorithms, archive bytes, dependencies or D4 evidence.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-5CC3C7E83AC9AE3D3437-R163-01.** Verification MUST distinguish complete authenticated membership, provenance/freshness, custody availability, and read-only publication; no single positive result overrides another failed dimension.

**TEST-5CC3C7E83AC9AE3D3437-R163-01 (NotRun; verifies REQ-5CC3C7E83AC9AE3D3437-R163-01).** All archived members validate but the current release authority is unavailable; return no protected view and do not attempt mode3 unprotected fallback.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [restore.contract.md](restore.contract.md).

**REQ-5CC3C7E83AC9AE3D3437-R173-01.** MUST report structural member closure separately from expected external scope/cut, authenticity and freshness, logical coverage, authorized custody, and result activation. Unknown is retained as a separate not-established outcome rather than treating absent evidence as an optional pass.

**TEST-5CC3C7E83AC9AE3D3437-R173-01 (NotRun; verifies REQ-5CC3C7E83AC9AE3D3437-R173-01).** NotRun: All listed files close, but the claimed current extent is supplied only by the archive. Mark scope/freshness not established and do not qualify a restored view.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 238 — Detached B1/H1 exact reference fixture

Independent physical member closure uses exact parsed mode3 metadata, selected CURRENT parity/manifest digest, manifest inventory and F1 owner checks. For zero frontier/catalog/terminal rows without segments, verify complete actual sealed WAL chain and each original reservation exact body plus origin locator, global H, physical coverage at last included seal, recompute exact registered catalog/rows/outcomes/ID1Allocation/ID1State preimage. Doc80 reserve-only H2 WAL7 allocation origin0 vs covered terminal seal1 state digest exactly reproduced. Unknown allocation does not create outcome. Other typed profiles remain structural only. No live authority, no signed/encrypted or restore validation.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 240 — Exact typed B1 state observation

Rev240 exact registered B1-ID1 state verification for nonempty owner-qualified mode3 base. Consume Checkpoint selected mixed history and its existing complete old-version/materialization/operation/terminal/allocated-ID checks; use exact sorted catalog descriptors, live row inventories (raw physical key order, exclude tombstones), original parsed F1 OutcomeEntry and AllocationEntry payloads and actual covered physical cutoff. Construct only prescribed length-prefixed catalog/rows/outcomes/allocation digest preimages with checked count and charged bounded backing; no duplicate typed serialization. Recompute exact state digest over StoreID/F/E/policy/Coverage/catalog/rows/outcomes/H/allocation hash, compare independent expected. Actual Native mixed fixture verifies two catalog members, two live rows, eight terminal outcomes, three allocations, F6/E2/H4 and state digest 4ef391dfde2f377219f259e40cf45a6362a20dc53ca6e58ab10f6a5889fca98c; independent Python SHA-256 preimage oracle and literal comparison. Stale original row, digest, omitted materialization, wrong expected H/digest, insufficient grant, and stale CURRENT refusal. No writable or installed restore authority, no H1 typed extension or source publication.
