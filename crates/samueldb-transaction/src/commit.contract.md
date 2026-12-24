---
document_id: "SDB-DOC-26CD83150D5BD1FF1178"
title: "Rust contract: crates/samueldb-transaction/src/commit.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 228
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/commit.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/commit.contract.md"
implementation_path: "crates/samueldb-transaction/src/commit.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-26CD83150D5BD1FF1178-C6867AC191","REQ-26CD83150D5BD1FF1178-7DB322AFFE","REQ-26CD83150D5BD1FF1178-R150-01","REQ-26CD83150D5BD1FF1178-R150-02","REQ-26CD83150D5BD1FF1178-R155-01","REQ-26CD83150D5BD1FF1178-R156-01","REQ-26CD83150D5BD1FF1178-R156-02","REQ-26CD83150D5BD1FF1178-R157-01","REQ-26CD83150D5BD1FF1178-R159-01","REQ-26CD83150D5BD1FF1178-R160-01","REQ-26CD83150D5BD1FF1178-R161-01","REQ-26CD83150D5BD1FF1178-R163-01","REQ-26CD83150D5BD1FF1178-R224-01","REQ-26CD83150D5BD1FF1178-R225-01","REQ-26CD83150D5BD1FF1178-R226-01","REQ-26CD83150D5BD1FF1178-R228-01"]
test_ids: ["TEST-26CD83150D5BD1FF1178-1190F25CA0","TEST-26CD83150D5BD1FF1178-C534F4D201","TEST-26CD83150D5BD1FF1178-R150-01","TEST-26CD83150D5BD1FF1178-R150-02","TEST-26CD83150D5BD1FF1178-R155-01","TEST-26CD83150D5BD1FF1178-R156-01","TEST-26CD83150D5BD1FF1178-R156-02","TEST-26CD83150D5BD1FF1178-R157-01","TEST-26CD83150D5BD1FF1178-R159-01","TEST-26CD83150D5BD1FF1178-R160-01","TEST-26CD83150D5BD1FF1178-R161-01","TEST-26CD83150D5BD1FF1178-R163-01","TEST-26CD83150D5BD1FF1178-R224-01","TEST-26CD83150D5BD1FF1178-R225-01","TEST-26CD83150D5BD1FF1178-R226-01","TEST-26CD83150D5BD1FF1178-R228-01"]
referenced_requirement_ids: ["F11","F13","P099"]
prior_document_sha256: "d7b6f46df1318a0dc9f2f5192a1efa00f2b36a91e1aa428e59cbf6bc5384baa7"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a081fc0a13018b0399acfbd766170458249552afcc0fc703d37f202e2b10095a"
paired_requirement_tests: [{"requirement":"REQ-26CD83150D5BD1FF1178-R150-01","test":"TEST-26CD83150D5BD1FF1178-R150-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R150-02","test":"TEST-26CD83150D5BD1FF1178-R150-02","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R155-01","test":"TEST-26CD83150D5BD1FF1178-R155-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R156-01","test":"TEST-26CD83150D5BD1FF1178-R156-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R156-02","test":"TEST-26CD83150D5BD1FF1178-R156-02","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R157-01","test":"TEST-26CD83150D5BD1FF1178-R157-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R159-01","test":"TEST-26CD83150D5BD1FF1178-R159-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R160-01","test":"TEST-26CD83150D5BD1FF1178-R160-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R161-01","test":"TEST-26CD83150D5BD1FF1178-R161-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R163-01","test":"TEST-26CD83150D5BD1FF1178-R163-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R224-01","test":"TEST-26CD83150D5BD1FF1178-R224-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R226-01","test":"TEST-26CD83150D5BD1FF1178-R226-01","status":"NotRun"},{"requirement":"REQ-26CD83150D5BD1FF1178-R228-01","test":"TEST-26CD83150D5BD1FF1178-R228-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-transaction/src/commit.rs

**SDL-W1 seam:** Prepare retains scoped authority but has no terminal decision. SDL-W1 Apply is single-use and submits exactly frozen effects; original reference resolves durable uncertainty. [Write design](../../../docs/implementation/114-sdl-w1-durable-retry-and-receipts.md).

**D1C seam:** For D1C, re-derive and compare frozen request digest from the normalized mutation batch; publish data/catalog and known outcome only after the required barrier. An ambiguous barrier fences rather than writing a contradictory abort. [D1C specification](../../../docs/implementation/72-d1c-transaction-execution.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/commit.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Frozen staged edits, authority/epoch checks and replay identity produce stable commit receipt or typed status.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate, append and prove decision before publishing allowed logical state and outcome at one frontier. D1C does not admit additional index/outbox behavior; G1-V does not append at all.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OutcomeUnknown keeps original identity when durable proof lost.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Kill after durable marker before publish; restart exposes exactly one decision and intent.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V commit consumes ownership (R060)

`Commit(WriteTxn) → CommittedVolatile(SnapshotStamp) | PrePublicationRefusal` consumes the writer on every return, including empty effective change set, without invoking WAL or minting a durable decision. Verify scope, expected root, cancellation and writer authority, including Close at the shared publication boundary, after the entire candidate and its typed metadata have been reserved. A failed operation before that switch returns without frontier advance and releases private holds and writer; earlier visible history never changes. A win is known CommittedVolatile even if cancellation follows the switch. No dynamic allocation or fallible provider work may introduce a contradictory result after publication.

Fixtures: previously staged K survives malformed M and publishes once; K inserted then deleted from an absent base has no effective change, consumes handle without advancement, then another writer can admit.

## D1C durable commit and separate resolution (R061)

`CommitD1c(D1cWrite, ScopedReplayKey) → D1cTerminal` freezes original canonical D1C.1 request and validates approved catalog/policy before terminal I/O. Scope exactly one reserved-target d1c.create batch or d1c.write row-only batch. No creation+row mix, extra indexes, outbox or change dispatch in D1C. Only the transaction authority admits and decides; qualified provider delivers exact member-prefix barrier evidence, not outcomes. Bind valid complete terminal to authorized operation, then atomically expose committed state and matching receipt. Uncertain persistence or apply after proven decision fences and resolves original authority; do not append a speculative second terminal to force closure. `ResolveD1c(&D1cReady, ScopedReplayKey, OriginalDigest) → D1cResolution` is authorized resolution, not a write. Verify original key and digest under current receipt rights, never regenerate digest against newer catalog. Absence during lookup is not proof of NotAdmitted. Fixture original create receipt resolves after a later DDL without extra epoch or descriptor; newly submitted stale-epoch write still refuses before terminal.

## LOCAL-OCC1 cancel/decision transition (R062)

State progresses alone through AdmittedQueue→Validating→TerminalAuthorized, then verified decision/application or unresolved recovery. Final expected authority, policy, live proof and cancel check plus ownership transfer from cancelable queue to ordered decision is one serialization decision. No later validator progresses past undecided head; read-only pin traversal remains independent. Open an ordinary current read only at an authoritative coherent publication state; if terminal evidence becomes ambiguous, freeze latest-read admission and new decisions. Older already pinned reads may continue only as their authorized exact original cuts. Never use second terminal to force queue progress.

## OFF1 schema cutover authority (R066)

Recheck the frozen schema/mapping/policy/base and original reservation at the same decision boundary as catalog activation. A conflicting stale staged effect is discarded. An uncertain terminal stays attached to the original resolver and cannot spawn a second effect.

## Commit-aligned online index cutover (R070)

Before terminal, validate current active index maintenance obligation under the commit fence. A writer staged earlier must restage under the current generation or fail before effects. Commit source and required exact postings together; hidden candidate index cannot enforce or relax constraints.

## Restart-safe rewrap runs (R072)

A rewrap item compares active target epoch, exact current candidate identity and expected wrapper/root generation. The run cursor advances only across a contiguous reconciled prefix of published rewrap, proven already-target, or proven no-longer-live references. Unknown publication retains the original item and blocks advancement, including during worker restart.

## Transaction ownership, identities and staged resource lifetimes (R081)

A commit decision consumes one frozen staged batch. Compare effect count, exact staged effect identities and validation basis before transferring it to the profile's decision authority; after transfer, no delegated worker may patch the batch. A late receipt from a prior incarnation cannot publish current staged rows. Failure after durable handoff retains the original resolution identity and honors existing fences; no new append is enabled in G1-V.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-004), [M14-061](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-061).

Carry one decision and receipt binding across all completed participant effects. For a qualified durable local path, only after its documented terminal evidence and barrier may the API report durable commit. At commit handoff, cancellation remains delivery/admission evidence, not authority to erase an outcome. Test loss of reply after barrier versus failure before any effect; preserve original identity and do not certify D1C as protected or distributed.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: scoped owner, frozen nonempty stage and final publication reservation. G1-V prepares immutable successor and makes its sole root/frontier/cancel publication check without fallible allocation; return known CommittedVolatile after swap. D1C separately submits exact terminal effects under its authorized retry domain, waits for required barrier and publishes matching state/outcome only on permitted evidence. Simulate budget failure before G1-V swap and barrier uncertainty after D1C attempt: former leaves original root, latter fences and does not append a compensating abort.

## Paired interface R089 · T03

[Integration rule T03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t03) · [Counterpart](../../../crates/samueldb-mvcc/src/snapshot.contract.md).

T03 producer for samueldb-mvcc/src/snapshot: prepare coherent next root, committed frontier and catalog epoch as one publishable unit, with required retained charges. In G1-V recheck cancel/writer before its single root switch. In D1C provide verified terminal evidence after qualifying durable barrier, not a half-materialized root. At DDL publish (frontier 1, catalog epoch 1), no observable pair mixing frontier 1 and catalog 0.

## Paired interface R093 · R07

[Integration rule R07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r07) · [Counterpart](../../../crates/samueldb-transaction/src/durability.contract.md).

R07 producer paired with transaction/src/durability: prepare and freeze exact payload and logical original operation identity before a possible durable effect. Submit immutable proof requirement for named profile; accepting a local prepared root is not deciding. For G1-V no WAL evidence created; for D1C stop on uncertain terminal barrier and fence instead of appending an abort to "clean up".

## Implementation acceptance R094-ROOT-09

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-09. Prepare a valid bounded G1-V successor at frontier 4 but withhold one unit of publication reserve before the final check. Result excludes any visible new root or position. At full reserve let atomic root switch succeed, then cancel before returning: committed volatile outcome remains and frontier is exactly 5. For separately qualified D1C, a possible terminal write with uncertain barrier yields original scoped resolution rather than the G1-V pre-effect branch. Verify the phase hook really ran.

## End-to-end schedule R098-T02-2

[Implementation schedule T02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t02) · [Step 1](../../../crates/samueldb-resource/src/reservation.contract.md#end-to-end-schedule-r098-t02-1) · [Step 3](../../../crates/samueldb-mvcc/src/snapshot.contract.md#end-to-end-schedule-r098-t02-3). Documentary acceptance only; not executed.

T02 · Step 2 of 3, switch/transfer. Pause at final publish check after successor verification. Positive path atomic root swap transfers 6 backing to successor, does not reallocate, retains previous 4 under old live reader, and reports committed volatile even when cancel follows swap. Negative preceding cancel leaves old root, releases scratch and rejected successor 6 only after drain. Observe owner IDs and completed switch, not a live operation status.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

G1-V commit gate must collect exact operation/writer ownership, old root/frontier, sufficient prepared reservation, final cancellation observation and root-switch count. Pre-switch cancel produces no new root and releases only private intent; after-switch cancel preserves CommittedVolatile and one published change. Never populate durable receipt fields or infer hidden WAL calls; a consumed no-op must not advance frontier.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Take the frozen edits, canonical request identity, live writer fence and resource evidence. Validate exact current scope, build the new private effect, and hand publication only to the engine's qualified owner at its atomic gate. For G1-V never append WAL; for D1C require terminal durability before allowed logical publication and retain scoped UnknownOutcome if proof is ambiguous.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If a G1-V request was cancelled before the atomic publication point, discard only its private stage; if that point was reached, preserve the single visible volatile result without durable retry authority. In qualified D1C, a completed original terminal proof permits returning that exact scoped outcome. An interrupted barrier or unproved original result is OutcomeUnknown with safeguards retained: resolve the same operation rather than resubmitting as fresh or claiming abort.

## Master clause reconciliation R117 M14-004

[Pinned master clause M14-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L702-L702) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-004). Reviewed-partial; design only, runtime NotRun.

For the first local volatile profile expose the coherent replacement root, epoch and frontier as one publish boundary, never a successful row mutation before the root swap. For separately admitted synthetic D1C keep physical barrier/terminal evidence distinct from logical publication. If allowed terminal proof is unavailable, hold original outcome unresolved without making up loss or duplicate effect.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

A required G1-V exit is one coherent logical publication of each accepted stage, with no WAL, durable attempt or provider call. Before/after cut witnesses and actual old/new effects distinguish cancellation from observed success. Separately qualified D1C needs its exact terminal/barrier evidence; missing proof is unresolved, not cleanly aborted or volatile fallback.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Transaction can consume the approved storage API, catalog/model/schema, security/resource, exact MVCC and WAL owner evidence in eligible profiles. It cannot import a concrete native file-layout implementation, recovery orchestration or an outbound stream as a second decision owner. In G1-V exercise no WAL at all; in D1C keep unknown when exact owner proof is missing.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-COMMIT-HANDOVER: Deliver cancellation immediately before the final in-boundary check and separately immediately after the coherent switch. Preserve event order for reserve, check, switch and result. The first run has no publication; the second has one known volatile result. An allocator failure injector must see zero new fallible allocation points in the switch itself.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-012

**Numeric cancel before publication.**

- **Input and exact expected result:** In two exact wide-value G1-V attempts inject cancellation just before final publication check and just after root switch. First leaves the prior committed value, second returns known volatile completion and exposes the new exact value to fresh pins; both conserve accounting.
- **Scope, failure and reviewer evidence:** Collect owner switch record and reader witness separately from client return. Wrong-scope or failed budget before switch cannot yield a volatile or durable publication result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L45: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L103: Build prerequisites and handoff R108 | Review section |
| Data model | L45: OFF1 schema cutover authority (R066) | Review section |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L67: Implementation handoff R085 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | L39: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L109: Failure decisions R112 | Review section |
| Serialization | L43: literal candidate | Review context |
| Compatibility | L121: Release qualification relevance R122 | Review section |
| Observability | L97: G1-V first-build evidence R102 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L49: Commit-aligned online index cutover (R070) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-26CD83150D5BD1FF1178-C6867AC191 | 16 | requirement_group |
| REQ-26CD83150D5BD1FF1178-7DB322AFFE | 21 | requirement_group |
| TEST-26CD83150D5BD1FF1178-1190F25CA0 | 26 | evidence_group |
| TEST-26CD83150D5BD1FF1178-C534F4D201 | 133 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Transaction commit authority consumes frozen validated nonempty effects, exact original identity, current writer/fence and reserved successor. Coordinates logical decision and coherent publication through qualified engine/MVCC/catalog and profile-specific WAL/barrier evidence; no direct physical provider.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [manager.contract.md](manager.contract.md) · [state.contract.md](state.contract.md) · [durability.contract.md](durability.contract.md) · [retry.contract.md](retry.contract.md) · [snapshot.contract.md](../../samueldb-mvcc/src/snapshot.contract.md).

### Normative behaviour and paired verification

**REQ-26CD83150D5BD1FF1178-R150-01.** MUST G1-V prepare complete immutable successor and take one atomic current writer/cancel/root switch with frontier/catalog/data metadata and result, no fallible allocation in switch. Post-switch cancellation cannot convert known CommittedVolatile to abort; no WAL frames or durable receipt.

**TEST-26CD83150D5BD1FF1178-R150-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R150-01).** Create a relation at genesis with independent observation of root/frontier/catalog and linked reservation charges. Deliver cancel before final publication check: no root switch and no frontier increment; rerun and deliver after swap: root/frontier 1 and catalog epoch 1 with known volatile result. Multiple readers never see (frontier 1, epoch 0), no WAL invocations; allocation injector reports zero fallible operations at switch.

**REQ-26CD83150D5BD1FF1178-R150-02.** MUST for qualified D1C rederive canonical frozen mutation batch digest and compare with original admitted replay identity, validate required scope/current authority and append only admitted terminal frames. Publish matching result/root only after verified barrier exact terminal proof. Ambiguous durable write/sync fences and resolves same operation, never writes compensating abort or re-executes.

**TEST-26CD83150D5BD1FF1178-R150-02 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R150-02).** D1C inject interruption after terminal bytes written but barrier result unknown; ensure no public new root/frontier, no contradictory marker, new writers fenced and original lookup unresolved. On controlled recovery with matching proof, apply whole original batch once including matching receipt; lost-reply retry returns same effect/digest, no additional publication.

### Applicability and open decisions

Volatile and D1C evidence are distinct; independently gated durable profiles and optional SDL-W1/LOCAL-OCC1 cannot activate at baseline. Storage API supplies provider evidence; transaction owns decision, not physical format.

**Open before D4:** Exact Safe Rust publication primitive, qualified barrier evidence and crash-prefix tests NotRun; no stable durability claim from this documentation.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

The already specified coherent switch reserves and checks each coordinate which actually changes, independently. For G1-V schema creation the transaction owner receives the catalog owner’s checked successor epoch and a checked successor frontier before final publication; rejection of either means consumed writer and no root switch. A row-only batch retains catalog epoch unchanged and checks only its required increments; no unused successor epoch is reserved. A value at the last representable catalog epoch is not itself evidence of a failed row-only publication. These checks do not transfer catalog semantics or invent a public counter limit or durable outcome.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [version.contract.md](../../samueldb-mvcc/src/version.contract.md) · [transaction.contract.md](transaction.contract.md) · [transaction.md](../../../docs/implementation/crates/transaction.md).

**REQ-26CD83150D5BD1FF1178-R155-01.** G1-V commit MUST reject an exhausted required catalog-epoch increment before schema publication and preserve old coherent metadata/data root; an otherwise eligible row-only commit MUST not fail merely because unchanged catalog epoch is at its last representable value.

**TEST-26CD83150D5BD1FF1178-R155-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R155-01).** NotRun — inject valid live catalog at last representable epoch while frontier 12 can advance; stage one new relation and commit. Verify consumed writer, no schema visibility, frontier 12, old epoch unchanged, no WAL/receipt. Admit a new writer using an existing object and valid full Put: commit publishes frontier 13 with unchanged maximal catalog epoch and exactly one volatile success. One-before-last catalog control allows one valid create to reach maximum.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Volatile transaction-to-provider publication handoff

