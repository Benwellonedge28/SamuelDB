---
document_id: "SDB-DOC-CACDCBCE5E10ACA8AA32"
title: "Rust contract: crates/samueldb-mvcc/src/version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 225
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/version.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/version.contract.md"
implementation_path: "crates/samueldb-mvcc/src/version.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CACDCBCE5E10ACA8AA32-813FFB0E44","REQ-CACDCBCE5E10ACA8AA32-6D2BA34116","REQ-CACDCBCE5E10ACA8AA32-R150-01","REQ-CACDCBCE5E10ACA8AA32-R150-02","REQ-CACDCBCE5E10ACA8AA32-R158-01","REQ-CACDCBCE5E10ACA8AA32-R159-01","REQ-CACDCBCE5E10ACA8AA32-R160-01","REQ-CACDCBCE5E10ACA8AA32-R225-01"]
test_ids: ["TEST-CACDCBCE5E10ACA8AA32-A2E94225D0","TEST-CACDCBCE5E10ACA8AA32-DCB9B47944","TEST-CACDCBCE5E10ACA8AA32-D1764D4AC7","TEST-CACDCBCE5E10ACA8AA32-R150-01","TEST-CACDCBCE5E10ACA8AA32-R150-02","TEST-CACDCBCE5E10ACA8AA32-R158-01","TEST-CACDCBCE5E10ACA8AA32-R159-01","TEST-CACDCBCE5E10ACA8AA32-R160-01","TEST-CACDCBCE5E10ACA8AA32-R225-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "c01f34d14820488dafff0e9de1bb62e24fb17f81aae8db168547ef79913c329f"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "30440958ac6a35d868653ce6ddc36c3613d1afd49ce31a6f23b882126d830630"
paired_requirement_tests: [{"requirement":"REQ-CACDCBCE5E10ACA8AA32-R150-01","test":"TEST-CACDCBCE5E10ACA8AA32-R150-01","status":"NotRun"},{"requirement":"REQ-CACDCBCE5E10ACA8AA32-R150-02","test":"TEST-CACDCBCE5E10ACA8AA32-R150-02","status":"NotRun"},{"requirement":"REQ-CACDCBCE5E10ACA8AA32-R158-01","test":"TEST-CACDCBCE5E10ACA8AA32-R158-01","status":"NotRun"},{"requirement":"REQ-CACDCBCE5E10ACA8AA32-R159-01","test":"TEST-CACDCBCE5E10ACA8AA32-R159-01","status":"NotRun"},{"requirement":"REQ-CACDCBCE5E10ACA8AA32-R160-01","test":"TEST-CACDCBCE5E10ACA8AA32-R160-01","status":"NotRun"},{"requirement":"REQ-CACDCBCE5E10ACA8AA32-R225-01","test":"TEST-CACDCBCE5E10ACA8AA32-R225-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-mvcc/src/version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/version.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed object key, commit coordinate and value/tombstone produce immutable version identity.

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Represent recorded facts without rewriting historical state and bind namespace/incarnation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
VersionConflict refuses duplicate coordinate with divergent content.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Insert different contents at the same version coordinate and observe immutable original retained.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## MVCC visibility, version evidence and retention (R081)

Represent a tombstone as an explicit version variant, not a missing value, zero bytes or null. Replay of the exact same identity and immutable content is idempotent; same coordinate plus divergent value or tombstone is an integrity conflict. Repacking bytes under another physical root does not change logical version identities.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-006), [M14-021](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-021), [M14-022](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-022).

Order versions inside the admitted authority domain using its verified commit coordinate, and bind stable logical identity separately from physical location. When two logical commits encode equal row bytes, preserve both version references; moving their storage cannot synthesize new logical versions. Refuse cross-domain coordinate comparison unless a qualified mapping supplies its semantics.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-020](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-020).

Represent exact immutable version identity, eligibility and absence separately. Same logical key observed before and after a put/delete ABA can produce absent values at both cuts but not equivalent dependency evidence. Verify distinct commit identities and preserve intervening version evidence where the admitted isolation profile requires it.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: typed row key, logical version/authority coordinate and qualified value or tombstone. Output: immutable scoped version entry. Select payload variant independently from current display field names or physical pointer; validate identity before reuse. Two scoped versions with same value bytes remain distinct. A tombstone hides earlier values at a later cut, while still-retained reader at earlier cut continues to see its original value.

## Paired interface R090 · F13

[Integration rule F13](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f13) · [Counterpart](../../../crates/samueldb-mvcc/src/vacuum.contract.md).

F13 producer for mvcc/src/vacuum: supply qualified version identity, explicit tombstone state, authorized root membership and original logical cut context; physical relocation changes no logical version. A root reusing location P with different generation retains distinct identity. Output proof describes reachability/retirement inputs, not erasure permission.

## Implementation acceptance R097-ROOT-12

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D12. Store exact typed value 7, then tombstone, then identical value 7 under successive admitted positions 2, 3, 4. Read cut=2 and cut=4 value equal but exact version identity not interchangeable. Middle position is qualified absence under visibility rules, not typed Null. A projected identical scalar cannot prove an original effect, refetch predecessor, or authorize a version-conditioned update.

## End-to-end schedule R100-T02-1

[Implementation schedule T02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t02) · [Step 2](../../../crates/samueldb-mvcc/src/visibility.contract.md#end-to-end-schedule-r100-t02-2) · [Step 3](../../../crates/samueldb-mvcc/src/garbage_collection.contract.md#end-to-end-schedule-r100-t02-3). Documentary acceptance only; not executed.

T02 · Step 1 of 3. In a qualified retained-history profile, publish value A for K at c4 then tombstone K at c6; pin reader R at c5 before c6 publishes. Inject a divergent duplicate at c6 and refuse it; retain the original tombstone identity, not a rewritten earlier version.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

In R100-T02 retain an independent version expectation for c4=A and c6=tombstone. Feed a divergent duplicate at c6 without relaxing namespace or incarnation checks. Compare immutable record/history identity via an already pinned reader and verified latest handle; refusal must not rewrite the tombstone or retire c4 while required.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use typed object identity, canonical value or tombstone, and an authorized logical publication coordinate from the owning operation. Build the immutable version privately before inserting it at that exact coordinate; hand stable chain entries to visibility. Reject a divergent duplicate instead of replacing existing history or adopting a received/copy coordinate as committed.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A qualifying new exact coordinate and canonical value/tombstone can append one immutable version. Same coordinate with different typed content must reject without replacement; invalid scope reveals no history. Release only candidate staging, keeping original pins valid. Reattempt must compare current authorized coordinate and cannot use a new label to rewrite the old fact.

## Master clause reconciliation R117 M14-021

[Pinned master clause M14-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L723-L723) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-021). Reviewed-partial; design only, runtime NotRun.

A version identity binds scope and logical publication coordinate to immutable canonical value or tombstone; input that proposes a different content at the same exact identity cannot replace the original. Keep encoded carrier and physical position separate from logical version order so copied bytes cannot invent a second version.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Qualify only whichever named thin-slice version chain is actually used; for G1-V demonstrate immutable staged versus published versions without requiring durable historical retention. Divergent content at identical version coordinate cannot overwrite old reader state. Broader retained history or recovery needs separate qualified evidence rather than the local pointer-swap witness.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The types edge supplies canonical typed values and core supplies scope, while MVCC owns version identity/order, not encoded storage ordering or index semantics. Do not import encoding or a concrete provider to reconstruct logical commit position from page layout. Divergent duplicate identity must fail without overwriting immutable version facts.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-VERSION-HANDOVER: Seed the owning volatile counter at its last admissible position through a test-only injection, then request a write that would wrap. Retain both root content and the pre/post position, proving no wrapped successful version and no publication. Repeat without the injected exhaustion as an admission control.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-mvcc/src/version.rs | Review section |
| Observability | L27: MVCC visibility, version evidence and retention (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CACDCBCE5E10ACA8AA32-813FFB0E44 | 12 | requirement_group |
| REQ-CACDCBCE5E10ACA8AA32-6D2BA34116 | 17 | requirement_group |
| TEST-CACDCBCE5E10ACA8AA32-A2E94225D0 | 22 | evidence_group |
| TEST-CACDCBCE5E10ACA8AA32-DCB9B47944 | 67 | evidence_group |
| TEST-CACDCBCE5E10ACA8AA32-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Inputs: typed object/key, exact store/incarnation and commit coordinate supplied by owner, qualified value or tombstone, scope and type/descriptor context. Output: immutable logical version entry; version identity is not derived from row bytes, display name, physical pointer or timestamp. No commit is minted here.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [MVCC.md](../../../docs/transactions/MVCC.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [visibility.contract.md](visibility.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md).

### Normative behaviour and paired verification

**REQ-CACDCBCE5E10ACA8AA32-R150-01.** MUST retain immutable version identity and exact payload variant. A duplicate coordinate within same logical object/key/domain with divergent content refuses VersionConflict without replacing prior version. A new qualified commit containing byte-identical value is still a distinct version; tombstone is not an explicit Null value and cannot erase an older retained occurrence.

**TEST-CACDCBCE5E10ACA8AA32-R150-01 (NotRun; verifies REQ-CACDCBCE5E10ACA8AA32-R150-01).** NotRun: (K,c4,value Integer 7) then attempt same exact identity with Integer 8 → conflict; later committed (K,c5,7) has separate identity, c6 tombstone hides at c6 only, earlier pinned cut c4 still returns 7. Attempt to reuse same coordinate from distinct incarnation cannot attach to old chain.

**REQ-CACDCBCE5E10ACA8AA32-R150-02.** MUST validate typed and scoped ordering only in the admitted coordinate domain; reject incompatible identity or exhausted representational counter without wrap, modulo reinterpretation or fallback to encoded ordering. Transaction owns assigned frontier; an MVCC candidate never promotes privately staged data into commit evidence.

**TEST-CACDCBCE5E10ACA8AA32-R150-02 (NotRun; verifies REQ-CACDCBCE5E10ACA8AA32-R150-02).** NotRun: inject last admissible volatile frontier and request a next writer publication that would wrap. Owner root/frontier stays unchanged and no wrapped Version appears. Positive control one-before-last may advance to last only under valid decision. Equivalent stored bytes from unrelated domain cannot be compared as same version.

### Applicability and open decisions

Local immutable logical identity is shared; D1C physical record layouts and durable position evidence belong to their qualified codec/WAL/transaction owners. G1-V does not persist or import version proof across restart.

**Open before D4:** Exact Rust checked identity constructors and compatible comparison registry/interface, final counter exhaustion path and concurrent publication tests NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For G1-V consume an owner-qualified immutable visible row/entry in the exact current or pinned root with original visible_commit_position and incarnation, not a version chain materialization or persistent WAL record. A byte-identical successful Put has new position; copied untouched entry keeps its original position, and Delete uses private overlay tombstone followed by omission from complete successor root. Old pinned root independently retains earlier visible entry. Conflicting expected coordinate within an admitted operation is native Serialization when it is a proved predecessor conflict; conflicting immutable published membership from a malformed internal root is Corrupt and fences instead of silently choosing either. Foreign scope Denied precedes both. This resolves baseline representation using R157 physical member shapes; historical chains and durable format remain separate.

Controlling design references: [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-CACDCBCE5E10ACA8AA32-R158-01.** G1-V version visibility MUST preserve each entry original position, with no historical chain or durable tombstone requirement in the complete current root.

**TEST-CACDCBCE5E10ACA8AA32-R158-01 (NotRun; verifies REQ-CACDCBCE5E10ACA8AA32-R158-01).** NotRun: retain old root at c4 with K=7, commit unrelated L at c5, then byte-identical Put K at c6 and Delete c7. K retains c4 at c5, gains c6 at c6, absent at c7 while pinned c4 still returns 7; missing/corrupt root inventory never creates a version.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Version publication MUST apply verified commit once and never create a data version for an abort-only terminal unit. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-CACDCBCE5E10ACA8AA32-R159-01.** Version publication MUST apply verified commit once and never create a data version for an abort-only terminal unit.

**TEST-CACDCBCE5E10ACA8AA32-R159-01 (NotRun; verifies REQ-CACDCBCE5E10ACA8AA32-R159-01).** Replay the same Commit twice plus a separate abort; exactly one committed version appears.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Version publication MUST exclude reserve-only edges and use the existing coherent apply boundary for qualified terminal commits. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-CACDCBCE5E10ACA8AA32-R160-01.** Version publication MUST exclude reserve-only edges and use the existing coherent apply boundary for qualified terminal commits.

**TEST-CACDCBCE5E10ACA8AA32-R160-01 (NotRun; verifies REQ-CACDCBCE5E10ACA8AA32-R160-01).** Reservation 02 has a barrier without a terminal record; no visible version. Qualified later matching Create commit creates exactly one.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-CACDCBCE5E10ACA8AA32-R225-01: A pure successor plan MUST distinguish create reservation (H+1 only), abort (unchanged), create commit (F+1 and E+1, H unchanged) and row commit (F+1 only). Invalid E>F or H=0, counter overflow and wrap are refused. Plan coordinates do not establish actual durable reservation, terminal, visible membership, or coherent root installation.

TEST-CACDCBCE5E10ACA8AA32-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.
