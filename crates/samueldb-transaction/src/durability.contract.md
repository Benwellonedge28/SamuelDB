---
document_id: "SDB-DOC-6E8ADD20EAEFF14B0E0C"
title: "Rust contract: crates/samueldb-transaction/src/durability.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 225
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/durability.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/durability.contract.md"
implementation_path: "crates/samueldb-transaction/src/durability.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6E8ADD20EAEFF14B0E0C-813FFB0E44","REQ-6E8ADD20EAEFF14B0E0C-6D2BA34116","REQ-6E8ADD20EAEFF14B0E0C-R150-01","REQ-6E8ADD20EAEFF14B0E0C-R150-02","REQ-6E8ADD20EAEFF14B0E0C-R159-01","REQ-6E8ADD20EAEFF14B0E0C-R160-01","REQ-6E8ADD20EAEFF14B0E0C-R163-01","REQ-6E8ADD20EAEFF14B0E0C-R224-01","REQ-6E8ADD20EAEFF14B0E0C-R225-01"]
test_ids: ["TEST-6E8ADD20EAEFF14B0E0C-A2E94225D0","TEST-6E8ADD20EAEFF14B0E0C-8E3B0DDDFA","TEST-6E8ADD20EAEFF14B0E0C-FB90353C69","TEST-6E8ADD20EAEFF14B0E0C-R150-01","TEST-6E8ADD20EAEFF14B0E0C-R150-02","TEST-6E8ADD20EAEFF14B0E0C-R159-01","TEST-6E8ADD20EAEFF14B0E0C-R160-01","TEST-6E8ADD20EAEFF14B0E0C-R163-01","TEST-6E8ADD20EAEFF14B0E0C-R224-01","TEST-6E8ADD20EAEFF14B0E0C-R225-01"]
referenced_requirement_ids: ["F09","F11","P099"]
prior_document_sha256: "b0eac3d93e240678387d3642b9546a02868a9da6ce3951d5792caf870975b69b"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a9d52f68b4331d5e69fc6f800720e384c373d96b93d3f2bf1833a290d5f0b6df"
paired_requirement_tests: [{"requirement":"REQ-6E8ADD20EAEFF14B0E0C-R150-01","test":"TEST-6E8ADD20EAEFF14B0E0C-R150-01","status":"NotRun"},{"requirement":"REQ-6E8ADD20EAEFF14B0E0C-R150-02","test":"TEST-6E8ADD20EAEFF14B0E0C-R150-02","status":"NotRun"},{"requirement":"REQ-6E8ADD20EAEFF14B0E0C-R159-01","test":"TEST-6E8ADD20EAEFF14B0E0C-R159-01","status":"NotRun"},{"requirement":"REQ-6E8ADD20EAEFF14B0E0C-R160-01","test":"TEST-6E8ADD20EAEFF14B0E0C-R160-01","status":"NotRun"},{"requirement":"REQ-6E8ADD20EAEFF14B0E0C-R163-01","test":"TEST-6E8ADD20EAEFF14B0E0C-R163-01","status":"NotRun"},{"requirement":"REQ-6E8ADD20EAEFF14B0E0C-R224-01","test":"TEST-6E8ADD20EAEFF14B0E0C-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-transaction/src/durability.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/durability.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested profile and provider/replica proof produce effective durability evidence.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate profile without fallback and reject authority before ACK if barrier or quorum is unqualified.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
DurabilityUnavailable distinguishes unsupported profile from proven business abort.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Request durable guarantee from volatile provider and verify no transaction receipt claims persistence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## LOCAL-OCC1 uncertainty holds authority (R062)

If terminal may exist and append/barrier/application evidence is incomplete, keep original operation identity and fence subsequent decisions without repurposing their grants. Require qualified re-fence, independently proven immutable prefix/terminal and coherent state install before resume; a later queued candidate revalidates all dependencies or explicitly restarts under a new admitted snapshot. No automatic logical-request digest rebinding or an abort to release queue. Fixture A sync reply lost, disjoint B and a latest read arrive: no B terminal or new current read, old eligible pin unchanged; verified A result published once, then B can attempt on current evidence or refuse.

## Transaction ownership, identities and staged resource lifetimes (R081)

Evaluate exact profile, scope and frontier evidence before reporting durability; a proof for another store incarnation, writer or earlier terminal cannot establish the current request. Hold the already defined uncertainty fence when the operation might have made a decision but required evidence is missing. Distinguish volatile completion from durable ACK even if the staged row sets match.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-061](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-061).

Resolve requested durability before admitting work and record effective guarantee in completion. Missing provider proof is unsupported or unavailable, never a fallback to volatile success. Run identical successful writes under G1-V and qualified D1C and require distinct ordinary outcome guarantees, with no network/recovery claim inferred.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-002), [M14-047](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-047).