The transaction owner freezes the sole owned private stage, checks nonempty effective write set, current grant/authority, expected complete root stamp, and required checked successor frontier and (when creation) catalog epoch. Fully precompute typed CommittedVolatile result payload and reserve all candidate/root, staging, state/ledger and output capacity before attempting publication. Submit one nonduplicable prepared candidate and owner-scoped publication request to the memory provider through approved injected storage port; no new reverse owner dependency or stable public ABI is implied. A preparation refusal consumes the submitted writer with proven no publication and cleanup according to prior state, not an ambiguous durable outcome.

The provider executes the fixed final compare and install under the instance mutex, observing same-incarnation gate, current writer ID, expected current slot+stamp, qualified scope revision, fresh monotonic deadline sample and transaction cancellation flag. Cancellation/close enters that same gate: if it wins before switch, retire private prepared slot and report typed prepublication refusal; after switch owner terminal state is known committed volatile, not abort. On successful install the provider returns scoped InstalledVolatile evidence as preconstructed data; transaction owner maps it to the exact already reserved result without callbacks, allocation, rechecking to a different business decision or durable retry identity. Post-switch cleanup failure cannot alter known committed result; pending private cleanup retains its exact charge. On prevention of a qualified lock entry/owner proof before install, fail unavailable and never claim readiness from poisoned state; process loss destroys the entire incarnation, no historical NotAdmitted claim. Terminal linearization, writer detachment and owned charge transfer happen as one coordinated state update; cleanup happens outside mutex, with no unrelated resource release.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [state.contract.md](state.contract.md) · [manager.contract.md](manager.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-26CD83150D5BD1FF1178-R156-01.** Commit owner MUST prepare complete volatile result and reserved accounting transfer before the one checked provider installation; successful exact installed evidence MUST map to known CommittedVolatile without fallible allocation or receipt creation.

**TEST-26CD83150D5BD1FF1178-R156-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R156-01).** NotRun — Interrupt after provider slot switch but before ordinary caller return; trigger cancellation and allocator refusal hooks. Returned result remains same prebuilt volatile stamp, one switch, zero durable operations; only actual cleanup remains.

