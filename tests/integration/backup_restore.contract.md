---
document_id: "SDB-DOC-DB7C4A7514DE29868B93"
title: "Rust contract: tests/integration/backup_restore.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "tests/integration/backup_restore.rs"
contract_level: 5
design_path: "tests/integration/backup_restore.contract.md"
implementation_path: "tests/integration/backup_restore.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DB7C4A7514DE29868B93-C6867AC191","REQ-DB7C4A7514DE29868B93-7DB322AFFE","REQ-DB7C4A7514DE29868B93-R154-01","REQ-DB7C4A7514DE29868B93-R154-02","REQ-DB7C4A7514DE29868B93-R162-01","REQ-DB7C4A7514DE29868B93-R193-01","REQ-DB7C4A7514DE29868B93-R194-01","REQ-DB7C4A7514DE29868B93-R195-01","REQ-DB7C4A7514DE29868B93-R238-01"]
test_ids: ["TEST-DB7C4A7514DE29868B93-1190F25CA0","TEST-DB7C4A7514DE29868B93-50092DDE3D","TEST-DB7C4A7514DE29868B93-A8A25295C7","TEST-DB7C4A7514DE29868B93-R154-01","TEST-DB7C4A7514DE29868B93-R154-02","TEST-DB7C4A7514DE29868B93-R162-01","TEST-DB7C4A7514DE29868B93-R193-01","TEST-DB7C4A7514DE29868B93-R194-01","TEST-DB7C4A7514DE29868B93-R195-01","TEST-DB7C4A7514DE29868B93-R238-01"]
referenced_requirement_ids: ["F19","F58","F75","P099"]
prior_document_sha256: "55ef813b795801a3fc1c7efc54059ee392eaa3704b68434d784ddc743aa6bc5f"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c41017c985c0265260092bebfa9a9c7bb68b40d17f493c6f29eef2cb09ebb4ee"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DB7C4A7514DE29868B93-C6867AC191","REQ-DB7C4A7514DE29868B93-7DB322AFFE"],"dependency":["TEST-DB7C4A7514DE29868B93-A8A25295C7"],"verification":["TEST-DB7C4A7514DE29868B93-A8A25295C7"]}}
paired_requirement_tests: [{"requirement":"REQ-DB7C4A7514DE29868B93-R154-01","test":"TEST-DB7C4A7514DE29868B93-R154-01","status":"NotRun"},{"requirement":"REQ-DB7C4A7514DE29868B93-R154-02","test":"TEST-DB7C4A7514DE29868B93-R154-02","status":"NotRun"},{"requirement":"REQ-DB7C4A7514DE29868B93-R162-01","test":"TEST-DB7C4A7514DE29868B93-R162-01","status":"NotRun"},{"requirement":"REQ-DB7C4A7514DE29868B93-R193-01","test":"TEST-DB7C4A7514DE29868B93-R193-01","status":"NotRun"},{"requirement":"REQ-DB7C4A7514DE29868B93-R194-01","test":"TEST-DB7C4A7514DE29868B93-R194-01","status":"NotRun"},{"requirement":"REQ-DB7C4A7514DE29868B93-R195-01","test":"TEST-DB7C4A7514DE29868B93-R195-01","status":"NotRun"},{"requirement":"REQ-DB7C4A7514DE29868B93-R238-01","test":"TEST-DB7C4A7514DE29868B93-R238-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified B1/H1 or other selected exact backup/restore profile, not mixed formats."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited archive-id1 B1/H1 read-only verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Typed AP1, signatures, protected backup and writable destination adoption. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["archive-id1 B1/H1 read-only verification: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/backup_restore.rs

**H1 seam:** Compare both commit and abort cutoffs at the same frontier; omitted abort-only WAL fails chain validation and later receipt existence remains undisclosed in an earlier target. [H1 design](../../docs/implementation/96-d1c-h1-fixtures-and-qualification.md).

**D1C-B1 seam:** Check later writes do not enter the archive, abort-only receipts survive, exact values match after two isolated opens, and no target writer is admitted during refusal or uncertain transfer. [B1 specification](../../docs/implementation/80-d1c-b1-vectors-and-release-gates.md).

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/backup_restore.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../docs/implementation/features/F19.md), [F58](../../docs/implementation/features/F58.md), [F75](../../docs/implementation/features/F75.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Isolated restore fixture from base+WAL to named position: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Exact requested version and receipt present with fresh writer; missing key or gap refuses, source untouched.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## B1 acceptance uses a separate expected-state witness (R061)

Build exact synthetic source and independent expected catalog, canonical row values and original receipt map before backup. Verify exact members B1, restore into provider-created isolated root, compare exact values and scoped outcomes, repeat reopen without reading source or triggering external emissions, verify source bytes unchanged. Exercise missing required member, wrong StoreID, unsupported protected archive and failed source-exclusion proof. Unsupported promotion still allows read-only inspection only when that separately qualified B1 branch succeeds; protected P1R1 is not decoded by B1/D1C. A successful isolated restore never itself returns a writable handle.

## D1C descriptor-to-receipt reconciliation (R065)

Use interleaved creates at positions 2 and 5 and a durable create abort. Independently re-encode a changed but valid name or receipt operation kind and recompute artifact checksums; reject even if separate catalog and receipt validators accept. Test absent trusted coverage independently from proven contradictory evidence.

## Current governance at restore publication (R067)

At G12 archive contains X and derivative; G15 erases visibility, G14 holds ciphertext. Restore must not expose either logical item. Crash pre-marker, then advance G16 immediately before activation; stale proof cannot pass. Lost marker reply must resolve the original attempt.

## Shared backup bytes and independent archive authority (R076)

A and B share one admitted backing member. Retire A while publishing or reading B: if B edge wins, object survives and B verifies; A handle cannot borrow permission. Wrong parent digest fails with all member bytes present. Revoke unwrap after structural verification: structural status remains distinct and no restored plaintext is released.

## Portable archive and independently witnessed drills (R078)

Pre-register exact decimal/abort/receipt oracle before fault artifact creation. Read at 112/write at 113 followed by relapse before stability window does not pass RTO at 113. Track deadline misses and missing acknowledged effects without assuming zero loss from unknown history.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M41-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m41-001), [M23-006](../../docs/implementation/414-r083-master-clause-contract-audit.md#m23-006).

H1 fixture adds a sealed abort-only member between two effect-bearing members, then tries exact terminal restore and a fork with the middle member removed. Exact extent must recover original receipt and expected rows; fork fails despite plausible commit-position continuity. Keep any valid existing B1 independently usable; record archive verification and restore drill results separately.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M23-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m23-001), [M14-045](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-045).

For the qualified synthetic local backup subset, verify completed B1 exact cut and optional H1 independently before releasing archive-specific source pins; keep independent current read/receipt demands. A test that restored bytes from a private stage but never verified qualified publication is inspection only, not backup completion or proof of reclamation eligibility.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Drive loss of staging acknowledgement before target adoption, then exact retry with same scoped archive/cut and original operation identity. Expected at most one adopted target only once authoritative resolution proves it. Alter manifest lineage retaining object bytes in negative case and require unqualified target, with original source root unchanged.

## Paired interface R089 · V11

[Integration rule V11](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v11) · [Counterpart](../../crates/samueldb-testkit/src/recovery.contract.md).

V11 adoption half paired with testkit/recovery: qualified staged target for intact C reconstructs k=8 and original entitled F while source remains k=9. Alternate clone's valid k=8 cannot conceal missing retained outcome; refuse verified exact restore or adoption. Add current governance revalidation at adoption as separate proof, and never make staged protected target ordinarily writable by default.

## Implementation acceptance R094-TESTS-12

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A12 condition: qualified referenced cut C retains both live data k=4 and one entitled abort evidence item F. Interrupt restore after row reconstruction but before scope-verified outcome coverage. Never report Ready or adopt target; clean staging only within recorded target ownership, retain source backup pin until lifecycle release. Positive clone proves F and separate target governance. Emit staged vs verified vs adopted state and no source mutation.

## End-to-end schedule R100-V02-3

[Implementation schedule V02](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v02) · [Step 1](../../tests/compatibility/storage_formats.contract.md#end-to-end-schedule-r100-v02-1) · [Step 2](../../fuzz/fuzz_targets/wal_replay.contract.md#end-to-end-schedule-r100-v02-2). Documentary acceptance only; not executed.

V02 independent observable: intact authorized candidate restores typed k=7 and original eligible F at C; missing-F branch cannot claim complete verified restore or ordinary target readiness even with matching rows. Source remains unchanged and source/target retention follows current proof. Log structural verdict, independent original cut, required outcomes and adoption as separate facts, not a single pass signal. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V02 bind target/format/qualified mode to source cut C and independent expected eligible F plus row k=7. Capture read-only exact verification, retained outcomes, current custody/adoption decision and unchanged source root separately. Missing F with present rows refuses complete restore, while missing adoption-event instrumentation is Incomplete rather than inferred Ready or adoption.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-backup/src/verification.rs proves independent expected cut coverage and samueldb-backup/src/restore.rs owns staged target adoption, with admitted provider and immutable archive/source fixture. Verify structure then exact source/custody then target policy before ordinary readiness. Operator readiness consumes these as separate attestations; missing required receipt, lineage, or adopt observer blocks qualification, not fallback to an earlier source cut.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R100-V02-3, missing same-cut trusted F-coverage or target adoption hook makes Incomplete; active readiness from independently observed candidate missing required F is Fail. Unsupported exact archive/restore tuple remains inert. Preserve source, sealed archive and rejected target custody witnesses; rerun against new isolated targets using the same immutable archive and independent authority, not the stage whose scope changed.

## Master clause reconciliation R117 M43-012

[Pinned master clause M43-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2868-L2868) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m43-012). Reviewed-partial; design only, runtime NotRun.

Cross-region recovery fixture owner holds source region an immutable verified cut with one retained abort-only decision and an unresolved required application dependency. Destination with readable current rows but missing required old evidence stays staged and cannot publish writable promotion. Positive separately qualifies exact cut, authority, residency/custody and outcome coverage; record old region fences and current target authority independent of byte parity.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later exact B1/H1 or separately qualified protected backup target. Demonstrate full expected historical cut/row and retained authorized outcomes, current custody and target verification independently. Missing required extent, independently pinned source cut or adoption authority blocks Ready/claimed restoration and retains original source obligations. Does not hold back explicit G1-V, which offers no backup/restore capability.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Observe isolated restore/adoption through samueldb-backup/src/restore.rs and separately trusted coverage supplied to samueldb-backup/src/verification.rs. Harness cannot copy stage into a serving root, authorize missing target provenance or change source retention to free fixture storage. Missing independent required outcome/held lineage keeps target staged and old scope preserved, not a writable target activated by test convenience.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK19 later backup packet: independent source cut and outcome ledger at C contains row k=7 and entitled F abort. Target clone may show verified read-only C only with complete required outcome/custody proof; matching k without F refuses exact restore and normal target adoption. Preserve original source root and negative clone manifest; retain current governance check separately from archive integrity. NotRun.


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
| Dependencies | L93: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/backup_restore.rs | Review section |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L17: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L99: Failure decisions R112 | Review section |
| Serialization | L37: literal candidate | Review context |
| Compatibility | L111: Release qualification relevance R122 | Review section |
| Observability | L87: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Rust contract: tests/integration/backup_restore.rs | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L51: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DB7C4A7514DE29868B93-C6867AC191 | 16 | requirement_group |
| REQ-DB7C4A7514DE29868B93-7DB322AFFE | 21 | requirement_group |
| TEST-DB7C4A7514DE29868B93-1190F25CA0 | 26 | evidence_group |
| TEST-DB7C4A7514DE29868B93-50092DDE3D | 87 | evidence_group |
| TEST-DB7C4A7514DE29868B93-A8A25295C7 | 123 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L64–69, Implementation handoff R087; L68: Drive loss of staging acknowledgement before target adoption, then exact retry with same scoped archive/cut and original operation identity. Expected at most one adopted target only once authoritative resolution proves it. Alter manifest lineage retaining object bytes in negative case and require unqualified target, with original source root unchanged. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-DB7C4A7514DE29868B93-C6867AC191, REQ-DB7C4A7514DE29868B93-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L118–123, Dependency and authority boundary R128; L122: Observe isolated restore/adoption through samueldb-backup/src/restore.rs and separately trusted coverage supplied to samueldb-backup/src/verification.rs. Harness cannot copy stage into a serving root, authorize missing target provenance or change source retention to free fixture storage. Missing independent required outcome/held lineage keeps target staged and old scope preserved, not a writable target activated by test convenience.; existing IDs TEST-DB7C4A7514DE29868B93-A8A25295C7 | Review applicability and completeness |
| Failure/recovery | L100–105, Failure decisions R112; L104: For R100-V02-3, missing same-cut trusted F-coverage or target adoption hook makes Incomplete; active readiness from independently observed candidate missing required F is Fail. Unsupported exact archive/restore tuple remains inert. Preserve source, sealed archive and rejected target custody witnesses; rerun against new isolated targets using the same immutable archive and independent authority, not the stage whose scope changed. | Review applicability and completeness |
| Acceptance evidence | L124–130, Implementation evidence packet R131; L128: VPK19 later backup packet: independent source cut and outcome ledger at C contains row k=7 and entitled F abort. Target clone may show verified read-only C only with complete required outcome/custody proof; matching k without F refuses exact restore and normal target adoption. Preserve original source root and negative clone manifest; retain current governance check separately from archive integrity. NotRun.; existing IDs TEST-DB7C4A7514DE29868B93-A8A25295C7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DB7C4A7514DE29868B93-C6867AC191, REQ-DB7C4A7514DE29868B93-7DB322AFFE and existing verification identifiers TEST-DB7C4A7514DE29868B93-A8A25295C7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Isolated backup restore harness verifies actual archive, ordered WAL and exact requested frontier including committed and abort-only receipts; compares fresh isolated opens.

Controlling and related design paths: [96-d1c-h1-fixtures-and-qualification.md](../../docs/implementation/96-d1c-h1-fixtures-and-qualification.md) · [80-d1c-b1-vectors-and-release-gates.md](../../docs/implementation/80-d1c-b1-vectors-and-release-gates.md).

### Normative behaviour and paired acceptance

**REQ-DB7C4A7514DE29868B93-R154-01.** Restore fixture MUST reject omitted abort-only WAL chain coverage even if visible committed values match.

**TEST-DB7C4A7514DE29868B93-R154-01 (NotRun; verifies REQ-DB7C4A7514DE29868B93-R154-01).** NotRun: Build archive at cut C including aborted intent O; remove O record and retain same rows. Assert restore refuses missing chain rather than reporting complete.

**REQ-DB7C4A7514DE29868B93-R154-02.** Requested cut MUST exclude later mutations and receipts and source MUST remain untouched on failed restore.

**TEST-DB7C4A7514DE29868B93-R154-02 (NotRun; verifies REQ-DB7C4A7514DE29868B93-R154-02).** NotRun: Archive source at C containing value 5, change source to 8 after C, restore twice into isolated targets; both show 5 and no later receipt; remove required key in a separate attempt and assert no target writer.

### Applicability and remaining decisions

Destructive restore never targets production; independent archive verification is not just metadata.

**Open before D4:** Actual B1/H1 implementation, restore codec and owner activation remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../../docs/implementation/94-d1c-h1-binary-extent.md) · [95-d1c-h1-exact-target-restore.md](../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-DB7C4A7514DE29868B93-R162-01.** MUST witness AllocationThrough using exact authorized extent/cursor and prove separation of F/E, H and last included physical record from terminal receipts. No same-store writer promotion or later sealed state leaks.

**TEST-DB7C4A7514DE29868B93-R162-01 (NotRun; verifies REQ-DB7C4A7514DE29868B93-R162-01).** NotRun: Base F0/E0/H1; reserve ...02 then commit Create; reserve ...03 then abort. Select second reservation: F/E unchanged from preceding commit, H=3, last included record is reservation, abort not exposed. Corrupt sealed suffix: no target publication.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Compare requested cut, observed archive coverage, and target identity separately; restore cannot inherit source writer authority. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [96-d1c-h1-fixtures-and-qualification.md](../../docs/implementation/96-d1c-h1-fixtures-and-qualification.md) · [80-d1c-b1-vectors-and-release-gates.md](../../docs/implementation/80-d1c-b1-vectors-and-release-gates.md) · [F19.md](../../docs/implementation/features/F19.md) · [F58.md](../../docs/implementation/features/F58.md) · [F75.md](../../docs/implementation/features/F75.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md).

**REQ-DB7C4A7514DE29868B93-R193-01.** A missing requested object/key MUST prevent restoration success despite a structurally intact archive.

**TEST-DB7C4A7514DE29868B93-R193-01 (NotRun; verifies REQ-DB7C4A7514DE29868B93-R193-01).** Synthetic source root r7 includes A=2 and B=3. Omit B from required coverage and attempt recovery into new target; no target root promotion. Complete branch independently compares requested cut and exact rows then obtains fresh target writer evidence; source root unchanged. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified B1/H1 or other selected exact backup/restore profile, not mixed formats..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Use one declared archive host integration source for B1-ID1/H1-ID1, d1c-id1 plus archive-id1 selectors only, no ordinary embedded target duplicates. Existing read-only coverage and cut selection is distinct from eventual adoption/restoration writer. Rev193 fresh-writer scenario remains unqualified, not part of selected case. Existing package target is samueldb-example-backup-restore, explicit integration name backup_restore, manifest-relative ../../tests/integration/backup_restore.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [96-d1c-h1-fixtures-and-qualification.md](../../docs/implementation/96-d1c-h1-fixtures-and-qualification.md) · [80-d1c-b1-vectors-and-release-gates.md](../../docs/implementation/80-d1c-b1-vectors-and-release-gates.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-DB7C4A7514DE29868B93-R194-01.** The archive read-only test MUST establish exact selected cut and reserve-only coverage without deriving source or destination write authority.

**TEST-DB7C4A7514DE29868B93-R194-01 (NotRun; verifies REQ-DB7C4A7514DE29868B93-R194-01).** NotRun: F0,E0,H1; reserve ID2, commit Create, reserve ID3, then abort. Select second reservation; F/E from preceding commit, H3, last included reservation record, later abort absent. Independent inventory includes ID3 even when no new rows. Omit allocation entry or corrupt required sealed suffix: no target publication. Inspect isolated read-only target only if coverage and verified root match; source unchanged and zero writer adoption.

**Design handoff disposition:** D4 scoped documentary handoff for inherited archive-id1 B1/H1 read-only verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Typed AP1, signatures, protected backup and writable destination adoption. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/backup_restore.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): archive-id1 B1/H1 read-only verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DB7C4A7514DE29868B93-R195-01.** Preserve the approved role boundary for archive-id1 B1/H1 read-only verification; do not use its documented handoff to widen the component or assert execution.

**TEST-DB7C4A7514DE29868B93-R195-01 (NotRun; verifies REQ-DB7C4A7514DE29868B93-R195-01).** RV195-APPROVAL-backup_restore.contract.md: verify this exact role against Rev194 scope membership archive-id1 B1/H1 read-only verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 238 — synthetic archive fixture implementation candidate

REQ-DB7C4A7514DE29868B93-R238-01: The named fixture MUST invoke the actual binary and independently verify Doc67 sealed reserve-only literal through public archive owner APIs, check F0 and exact ID2/ordinal0, wrong operation kind and WriterID refusal, absent commit, omitted/truncated/rehashed suffix refusal and absence of prior-object reuse. A synthetic linked H1 selected result MUST remain distinguishable from destination read-only materialization or writable adoption.

TEST-DB7C4A7514DE29868B93-R238-01 (NotRun documentary obligation): Execute actual integration target backup_restore against separately selected fixture binary; assert complete structural cut report and held target status; run the independently sourced reserve-only literal and named negative controls under original grant; verify resource custody returns to zero. Do not qualify full physical/native target graph or writer readiness from this result.

Earlier full host graph and destination evidence requirements remain controlling and separate.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