Negotiate durability as an explicitly named qualified profile before effects; G1-V publishes volatile outcomes with no WAL promise, while synthetic local D1C requires scoped verified barrier evidence. Missing durable proof cannot dispatch the same admitted request to memory as a fallback. This is a bounded profile example, not support for every proposed durability profile.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: immutable terminal attempt identity and qualified medium evidence. Output: known durable, unresolved/fenced, or typed no-effect proof only if its profile certifies that boundary. Never inspect cached rows as barrier proof. Crash after authenticated durable decision but before local visibility must replay original evidence; corruption of required prefix blocks ordinary readiness, not a conversion to volatile. No durability bridge exists for G1-V.

## Paired interface R092 · R05

[Integration rule R05](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r05) · [Counterpart](../../../crates/samueldb-error/src/result.contract.md).

R05 producer for error/src/result: hand over scoped immutable proof class with exact effect identity: known durable terminal, explicit pre-effect refusal, or unresolved after possible barrier. No observer cancellation may change this class once authoritative. In G1-V emit known volatile result only; process memory cannot issue durable receipt evidence.

## Paired interface R093 · R07

[Integration rule R07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r07) · [Counterpart](../../../crates/samueldb-transaction/src/commit.contract.md).

R07 consumer paired with transaction/src/commit: interpret exact authority, terminal record and qualified barrier for the matching original scope. Durable evidence positive after barrier; local readable frame before proven barrier not enough. With verified terminal proof but local state application failure, preserve the authoritative disposition and deny ordinary readiness until verified recovery; cancellation can't rewrite prior commit.

## Implementation acceptance R095-ROOT-15

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-15. Hold D1C at stage after issuing terminal append, before barrier observation. Kill response path with durability status unresolved; plain readback of bytes cannot prove success and cannot justify compensating abort. Positive recorded qualifying barrier plus exact original receipt permits verified result after reconstruction; count one effect. Keep local visibility and delivery evidence in separate fields.

## End-to-end schedule R098-T03-2

[Implementation schedule T03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t03) · [Step 1](../../../crates/samueldb-transaction/src/transaction.contract.md#end-to-end-schedule-r098-t03-1) · [Step 3](../../../crates/samueldb-transaction/src/retry.contract.md#end-to-end-schedule-r098-t03-3). Documentary acceptance only; not executed.

T03 · Step 2 of 3, prove decision. Instrument barrier for original scoped outcome K. Positive branch barrier confirmed before response loss establishes authoritative terminal, independent from reconstructed visibility. Negative unconfirmed barrier after attempted terminal leaves unresolved and writer fenced, no fallback or second decision. Evidence records root/terminal identity and exact barrier outcome; never infer durability from a readable file.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T03 test the exact qualified synthetic D1C barrier and pause before the original reply after verified durability. Record device-model barrier observation, logical decision and application state separately; paired ambiguous return cannot be promoted to proved success or presumed abort. A normal function return on an unqualified fake barrier is Incomplete, not durable proof.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Implement the named D1C boundary only after provider/binding verification and exact qualified media semantics are available. Accept uniquely associated original decision/barrier evidence from the durable owner, classify confirmed versus unknown, then return that disposition to the commit path; absent or incompatible proof never becomes volatile or a known business abort.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Under qualified synthetic D1C, proved matching terminal and barrier evidence permits returning the original limited durability claim. If admission refuses before any durable effect starts, return the scoped refusal and unwind private state. If the barrier may have completed but proof is lost, original outcome stays unresolved, retain authority evidence, and retry only original lookup/recovery. A healthy mount or an ordinary return is not an alternative proof.

## Master clause reconciliation R118 M14-061

[Pinned master clause M14-061](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L778-L778) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-061). Reviewed-partial; design only, runtime NotRun.