**REQ-26CD83150D5BD1FF1178-R156-02.** Cancellation, Close and publication MUST arbitrate at the same instance mutex and preserve losing attempt ownership boundaries.

**TEST-26CD83150D5BD1FF1178-R156-02 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R156-02).** NotRun — Close wins just before prepared slot gate: no root advance and writer consumed, staged slot detached to cleanup. Separate schedule install wins before Close: result known volatile and old reader pins retained for drain, no new admission.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

The public borrowed WriteToken does not make Commit a retryable stage operation. On an accepted Commit invocation (including empty effective set, prebuild failure, stale/cancel/deadline or final prepublication refusal) the owning coordinator makes the transaction terminal, drops/fences only its unpublished authority and detaches the exact writer/base pin; the typed refusal describes the specific no-install outcome when known. The caller must BeginWrite anew for a new attempt. A refusal before scope/handle/permit admission cannot consume another writer. A poisoned/unavailable unresolved cleanup fences the affected incarnation and retains exact outstanding ownership, with no assertion of abort if install evidence is unproved. Upon successful switch, set terminal installed evidence together with writer detachment inside the final gate. Any subsequent resource cleanup error is a separate disposition retaining exact charge; it cannot be substituted for the known committed result or trigger re-publication. Core wrapper marks the existing borrowed token terminal and can only settle cleanup on Drop; never dispatch Abort as reversal of a committed result. No durable or exported resolution exists.

