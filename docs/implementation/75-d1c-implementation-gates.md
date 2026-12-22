---
document_id: "SDB-DOC-E6B44495D046C83EEC9A"
title: "D1C implementation order, conformance and provider gates"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/75-d1c-implementation-gates"
contract_level: 3
design_path: "docs/implementation/75-d1c-implementation-gates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E6B44495D046C83EEC9A-R159-01","REQ-E6B44495D046C83EEC9A-R162-01"]
test_ids: ["TEST-E6B44495D046C83EEC9A-R159-01","TEST-E6B44495D046C83EEC9A-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "88268016932e2af2b380f34e9b3553b08375ce0bfd6a3f948022464dc598bf22"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5cd80586bdc44736c59bd7a06c6e1badc6292db4c305bc955df52495f635cd82"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-E6B44495D046C83EEC9A-R159-01","test":"TEST-E6B44495D046C83EEC9A-R159-01","status":"NotRun"},{"requirement":"REQ-E6B44495D046C83EEC9A-R162-01","test":"TEST-E6B44495D046C83EEC9A-R162-01","status":"NotRun"}]
---

# D1C implementation order, conformance and provider gates

**Revision 085:** [Scoped implementation order](416-r085-first-implementation-handoff.md#build-sequence-and-exit-conditions) keeps D1C mode 2, archive verification and optional profiles independently qualified.

**Revision 061:** The durable file companions below are refined in place. [Native concurrency](402-r061-native-engine-concurrency.md) is an engine constraint; D1C keeps one active writer while readers overlap. The optional native concurrent-write profile is separate.

**Revision 055:** [Scoped design refinement](374-r055-recovery-and-movement-handoff.md); applies only to the named candidate profiles.

**Revision 052:** [Scoped design refinement](355-r052-durable-implementation-handoff.md); applies only to the named first profiles.

**Revision 014:** [B1 archive spec](77-d1c-b1-archive-byte-format.md) and [B1 conformance](80-d1c-b1-vectors-and-release-gates.md) specify C06. [Same-store relocation](79-d1c-restore-and-promotion.md) requires separate provider exclusion proof.

**Design-only handoff.** Every ticket starts at a planned Rust file’s existing companion. No code, provider proof, stable-format approval or production readiness is included. Failed dependencies keep dependent capabilities disabled; no placeholder reports success.

| Ticket | Own existing seam | Deliverable and measurable exit |
|---|---|---|
| C01: mode and typed decode | [Database open](../../crates/samueldb-core/src/database.contract.md), [codec validation](../../crates/samueldb-encoding/src/validation.contract.md) | Interpret mode 2 during verified open, never on naked files. Parse V1 and V2–V7 with exact consumption. Test truncated framing at every byte boundary, trailing bytes, unknown type, count/length outside active budget and one-bit changes in checksum-covered bytes using independent oracles. Keep mode 1 behavior. |
| C02: catalog admission | [Catalog validation](../../crates/samueldb-catalog/src/validation.contract.md), [schema validation](../../crates/samueldb-schema/src/validation.contract.md) | Implement exact descriptor rules, reserved target and DDL publication. Verify V3/V4, N02/N07, physical order vs epoch verification, duplicate name/field, and data-before-DDL refusal. Stop if any status permits falsely reconstructed schema. |
| C03: typed volatile slice | [MVCC visibility](../../crates/samueldb-mvcc/src/visibility.contract.md), [numeric round trip](../../tests/integration/numeric_roundtrip.contract.md), [isolation](../../tests/integration/isolation.contract.md) | Execute reference steps A–D and H without durable receipts, check order/pagination N09, no lossy numeric conversion. Include model-based schedules interleaving two readers with one writer and assert atomic snapshot acquisition. |
| C04: durable decision | [Commit](../../crates/samueldb-transaction/src/commit.contract.md), [WAL validation](../../crates/samueldb-wal/src/validation.contract.md) | Recreate V8/V9 separately from WAL bytes; counters and key-bound receipt appear together. Verify N03–N06 and original outcome on E/F, full cross-check of normalized request vs committed mutation frames; reject inconsistent required history. |
| C05: checkpoint and restart | [Checkpoint](../../crates/samueldb-checkpoint/src/checkpoint.contract.md), [recovery validation](../../crates/samueldb-recovery/src/validation.contract.md), [crash recovery](../../tests/integration/crash_recovery.contract.md) | Prove G, N07/N08 on model provider and qualified host; old pinned readers, typed row digest and eligible outcomes preserved as specified. Independently read the logical argument encoding and distinguish it from file digests. |
| C06: restore verification | [Restore](../../crates/samueldb-backup/src/restore.contract.md), [backup restore](../../tests/integration/backup_restore.contract.md) | Copy to an isolated new target from a consistent pin, cross-check scope/frontier and exact bytes, repeat reopen and required-outcome verification twice, show source unchanged. Keep restore inspection separate from authorized promotion. |

## Deterministic cut protocol

1. Use the checked vectors and a frozen sequence of logical operations. Record seed, profile, expected barriers, starting StoreID/WriterID/frontier, request/receipt digests, exact catalog and output bytes. Use independently encoded expected values; do not use the production codec to generate the only oracle.
2. On a model provider, schedule a cut before and after each append, file barrier, state publication, response, temp slot replacement and parent metadata barrier. Enumerate durable outcomes allowed by the provider contract plus short writes, errors or interrupted sync. Crash/restart starts with no process memory, snapshots or cached receipts. Provider model failures are not power-loss data.
3. For each run compare effective capability, verified published frontier, epoch, canonical typed rows, scoped known outcomes, expected unknown outcomes and preservation of source bytes. No-durable-ACK before documented barrier; acknowledged commit or abort survives on the admitted provider or blocks readiness if independent evidence proves it missing. A surviving verified commit without client ACK is valid; a partially published catalog/row pair is not. Log/report that the trace is incomplete if the test harness cannot observe a relevant ordering point.
4. Repeat on approved synthetic test hardware after provider qualification, recording OS/filesystem/device/build and failure mode. A process kill alone does not qualify power-loss behavior. Cite [SQLite’s crash and I/O testing practices](https://www.sqlite.org/testing.html) as precedent for independent model I/O faults and for separating simulated coverage from platform assumptions. Conformance runs use [Safe Rust gate](52-safe-rust-and-contract-governance.md); dependencies and tests do not get an unsafe exception.
5. Record separate outcomes for document validation, model execution, actual G1/G2 runtime implementation, physical durability, restore verification and public release approval. A passing mode-2 golden vector does not qualify the host. Do not assert RPO/RTO or platform compatibility without separately measured evidence under the named fault/workload profile.

## Explicit boundaries

Synthetic backup/restore in this revision verifies a full D1C checkpoint and its approved covered continuation to a named verified frontier. It does not implement general PITR, historical catalogs, migration between modes or simultaneous writable restore and source. Restored inspection keeps original IDs for evidence. If authorized promotion preserves the original StoreID/receipt scope, require independently enforced exclusion of the original writer/domain and a fresh WriterID before admitting writes; if that proof is unavailable, remain read-only. A new logical StoreID is a separate explicit import/mapping design, never a mode toggle or reuse of prior keys. Real operations stay behind [open provider/release gates](61-release-readiness-and-open-provider-gates.md).

## R061 direct companion map

In addition to the ticket links above, these exact planned sources now have scoped decisive and failure rules. This is design evidence only.

- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md)
- [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md)
- [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md)
- [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md)
- [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md)
- [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md)
- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md)
- [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md)
- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md)
- [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md)
- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md)
- [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L34: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L28: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L34: literal candidate | Review context |
| Dependencies | L13: literal candidate | Review context |
| Data model | L26: literal candidate | Review context |
| Interfaces | L26: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L13: literal candidate | Review context |
| Concurrency | L34: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L28: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L29: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L26: literal candidate | Review context |
| Observability | L26: literal candidate | Review context |
| Testing | L26: literal candidate | Review context |
| Acceptance criteria | L26: literal candidate | Review context |
| Traceability | L28: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Before C01–Cxx runtime gating, require an exact approved D1C build-selection dossier: source/companion identity, package graph and target/unit kinds, cfg/features, lock/toolchain, provider scope and explicit excluded roles. Keep prior fixture conditions and D1 mode 1 decoding unchanged. Do not infer D5 from a D4 design reconciliation.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md).