Publish the narrowly qualified synthetic D1C durability claim only after the original scoped terminal and necessary exact media/barrier proof agree. A returned write count, an abort-only physical position or an honest volatile success is not the same evidence. A reply lost after possible durable effect remains unresolved until the authoritative original lookup can confirm its decision.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Not a G1-V positive release surface: keep persistent durability disabled there. Synthetic D1C requires current exact qualified barrier and owner/fence witnesses matching the original logical scope, not a successful write call or readback. Unsupported or uncertain provider behavior stops D1C and never triggers downgrade or acknowledged commit.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume scoped WAL terminal evidence and matching storage-API provider/barrier proofs within allowed transaction dependencies. Do not directly import physical implementations, operating-system qualification or recovery orchestration to self-certify stable media. Unsupported or ambiguous proof keeps requested durability unavailable or original outcome uncertain, not volatile fallback.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-DUR-HANDOVER: Save result shapes and hook counts for a positive volatile commit and an explicit unsupported durable request. Neither shows stable-media position, retry receipt or barrier invocation. Validate this with a separate D1C checklist rather than using absence of fsync here as evidence that a durable build can skip its provider barrier.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: LOCAL-OCC1 uncertainty holds authority (R062) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L83: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L45: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L89: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L101: Release qualification relevance R122 | Review section |
| Observability | L77: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6E8ADD20EAEFF14B0E0C-813FFB0E44 | 12 | requirement_group |
| REQ-6E8ADD20EAEFF14B0E0C-6D2BA34116 | 17 | requirement_group |
| TEST-6E8ADD20EAEFF14B0E0C-A2E94225D0 | 22 | evidence_group |
| TEST-6E8ADD20EAEFF14B0E0C-8E3B0DDDFA | 77 | evidence_group |
| TEST-6E8ADD20EAEFF14B0E0C-FB90353C69 | 113 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes exact frozen terminal attempt and named profile/provider barrier proof to classify known durable decision, verified no-effect or unresolved/fenced; provides evidence to transaction commit, not a second decision or media authority.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [commit.contract.md](commit.contract.md) · [retry.contract.md](retry.contract.md) · [manager.contract.md](manager.contract.md) · [result.contract.md](../../samueldb-error/src/result.contract.md).

### Normative behaviour and paired verification

**REQ-6E8ADD20EAEFF14B0E0C-R150-01.** MUST refuse required stable-media durability at volatile admission before creating effects; G1-V known publication returns only volatile result, no append, fsync, stable locator or retry receipt. Readability/cache state does not prove stable media.

**TEST-6E8ADD20EAEFF14B0E0C-R150-01 (NotRun; verifies REQ-6E8ADD20EAEFF14B0E0C-R150-01).** Request required durable with volatile-only provider; expect explicit DurabilityUnavailable/Unsupported as applicable, zero writer/marker/barrier effects. Then explicit volatile write succeeds with no stable-media receipt, count WAL/barrier hooks=0; process recreation does not retain data.

**REQ-6E8ADD20EAEFF14B0E0C-R150-02.** MUST accept D1C durable proof only when exact terminal identity, scope, record/barrier and qualified provider evidence match. Terminal readability without proven barrier or lost/mismatched proof is unresolved and retains fence. Verified durable effect plus failed local projection is not business abort.

**TEST-6E8ADD20EAEFF14B0E0C-R150-02 (NotRun; verifies REQ-6E8ADD20EAEFF14B0E0C-R150-02).** Inject barrier evidence for adjacent record or wrong writer, even if target frame readable; preserve original unknown and fence. Positive matching verified terminal/barrier followed by failed root materialization: no false abort, ordinary readiness blocked; verified recovery yields original decision.