Controlling design references: [manager.contract.md](manager.contract.md) · [transaction.contract.md](transaction.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-26CD83150D5BD1FF1178-R157-01.** An admitted G1-V Commit attempt MUST terminate its original writer and distinguish pre-admission refusal, known no-install refusal and known successful switch; cleanup failure MUST NOT turn known volatile commit into abort.

**TEST-26CD83150D5BD1FF1178-R157-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R157-01).** NotRun: fail granted successor build after accepted Commit W1 and require terminal, no second Commit on W1; unauthenticated request using W2 foreign token leaves W2 live; qualified W3 switches then injected cleanup failure retains charge but returns preconstructed known CommittedVolatile, no second switch.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Known decision vs publication and caller result.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-26CD83150D5BD1FF1178-R159-01.** D1C MUST preserve a known terminal decision across local apply failure, fence admission, and refrain from ordinary success until the coherent publication boundary is met. G1-V switch rules MUST NOT supply durable evidence.

**TEST-26CD83150D5BD1FF1178-R159-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R159-01).** NotRun: Inject P04 with failed root apply and assert no abort, no new writer, one original terminal and coherent recovery before Ready; compare G1-V no receipt.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Barrier layering and exact reserved create apply. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md).

**REQ-26CD83150D5BD1FF1178-R160-01.** Mode3 Create commit MUST requalify exact stored reservation scope, target, original effect bytes/digest and current fence; existing terminal barrier and coherent publication remain independently necessary. Recovery via existing typed evidence ports may settle original terminal only; Transaction remains logical result owner and does not import Recovery concrete implementation.