**REQ-E6B44495D046C83EEC9A-R159-01.** MUST mark each C gate against the exact D1C cell and distinguish absent graph from a failed test.

**TEST-E6B44495D046C83EEC9A-R159-01 (NotRun; verifies REQ-E6B44495D046C83EEC9A-R159-01).** Proposed NotRun: replay valid codec evidence with a different target or omitted crash target; gate remains Blocked/NotRun, not Pass.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

### ID1 design and implementation evidence separation
The mode3 strong-nonreuse candidate uses the exact Rev160 planned module branch list and corrected Rev161 package/toolchain design basis. All previously required independent golden, reserve/terminal outcome, original-scope retry, checkpoint/recovery/fence and resource tests remain mandatory. A static dependency-archive inspection and exact selected internal DAG do not qualify actual compilation, hosted CI, current medium, file/namespace barrier, or real power cut. A missing actual implementation or qualification keeps the profile unavailable, not a new design decision by itself. Existing mode1 and mode2 test data and format bytes stay separate; no positive archive/promotion, protected, partial-frame repair or distributed capabilities.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [67-g2-durable-golden-vectors.md](67-g2-durable-golden-vectors.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md) · [checksum.contract.md](../../crates/samueldb-encoding/src/checksum.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Mode3 archive-id1 requires separately named exact selected graph and phase-specific archive/inspection acceptance, after D1C-ID1 owner evidence. No ordinary writer Ready from archive inspection; no mode2 byte change or promotion. Keep source cut pins and actual publication/custody proof separate from read-only target verified cut.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](crates/backup.md) · [416-r085-first-implementation-handoff.md](416-r085-first-implementation-handoff.md).

**REQ-E6B44495D046C83EEC9A-R162-01.** MUST require independent archive graph and exact expected allocation/cut evidence before qualifying read-only inspection.

**TEST-E6B44495D046C83EEC9A-R162-01 (NotRun; verifies REQ-E6B44495D046C83EEC9A-R162-01).** Proposed NotRun: matching rows and successful archive framing but expected allocation evidence missing; withhold exact read-only result and all Ready claims.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