### Applicability and open decisions

No concrete storage implementation or recovery orchestration; separate effect proof vs provider proof vs visible root. Replica quorum/delivery policies remain later qualification.

**Open before D4:** Barrier and crash-injection proof, actual I/O boundary and exact adapter mapping are NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Stable file barrier vs qualified reachable evidence.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-6E8ADD20EAEFF14B0E0C-R159-01.** D1C MUST require both existing authority reachability and the matching provider barrier over the exact terminal boundary; neither a readable frame nor an unrelated namespace/file barrier proves outcome.

**TEST-6E8ADD20EAEFF14B0E0C-R159-01 (NotRun; verifies REQ-6E8ADD20EAEFF14B0E0C-R159-01).** NotRun: Complete readable exact frame after P03 with prior-prefix barrier only; retain fence; qualify stored same terminal via recovered provider barrier under verified reachability before durable Resolve.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Known burn, unknown terminal and proven existing terminal are distinct. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-6E8ADD20EAEFF14B0E0C-R160-01.** D1C-ID1 MUST classify verified reachable reserve as permanent allocation evidence but not terminal receipt. Qualify ID issuance only after exact provider barrier; recovered complete reserve must be durably re-established under proven reachability before burn claims or new allocation admission across uncertain coverage.

**TEST-6E8ADD20EAEFF14B0E0C-R160-01 (NotRun; verifies REQ-6E8ADD20EAEFF14B0E0C-R160-01).** NotRun: Compare unbarriered readable R, barrier-qualified R, and matching proved Commit without local applied root. Expected: no issue from cache, burned with unknown terminal after R, known decision not Ready until coherent apply.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

For a proposed combined profile the effective proof is conjunction of authenticated exact stored extent, required durability barrier, separately authenticated conditional authoritative root publication, matching scope/epoch/key/policy, and allocation or terminal type as applicable. Do not collapse invalid proof, unavailable freshness, and definitive refusal. Once possible publication exists, generic provider error cannot establish abort.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-6E8ADD20EAEFF14B0E0C-R163-01.** Protected durability MUST require both the storage barrier and independently current matching authority decision before qualifying even an allocation-only issuance.

**TEST-6E8ADD20EAEFF14B0E0C-R163-01 (NotRun; verifies REQ-6E8ADD20EAEFF14B0E0C-R163-01).** NotRun: durable authenticated frame passes CRC and tag but authority unavailable before proof of allocation CAS; neither ID issuance nor known abort; local clean restart insufficient.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-6E8ADD20EAEFF14B0E0C-R224-01.** Exact candidate physical ordinal progression binds writer/object; no wrap or skipped predecessor. Reservation stage assessment compares privately retained WAL frame identity, exact original Core attempt scope/ledger/key/digest, expected catalog H+1 and location; terminal assessment matches existing original allocation and exact terminal identity, checks next commit or named abort reason. Physical progress is only NoSubmission, Uncertain, or exact file barrier awaiting independently qualified provider/reachability/logical owner proof; no issued ObjectID, H increment or logical receipt.

**TEST-6E8ADD20EAEFF14B0E0C-R224-01 (verifies REQ-6E8ADD20EAEFF14B0E0C-R224-01).** Compile checked real WAL/Storage API consumption interfaces and run exact candidate replay/ordinal fixtures; physical-native owner stage and actual coherent publish acceptance remain held. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.


## Rev225 — selected D1C-ID1 candidate custody

**REQ-6E8ADD20EAEFF14B0E0C-R225-01.** Terminal observation MUST use exact Commit or one-call Write Core phase and start at the next selected candidate physical coordinate, not a detached terminal or another phase. Candidate reconciliation later additionally checks exact staged scan digest and first/last ordinals. The public result conveys no owner-issued logical decision.

**TEST-6E8ADD20EAEFF14B0E0C-R225-01.** Pass: compilation and strict Clippy; native provider observation transition NotRun.