**TEST-26CD83150D5BD1FF1178-R160-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R160-01).** NotRun: After verified reserve2 and Commit bytes, lose terminal barrier: no result/root and no new ID for original retry. Once qualified terminal is applied recover exactly one create with ID2 and original receipt.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. Commit MUST require terminal barrier proof for the exact active file and range, current provider instance and fence; a reservation barrier cannot substitute even on the same file. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-26CD83150D5BD1FF1178-R161-01.** Commit MUST require terminal barrier proof for the exact active file and range, current provider instance and fence; a reservation barrier cannot substitute even on the same file.

**TEST-26CD83150D5BD1FF1178-R161-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R161-01).** Reservation extent X has proof; complete terminal bytes Y lack it. No terminal success or published root.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Upon proposed protected Create, exact old root/writer/key/policy fence, prior allocation witness, exact terminal bytes and original receipt intent are frozen under transaction-owned coordination. Publish successor terminal root only after required barriers and matching conditional decision. A protected allocation-only transition may advance H/generation/coverage but cannot supply terminal proof. Same authorization recheck; no second inferred decision from tag or storage fsync.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md).

**REQ-26CD83150D5BD1FF1178-R163-01.** Protected commit MUST require the authoritative terminal decision bound to this original operation and complete authenticated extent, distinct from the earlier allocation-only decision.

