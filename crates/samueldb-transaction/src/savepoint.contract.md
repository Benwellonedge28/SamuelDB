---
document_id: "SDB-DOC-CFD62689D20264D4DFB6"
title: "Rust contract: crates/samueldb-transaction/src/savepoint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 150
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/savepoint.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/savepoint.contract.md"
implementation_path: "crates/samueldb-transaction/src/savepoint.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CFD62689D20264D4DFB6-9E73E878F3","REQ-CFD62689D20264D4DFB6-53D0C7ED15","REQ-CFD62689D20264D4DFB6-R150-01","REQ-CFD62689D20264D4DFB6-R150-02"]
test_ids: ["TEST-CFD62689D20264D4DFB6-2B1D6194EB","TEST-CFD62689D20264D4DFB6-A430D5F66D","TEST-CFD62689D20264D4DFB6-CC7556B990","TEST-CFD62689D20264D4DFB6-R150-01","TEST-CFD62689D20264D4DFB6-R150-02"]
referenced_requirement_ids: ["F12","F76","P024","P099"]
prior_document_sha256: "ea2c0e777c49be4171e6a3bfacc880fbba1b976b1bfda98c32854d946576c5c9"
source_revision: "Rev145"
coverage_status: "R150 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c909396cf31ccf5dbfabad706b2d1a22105fdc23f0f55ebe16305c7ea699eb50"
paired_requirement_tests: [{"requirement":"REQ-CFD62689D20264D4DFB6-R150-01","test":"TEST-CFD62689D20264D4DFB6-R150-01","status":"NotRun"},{"requirement":"REQ-CFD62689D20264D4DFB6-R150-02","test":"TEST-CFD62689D20264D4DFB6-R150-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-transaction/src/savepoint.rs

**Revision 045 P024:** [Candidate refinement](../../../docs/implementation/271-p024-savepoint-resource-release.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/savepoint.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F76](../../../docs/implementation/features/F76.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Root transaction and staging frontier produce checkpoint handle and eligible staged-suffix undo.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Remove only staged suffix and conserve read dependencies still relevant to root decision.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidSavepoint rejects another root incarnation or expired child boundary.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Create staged edits A then B and roll to savepoint after A; only B is removed.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Transaction ownership, identities and staged resource lifetimes (R081)

Match rollback target by live marker identity and root incarnation, not reused label text. Rolling back to a retained ancestor invalidates all descendant markers and staged effects; their spill or cursor release requires ownership evidence, and surviving serializable dependencies remain. Recreating a descendant under the same label cannot validate the old handle. A stale marker must make no overlay changes.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-019](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-019).

Keep child undo savepoint-local and parent-owned changes visible only within the parent's staged scope. Rolling back child-private allocation cannot refund reservations a sibling now legitimately owns. Releasing a child folds admitted work into parent staging and never naturally creates an external commit or independent durable receipt.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: requested named savepoint profile, pinned parent and child’s owned reservation subset. Output: separate child staging ownership or Unsupported. G1-V/D1C fail before taking a child grant. For a separately qualified profile require child rollback to discard only its private effects and release only its transfers; releasing child into parent is not external commit. Test crossed or stale child handle cannot affect replacement stage.

## Paired interface R091 · M05

[Integration rule M05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m05) · [Counterpart](../../../crates/samueldb-transaction/src/isolation.contract.md).

M05 consumer of transaction/src/isolation: check explicit parent profile, current generation and owner authorization before creating child-only effect checkpoint. In qualified optional profile rollback releases only owned staged suffix and preserves root isolation dependencies. A reader observing a predicate before child rollback can still conflict with later range modification. No savepoint emulation in G1-V/D1C.

## Implementation acceptance R094-ROOT-14

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-14. In G1-V/D1C, request savepoint while owning valid writer and require Unsupported before child reservation or effect change; parent can still complete allowed operation according to its authority. In optional scoped qualification, parent stages k=1, child stages k=2 and an owned reader pin; rollback child exposes k=1 to parent while any legitimately retained root read dependency persists. No child abort generates a second durable root receipt.

## End-to-end schedule R100-T03-1

[Implementation schedule T03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t03) · [Step 2](../../../crates/samueldb-mvcc/src/conflict.contract.md#end-to-end-schedule-r100-t03-2) · [Step 3](../../../crates/samueldb-transaction/src/isolation.contract.md#end-to-end-schedule-r100-t03-3). Documentary acceptance only; not executed.

T03 · Step 1 of 3. Qualified serializable root A reads predicate [a,m) as empty, stages X after a private savepoint and rolls back to the savepoint. X and its held suffix resources vanish; retain the predicate dependency because the root uses its result for an independently staged decision.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-T03 take separate inventories of staged writes, held grants and still-used read dependencies before and after rollback to the exact savepoint. X must disappear without erasing the [a,m) predicate dependency. Verify with independent c read evidence that subsequently inserted k conflicts while z outside the interval does not conflict on that predicate alone.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

After transaction state and resource owners expose one live root attempt, bind the savepoint to that root's private staging frontier. Undo only the validated suffix and return released holds to resource accounting without deleting root-visible dependencies. Refuse a cross-root, expired or already-public handle before invoking cleanup; nested handling is not autonomous commit.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A valid current private checkpoint can remove only the owning transaction's staged suffix and return its held capacity. Foreign, expired or already publicly crossed checkpoint refuses with no undo. Preserve read dependencies on which the retained root plan still relies. A later usable savepoint must be created under the current attempt; calling rollback twice cannot undo another attempt or committed effects.

## Master clause reconciliation R117 M14-012

[Pinned master clause M14-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L710-L710) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-012). Reviewed-partial; design only, runtime NotRun.

Treat savepoints as owned markers inside one private root transaction. Passing a valid marker can remove the later staged suffix and release just its reserved memory; retain any confirmed read facts the surviving intent still depends on. Reusing a marker in another owner incarnation or after terminal publication must not undo a committed result.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Only release savepoint operations in a profile that explicitly admits them and demonstrates exact stage-suffix ownership. A valid rollback removes eligible staged edits but retains observations needed by later isolation validation. Without proof that foreign/stale or post-publication markers cannot undo effect, keep the savepoint API gated; no broader nested transactions are implied.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Reuse local staging and existing MVCC/resource dependencies to record the exact root transaction boundary. No direct language owner, physical provider or nested transaction implementation can redefine suffix rollback or mint a separate decision. On expired or mismatched marker refuse without changing visible state, live dependencies or another owner's grants.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet SAVE-RES1-SURVIVING-WITNESS, NotRun: under named optional savepoint resource-release profile, stage outer write A and descendant B that owns private spill, plus predicate read needed by surviving root. Roll back to marker and compare independent overlay/lease/dependency oracle: A and applicable read witness retained, B gone, only descendant exclusive spill returned after drain. Reused marker label cannot validate stale handle; reviewer records single cleanup and G1-V/D1C unsupported unless independently qualified.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L63: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L29: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CFD62689D20264D4DFB6-9E73E878F3 | 14 | requirement_group |
| REQ-CFD62689D20264D4DFB6-53D0C7ED15 | 19 | requirement_group |
| TEST-CFD62689D20264D4DFB6-2B1D6194EB | 24 | evidence_group |
| TEST-CFD62689D20264D4DFB6-A430D5F66D | 63 | evidence_group |
| TEST-CFD62689D20264D4DFB6-CC7556B990 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional SAVE-RES1 private marker of exact root incarnation, live ancestor, statement ordinal and reversible staging/lease high-water marks; owns descendant suffix rollback/reparenting, not independent commit.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [271-p024-savepoint-resource-release.md](../../../docs/implementation/271-p024-savepoint-resource-release.md) · [isolation.contract.md](isolation.contract.md) · [rollback.contract.md](rollback.contract.md) · [transaction.contract.md](transaction.contract.md).

### Normative behaviour and paired verification

**REQ-CFD62689D20264D4DFB6-R150-01.** MUST baseline G1-V and D1C refuse savepoint request before child admission. Under separately qualified SAVE-RES1, validate live root and marker, disallow sealed/deciding/terminal parents and foreign/stale marker. RollbackTo removes only descendants and preserves target reusable marker and surviving root dependencies.

**TEST-CFD62689D20264D4DFB6-R150-01 (NotRun; verifies REQ-CFD62689D20264D4DFB6-R150-01).** G1-V attempted marker leaves grant ledger unchanged. Optional valid parent creates A, saves marker M; child creates B with spill and predicate read. RollbackTo M drops B and child-only spill after drain, retains A/read evidence and reusable M; attempt same label from replacement root refuses without cleanup.

**REQ-CFD62689D20264D4DFB6-R150-02.** MUST ReleaseSavepoint transfer live descendant ownership into parent without external effect/decision, reclaim only exclusively unreachable hold after dependents drain, preserve surviving locks and read/predicate dependencies. Repeated/stale cleanup cannot double refund.

**TEST-CFD62689D20264D4DFB6-R150-02 (NotRun; verifies REQ-CFD62689D20264D4DFB6-R150-02).** Optional child spill hold 5 under parent, release marker into parent: parent acquires live ownership, pool unchanged, zero WAL/visible effect. Later parent abort releases 5 once; stale child release no effect. Child reads [2,5) before release; concurrent relevant journal change still participates in root isolation validation.

### Applicability and open decisions

SAVE-RES1 remains optional and separate from baseline or LOCAL-OCC1 unless independently composed; no nested autonomous decision.

**Open before D4:** Exact marker ownership and drain/lease rules require Safe Rust implementation and independent resource/dependency tests.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
