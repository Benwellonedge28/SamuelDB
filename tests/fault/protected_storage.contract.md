---
document_id: "SDB-DOC-1B34E1A0582F9485BF63"
title: "Contract: tests/fault/protected_storage.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "tests/fault/protected_storage.rs"
contract_level: 5
design_path: "tests/fault/protected_storage.contract.md"
implementation_path: "tests/fault/protected_storage.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1B34E1A0582F9485BF63-R154-01","REQ-1B34E1A0582F9485BF63-R154-02","REQ-1B34E1A0582F9485BF63-R193-01","REQ-1B34E1A0582F9485BF63-R197-01","REQ-1B34E1A0582F9485BF63-R198-01"]
test_ids: ["TEST-1B34E1A0582F9485BF63-937C5C40E8","TEST-1B34E1A0582F9485BF63-D309996E76","TEST-1B34E1A0582F9485BF63-R154-01","TEST-1B34E1A0582F9485BF63-R154-02","TEST-1B34E1A0582F9485BF63-R193-01","TEST-1B34E1A0582F9485BF63-R197-01","TEST-1B34E1A0582F9485BF63-R198-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "00e9715b9a2799b98fc494f65896bff5ba51168c0b74df5165df680a8dccb85a"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b8828a34d3313edf6568c64b6d94b3596a2aa10a952b2cef88eb59faccbab6b0"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-1B34E1A0582F9485BF63-D309996E76"],"verification":["TEST-1B34E1A0582F9485BF63-D309996E76"]}}
paired_requirement_tests: [{"requirement":"REQ-1B34E1A0582F9485BF63-R154-01","test":"TEST-1B34E1A0582F9485BF63-R154-01","status":"NotRun"},{"requirement":"REQ-1B34E1A0582F9485BF63-R154-02","test":"TEST-1B34E1A0582F9485BF63-R154-02","status":"NotRun"},{"requirement":"REQ-1B34E1A0582F9485BF63-R193-01","test":"TEST-1B34E1A0582F9485BF63-R193-01","status":"NotRun"},{"requirement":"REQ-1B34E1A0582F9485BF63-R197-01","test":"TEST-1B34E1A0582F9485BF63-R197-01","status":"NotRun"},{"requirement":"REQ-1B34E1A0582F9485BF63-R198-01","test":"TEST-1B34E1A0582F9485BF63-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified protected object/provider and trust/authority plus exact interruption harness."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"JOINT owner approval of P1R1-FRAME0 isolated structural owner scope and this exact private test attachment. Actual protected AEAD/tag authentication, key custody, freshness/root, manifest barrier, protected writer/repair and real provider selection remain held. Rust NotRun."}
approved_design_scopes: ["VERIFY-P1R1-FRAME0: D4 scoped; runtime NotRun"]
---

# Contract: tests/fault/protected_storage.rs

**Proposed Safe Rust source, not implemented.** Owner: testkit. [Profile](../../docs/implementation/168-p1r1-protected-object-format.md) · [Authority and restore](../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Replay P1R1 frame, barrier, provider and custody fault scenarios with independent known answers.

## Required acceptance
P01–P12; verify no scope crossing or fabricated outcome.

## SPILL-SORT1 protected staging and crash cases (R064)

Only synthetic policy/data. Exhaust memory in G1-V/D1C while ordinary temp storage is available: memory/resource or unsupported-plan refusal, zero spill creation and key calls. For a separately qualified protected-scratch attempt cut after some encrypted bytes reach private staging but before seal. Restart cannot read/publish by old lease; scoped cleanup may touch only registered exact object on qualified proof. Replace path identity with unrelated object and require quarantine without deletion. Uncertain cleanup retains exact charge, and next eligible sort has fresh attempt/object/key binding. Neither crash nor close implies physical erase.

## Restart-safe rewrap runs (R072)

Crash after a wrapper CAS but before run progress, then resolve existing receipt and advance exactly once. Make provider reply indeterminate and assert no cursor movement. Activate K3 while K2 run is active; stale K2 publication must refuse. Remove object from live root while old snapshot pins its wrapper: proven no-longer-live cannot authorize predecessor key retirement.

## Scoped compatibility and fault schedules (R082)

After protected object bytes and object barrier succeed, inject a manifest-publication refusal. Reopen against independently trusted old authority and require old object set; staged object is neither visible nor reclaimed based on existence alone. After an uncertain manifest outcome, deny readiness until trusted resolution rather than choose by local generation.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M41-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m41-001), [M12-032](../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-032), [M13-014](../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-014).

Under eligible protected read/verification profile, inject valid old ciphertext with wrong scoped context and present a stale yet authentic root; each refusal releases no resulting plaintext. Fixture retaining an independently authorized backup key rejects a secure-erasure claim despite removal of the runtime object's wrapper. Writable P1R1 remains unqualified.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-196](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-196).

Use synthetic authorized key generations only. Stage a qualified read-only verification/recovery rewrap candidate; after losing confirmation before authority comparison, verify original and proposed wrapper states separately. Retry exact operation under authorized current generation; stale key cannot publish a new root or receive plaintext, and this fixture does not enable protected writable P1R1.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Fill the ordinary per-attempt memory budget on a G1-V sort while scratch is accessible to the host. Verify resource/unsupported refusal and zero temp paths, key calls and retained scratch. Repeat on separately qualified synthetic SPILL-SORT1 admission with approved staging, release after verified cleanup, and no inference of physical erase. Emit committed result and staging custody as separate outcomes.

## Paired interface R092 · V02

[Integration rule V02](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v02) · [Counterpart](../../tests/integration/hardware_recovery.contract.md).

V02 custody half paired with hardware_recovery: synthetic protected provider records object bytes and file sync, but authorized parent/manifest install evidence is still missing; neither ordinary Ready nor acknowledged protected write follows. Positive clone later proves exact required barriers and trusted scope before that named publication. Emit provider labels, durability and custody separately, no physical-host qualification from fixture.

## Implementation acceptance R095-TESTS-12

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B12 setup: qualified P1R1 object bytes and file sync succeeded, holder and object generation still exact. Inject provider result unknown during authorized conditional cleanup. Keep charge and original immutable identity pending resolution; different object sharing storage label cannot be touched. Positive verified removal releases charge once, absent physical erase guarantee. Emit provider disposition and logical custody separately.

## End-to-end schedule R099-V06-2

[Implementation schedule V06](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v06) · [Step 1](../../tests/integration/protected_media_and_replica_evidence.contract.md#end-to-end-schedule-r099-v06-1) · [Step 3](../../tests/integration/governance_authority.contract.md#end-to-end-schedule-r099-v06-3). Documentary acceptance only; not executed.

V06 fault hook: after staging protected target bytes and validating file barrier, replace proposed R1 lineage evidence by R2 proof before adoption current-authority check. Refuse target Ready, retain source pin and exact candidate custody for authorized cleanup; do not run extraction or rebind by same bytes. Positive controlled exact R1 proof may pass custody and independent target policy gates.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R099-V06-2 sign-off must capture same qualified protected provider/target, staged byte evidence, proposed R1 and improperly substituted R2 lineage, and current-authority adoption check reached before publication. Independent ledger expects no target Ready and source pin retained despite valid same bytes. Missing current fence or scoped cleanup observation is Incomplete, not inferred provider release.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require exact authorized P1R1 scope/custody and qualified provider for samueldb-storage-native/src/protected_frame.rs and samueldb-recovery/src/protected_authority.rs, plus independent synthetic barrier/root ledger. Stage private bytes then inject controlled proof or provider observation failure before actual readiness, and verify pinned cleanup requirements before removal. Security/storage reviewer consumes named custody evidence; absent authority or barrier observer blocks this profile, not a reason to call arbitrary provider methods.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R099-V06-2: substituting R2 proof into R1 scoped adoption must refuse despite equal bytes. Reached Ready or release of source pin under wrong lineage is Fail; absent verified custody/adoption fence is Incomplete, not success by nonpublication alone. Preserve scoped evidence and retain charge until conditional cleanup resolves; rerun only on isolated fixture with authorized current lineage mapping.

## Master clause reconciliation R117 M44-008

[Pinned master clause M44-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2880-L2880) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m44-008). Reviewed-partial; design only, runtime NotRun.

Protected-storage fixture owner stages K1 wrapper evidence, then advances current permitted publication to K2 before wrapper CAS. Old wrapper remains retained only for verified dependencies; K1 candidate publication refuses without stale-key fallback, while a prior committed K1 outcome with lost reply resolves through original bounded current-authorized proof. Distinguish rewrap progress, retained pins and eligibility to retire predecessor key.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified P1R1 custody and protected-provider model. Require current trusted root/key lineage, exact typed barrier outcome and authoritative object identity before normal access/cleanup. Absent trusted proof or uncertain removal leaves blocked readiness or retained charge, not unprotected fallback, ordinary open or physical erase claim. Requalify changed key/provider/config under same current authority and preserve original evidence.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Synthetic custody interruption is authorized for specific staged object identity via samueldb-storage-native/src/protected_frame.rs and matching proof verification through samueldb-recovery/src/protected_authority.rs. Test does not switch provider/key or mutate a live manifest to get a positive branch. If the expected authority check is not observed, retain failed candidate proof and mark Incomplete rather than refunding or choosing old-trust fallback.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP12 custody worksheet: object G under approved P1R1 stage with known file barrier, parent/trusted adoption proof not established. Expected no Ready; cleanup response unknown retains budget and exact object association. Positive same authority verified outcome may complete; foreign object reusing path untouched. Preserve synthetic object/authority witness and provider cleanup coordinates, not raw keys. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: Scoped compatibility and fault schedules (R082) | Review section |
| Ownership | L5: Responsibility | Review section |
| Does not own | L89: Dependency and authority boundary R127 | Review section |
| Requirements | L23: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L87: literal candidate | Review context |
| Interfaces | L35: Implementation handoff R085 | Review section |
| Behaviour | L39: literal candidate | Review context |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L17: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L13: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L71: Failure decisions R114 | Review section |
| Recovery | L71: Failure decisions R114 | Review section |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L19: Scoped compatibility and fault schedules (R082) | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Contract: tests/fault/protected_storage.rs | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L23: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-1B34E1A0582F9485BF63-937C5C40E8 | 59 | evidence_group |
| TEST-1B34E1A0582F9485BF63-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: Fill the ordinary per-attempt memory budget on a G1-V sort while scratch is accessible to the host. Verify resource/unsupported refusal and zero temp paths, key calls and retained scratch. Repeat on separately qualified synthetic SPILL-SORT1 admission with approved staging, release after verified cleanup, and no inference of physical erase. Emit committed result and staging custody as separate outcomes. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L90–95, Dependency and authority boundary R127; L94: Synthetic custody interruption is authorized for specific staged object identity via samueldb-storage-native/src/protected_frame.rs and matching proof verification through samueldb-recovery/src/protected_authority.rs. Test does not switch provider/key or mutate a live manifest to get a positive branch. If the expected authority check is not observed, retain failed candidate proof and mark Incomplete rather than refunding or choosing old-trust fallback.; existing IDs TEST-1B34E1A0582F9485BF63-D309996E76 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R114; L76: R099-V06-2: substituting R2 proof into R1 scoped adoption must refuse despite equal bytes. Reached Ready or release of source pin under wrong lineage is Fail; absent verified custody/adoption fence is Incomplete, not success by nonpublication alone. Preserve scoped evidence and retain charge until conditional cleanup resolves; rerun only on isolated fixture with authorized current lineage mapping. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R133; L100: VP12 custody worksheet: object G under approved P1R1 stage with known file barrier, parent/trusted adoption proof not established. Expected no Ready; cleanup response unknown retains budget and exact object association. Positive same authority verified outcome may complete; foreign object reusing path untouched. Preserve synthetic object/authority witness and provider cleanup coordinates, not raw keys. NotRun.; existing IDs TEST-1B34E1A0582F9485BF63-D309996E76 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

P1R1 protected-storage fault harness exercises registered object/frame boundaries, key/custody and crash/recovery evidence in isolated backend fixtures.

Controlling and related design paths: [168-p1r1-protected-object-format.md](../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

### Normative behaviour and paired acceptance

**REQ-1B34E1A0582F9485BF63-R154-01.** Protected scratch interruption MUST NOT permit reading or publishing via prior attempt lease.

**TEST-1B34E1A0582F9485BF63-R154-01 (NotRun; verifies REQ-1B34E1A0582F9485BF63-R154-01).** NotRun: Cut qualified scratch attempt after some encrypted bytes before seal; restart; assert prior read/public release refused and next eligible attempt has fresh object/key scope.

**REQ-1B34E1A0582F9485BF63-R154-02.** Uncertain cleanup MUST NOT delete substituted object or claim erasure.

**TEST-1B34E1A0582F9485BF63-R154-02 (NotRun; verifies REQ-1B34E1A0582F9485BF63-R154-02).** NotRun: Replace staged scratch identity with unrelated synthetic object before recovery; assert quarantine not delete, unrelated object bytes intact and exact unresolved charge retained.

### Applicability and remaining decisions

No production backend, live keys or real data. P1R1 and spill qualification stay gated.

**Open before D4:** Actual provider frame, barrier, restore and cleanup behavior remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Drive independent sealed synthetic P1R1 specimens and compare observed events with authorized frame scope and selected barrier. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [168-p1r1-protected-object-format.md](../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-1B34E1A0582F9485BF63-R193-01.** No structurally valid but unauthorized protected object MUST become visible before current origin and authenticated authority pass.

**TEST-1B34E1A0582F9485BF63-R193-01 (NotRun; verifies REQ-1B34E1A0582F9485BF63-R193-01).** Submit an admitted synthetic scope-A object under scope B, and separately a valid A object interrupted before its publication boundary. Verify no B output, no new root and no false durable success, with resource custody accounted. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified protected object/provider and trust/authority plus exact interruption harness..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-storage-native/src/protected_frame.rs under exact default-off p1r1-frame0 selected native library/unit invocation, relative path ../../../tests/fault/protected_storage.rs resolves to original tests/fault/protected_storage.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun.

Invoke proposed actual P1R1-FRAME0 structural parser/metadata builder only through selected admitted synthetic SegmentEntry fixture. Source header and isolated frame independently declared complete immutable bytes with independently supplied expected store incarnation 11×16, object ID9, scope22×16, slot33×16, role SegmentEntry and ordinal0. Independent Doc168 literal header100:
5344425345473031010000006400000001010000000000000000000000000000111111111111111111111111111111110900000000000000c95b423300000000010024002222222222222222222222222222222233333333333333333333333333333333
Frame41:
020000001500000000000000000000001fbb2353ce29357249a957987bb90c093015d79d00ee2a6d6a
Expected header CRC32C 0x33425bc9, frame CRC32C 0x6a6d2aee, raw SHA256(header100 including stored CRC) 0e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd1. Exact expected AAD76 5344422d46312d50315231000e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd12222222222222222222222222222222202000000150000000000000000000000; nonce12 000000000000000000000000. Compare actual StructuralFramingVerified result metadata, lengths stored21/ciphertext5, exact CRC/hash/AAD/nonce with literal independently approved fixture values, not implementation-produced expected. No nonce issuance, cipher open/seal call, key, plaintext or authenticated result. The approved structural graph only has digest/CRC and no AEAD/provider.

Change independent expected object or ordinal/scope without changing bytes: refuse mismatch. Truncate frame or flip one stored CRC octet in complete span: actual malformed proof rejected. Interrupt after header CRC but before full frame complete, or deny preheld measured result backing: no completed structural metadata and original charge custody resolved per owner contract. A second independently constructed complete public inert same-context opaque fixture with different stored byte and independently verified CRC is 020000001500000000000000000000001fbb2353ce29357249a957987bb90c093015d79d01eda90698. Expected structural metadata header SHA/AAD/nonce remains unchanged, and CRC field is 0x9806a9ed; structural positive is not authentication. No cipher or protected authority inference. Positive payload is structural metadata only, no true protected storage readiness. Prior fault cases P1R1 operational barrier, manifest uncertainty, live nonce/custody/rotation, restore still separate.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [protected_frame.contract.md](../../crates/samueldb-storage-native/src/protected_frame.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-storage-native/Cargo.toml.contract.md) · [168-p1r1-protected-object-format.md](../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-1B34E1A0582F9485BF63-R197-01.** Protected storage verification MUST compare actual proposed structural-frame result against independent complete literal known-answer metadata, and distinguish structural success from any cipher/tag or authority verdict.

**TEST-1B34E1A0582F9485BF63-R197-01 (NotRun; verifies REQ-1B34E1A0582F9485BF63-R197-01).** PF01 complete 100/41-byte expected fixture matches exact CRC/hash/AAD76/nonce12 and stored21/ciphertext5. PF02 foreign expected scope/ordinal or CRC/truncation variant refuses. PF03 stopped grant before full frame/output yields no result; no provider/AEAD graph. Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** JOINT owner approval of P1R1-FRAME0 isolated structural owner scope and this exact private test attachment. Actual protected AEAD/tag authentication, key custody, freshness/root, manifest barrier, protected writer/repair and real provider selection remain held. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/fault/protected_storage.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): VERIFY-P1R1-FRAME0. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1B34E1A0582F9485BF63-R198-01.** Preserve exact approved role tests/fault/protected_storage.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1B34E1A0582F9485BF63-R198-01 (NotRun; verifies REQ-1B34E1A0582F9485BF63-R198-01).** RV198-APPROVAL: compare exact tests/fault/protected_storage.contract.md membership and scope VERIFY-P1R1-FRAME0 with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Isolated P1R1 structural fixture implementation

Selected private test child executes three local tests: independent Doc168 original and alternative inert opaque tag fixture CRC/header SHA/AAD/nonce exact, foreign expected identity/ordinal/scope/slot, incomplete extent, wrong CRC, denied work/result and cancellation. Original held grant fully discharged. This is metadata-only, not authenticated ciphertext, live protected I/O fault, recovery or crypto qualification. All encryption remains held.