**TEST-26CD83150D5BD1FF1178-R163-01 (NotRun; verifies REQ-26CD83150D5BD1FF1178-R163-01).** NotRun: reserve H3/G8 confirmed; terminal encrypted write is durable but G8→G9 CAS reply lost; no successful receipt from reserve or fsync; resolve G9 and original intent only.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-26CD83150D5BD1FF1178-R224-01.** Candidate d1c.create decision position must equal checked next frontier; catalog epoch <= frontier, checked +1. This numerical candidate never establishes applied logical visibility, actual terminal barrier or application commit.

**TEST-26CD83150D5BD1FF1178-R224-01 (verifies REQ-26CD83150D5BD1FF1178-R224-01).** Actual WAL checked batch and exact candidate advancement; repeated/conflicting reservation refuses, reserve-only preserves decision cut. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.


## Rev225 — selected D1C-ID1 candidate custody

**REQ-26CD83150D5BD1FF1178-R225-01.** A structural candidate commit MUST have exactly one Begin, one Put to reserved catalog ObjectID 1 with absent old version and inline payload, one matching terminal Commit, correct prior F/E and consecutive cut; exact CV1 Bytes object key matches candidate ID via WAL/Encoding. Standalone Abort requires matching retained reservation, exact original scope/digest/TxID and supported reason; no mixed mutations or external intent. Descriptor bytes passed here are candidate exact comparison only, not proof of typed owner encoding or D1C.1 digest recomputation.

**TEST-26CD83150D5BD1FF1178-R225-01.** Pass: actual structurally scanned WAL batch with exact key and descriptor, wrong descriptor, wrong first ordinal, cancellation; prepare leaves candidate F/E unchanged. Typed descriptor recomputation/terminal apply NotRun.


## Rev226 — canonical D1C create request and mutation binding

**REQ-26CD83150D5BD1FF1178-R226-01.** Selected allocated Create terminal preflight MUST reconstruct complete D1C.1 canonical request from verified descriptor bytes, reserved catalog target and allocated object key, previous catalog epoch and exact StoreID/tenant. Verify complete nested descriptor semantics through existing Storage API codec. Compare full recomputed digest with original allocation identity independently of structural frame/batch digest. No ID issuance or publication.

**TEST-26CD83150D5BD1FF1178-R226-01 (NotRun documentary status; actual local evidence separately tracked).** Actual reservation/Begin/catalog Put/Commit candidate with canonical descriptor and recomputed request digest accepted only as structural plan; altered descriptor, ordinal, cancellation or inconsistent request digest refuses.


## Rev228 — successive exact creates and selected historical verification

**REQ-26CD83150D5BD1FF1178-R228-01.** Use one exact canonical logical Create range verifier for live terminal preparation and a selected historical range, including sealed scanned segments. Live preparation rejects sealed/earlier terminal targets. Historical typed verification must bind inclusive first and explicit terminal index to one Begin+catalog Mutation+Commit, policy0, exact original key and digest, previous F/E, exact allocated object key, complete descriptor plus independently recomputed D1C.1 digest. Do not infer coherent materialization or actual recovered authority.

**TEST-26CD83150D5BD1FF1178-R228-01 (NotRun documentary status; actual local execution separately registered).** Selected actual batch test accepts exact typed canonical bytes and refuses a separately re-CRC/rehashed alternate descriptor carrying original logical digest; selected historical replay checks exact range separately from structural diagnostic fixture.
