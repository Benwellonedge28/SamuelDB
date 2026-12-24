---
document_id: "SDB-DOC-291C3EED00B8C19B7BF8"
title: "Rust contract: crates/samueldb-query/src/execution/spill.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/spill.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/spill.contract.md"
implementation_path: "crates/samueldb-query/src/execution/spill.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-291C3EED00B8C19B7BF8-813FFB0E44","REQ-291C3EED00B8C19B7BF8-6D2BA34116","REQ-291C3EED00B8C19B7BF8-R153-01","REQ-291C3EED00B8C19B7BF8-R153-02","REQ-291C3EED00B8C19B7BF8-R193-01","REQ-291C3EED00B8C19B7BF8-R197-01","REQ-291C3EED00B8C19B7BF8-R198-01"]
test_ids: ["TEST-291C3EED00B8C19B7BF8-A2E94225D0","TEST-291C3EED00B8C19B7BF8-1865E8E7DD","TEST-291C3EED00B8C19B7BF8-D7459C4D65","TEST-291C3EED00B8C19B7BF8-R153-01","TEST-291C3EED00B8C19B7BF8-R153-02","TEST-291C3EED00B8C19B7BF8-R193-01","TEST-291C3EED00B8C19B7BF8-R197-01","TEST-291C3EED00B8C19B7BF8-R198-01"]
referenced_requirement_ids: ["F02","F17","F79"]
prior_document_sha256: "9b24869baa353f59f56ade669fd303acc1ac6d7a2b25a807b6f29205e30397e6"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9de2fa000859132eec226a93f9ec058c1ee890273b72c59f5aa0af26ffd9f037"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-291C3EED00B8C19B7BF8-813FFB0E44","REQ-291C3EED00B8C19B7BF8-6D2BA34116"],"dependency":["TEST-291C3EED00B8C19B7BF8-D7459C4D65"],"verification":["TEST-291C3EED00B8C19B7BF8-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-291C3EED00B8C19B7BF8-R153-01","test":"TEST-291C3EED00B8C19B7BF8-R153-01","status":"NotRun"},{"requirement":"REQ-291C3EED00B8C19B7BF8-R153-02","test":"TEST-291C3EED00B8C19B7BF8-R153-02","status":"NotRun"},{"requirement":"REQ-291C3EED00B8C19B7BF8-R193-01","test":"TEST-291C3EED00B8C19B7BF8-R193-01","status":"NotRun"},{"requirement":"REQ-291C3EED00B8C19B7BF8-R197-01","test":"TEST-291C3EED00B8C19B7BF8-R197-01","status":"NotRun"},{"requirement":"REQ-291C3EED00B8C19B7BF8-R198-01","test":"TEST-291C3EED00B8C19B7BF8-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Approved protected spill medium, run format, cleanup/recovery qualification"}
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun."}
approved_design_scopes: ["QUERY-SPILL0-volatile-run-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/execution/spill.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/spill.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../../docs/implementation/features/F02.md), [F17](../../../../docs/implementation/features/F17.md), [F79](../../../../docs/implementation/features/F79.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped reservation, protected temporary media and ordered typed runs → temporary SpillHandle and success/failure disposition.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Confirm medium and encryption policy before writing, account all spill bytes and clean up after completion, cancellation and qualified recovery.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Disk full or missing key/permission fails without writing protected data elsewhere or marking an unfinished operation complete.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupt a protected sort mid-spill, reopen and verify staged runs are confined and reclaimable with no exported partial final result.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## SPILL-SORT1 lease, run seal and observation (R064 candidate)

A private SpillRunLease binds engine boot, tenant, query/attempt, operator/part/run/pass ordinal, exact snapshot and comparator/schema, policy/custody generation and qualified provider/root identity. Register owned cleanup intent before provider-generated exclusive scratch creation. Charge peak framed physical bytes, outstanding reads, merge overlap, and separately reserved complete result. A stage is not eligible until its immutable sealed evidence covers ordered frames, count, byte length, exact content digest and same attempt/child-run lineage; verify all evidence and current lease before use. Duplicate predecessor, unrelated equal byte content, stale owner or incomplete object refuses. Replacement pass cannot retire predecessors before its own fully verified seal.

First profile ordinary completion buffers the entire requested output and rechecks scope at one release boundary. Short write, NoSpace, unqualified protection or late revocation returns no ordinary rows, cursor or success marker. Do not replay from a different source or boot. Cancel siblings cooperatively, quarantine ambiguous scratch, and retain charge until real disposal proof. An independently eligible memory-only retry may be selected before exposure under a fresh attempt with same still-qualified snapshot and full budget; no implicit weaker destination. Incremental output is separately qualified.

## JPAR1 exact parallel equijoin (R065)

Extend scratch identities with join side, partition, ordered page ordinal, and attempt. Page seal also binds frozen partitioning descriptor, typed key representation and first/last occurrence. Use immutable pages with authenticated full-member reads before closure, not only name/digest metadata. Iterate right pages under existing custody with bounded readers. Missing empty member, stale page identity, corrupt suffix or revoked provider access means no ordinary success. No across-restart adoption.

## Exact observations and bounded native execution (R082)

Keep spill runs private to the exact operation generation and authorized temporary-media scope; validate sealed order, coverage, comparator edition and run lineage before merging. An interruption before completed ordered output gives no success; reclamation waits for the reader/worker lease, and refunds only released resources. Fixture: mixing a valid sorted run from another generation or comparing each run under a different comparator refuses instead of reporting merged EOF.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ProtectedTempLease, RunOwner and SealedInputRefs; output independently verified sealed replacement run. Reserve peak bytes, exclusively create scratch under recorded cleanup intent, walk authenticated ordered input, then verify digest, frame cover and lineage before replacing dependency ownership. Failure closes readers and quarantines ambiguous objects without early refund. Fixture: correct second-pass seal retains reference to expected predecessor; byte-equal run copied from another attempt is denied.

## Paired interface R091 · J08

[Integration rule J08](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j08) · [Counterpart](../../../../crates/samueldb-query/src/execution/sort.contract.md).

J08 producer for execution/sort. Emit verified private run only after exact attempt/snapshot/comparator lineage, reservation and full immutable run seal are verified. Transfer temporary read lease with scope and owned cleanup identity, not path authority. Fixture: replacement pass reading valid expected predecessor can seal; same content copied under another attempt refuses.

## Implementation acceptance R095-QUERY-14

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B14 same bytes wrong attempt. In optional protected spill fixture merge sealed predecessor of attempt A after checking protection, full digest and owner. Reuse byte-identical spill from attempt B with same run ordinal and no valid transfer; refuse prior to merge/release, and do not reclaim B's live lease. Emit exact owner/pass/disposal evidence and preserve charges for ambiguous provider cleanup.

## End-to-end schedule R098-Q03-1

[Implementation schedule Q03](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q03) · [Step 2](../../../../crates/samueldb-query/src/execution/sort.contract.md#end-to-end-schedule-r098-q03-2) · [Step 3](../../../../crates/samueldb-query/src/cancellation.contract.md#end-to-end-schedule-r098-q03-3). Documentary acceptance only; not executed.

Q03/1 sort custody. Optional protected PAR-LOCAL-MERGE1 attempts A1, keys (1,a),(1,b),(2,c), private same-cut runs R0 and R1. Before sealing authenticate provider, owner attempt, extent, order, comparator and exact cover; retain actual held-byte grant. Control copy byte-identical R1 from A0: reject lease and quarantine/dispose only scoped owned resources, not A0's live storage.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Use isolated synthetic protected scratch and record owned bytes, verified attempt/pass lineage, predecessor pin positions, cancellation generation and physical-release proof for each run. Independently replay the run graph and lease counts while varying write/close order. Reusing a byte-equal run under another attempt, retiring predecessor before verified seal or refunding before actual disposal invalidates signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use existing scoped resource and qualified provider interfaces injected into query; query must not link a protection backend or gain filesystem authority by default. Admit exact custody/lease and peak-byte reservations before creating private run, verify lineage and seal before use, and retire through physical owner after quiescence. Unsupported media or uncertain cleanup refuses safe candidate reuse; no unprotected scratch fallback or early charge refund.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If a sealed run matches attempt, custody and verified capability, merge owner may consume it under retained read lease; cleanup waits until the exact last owner returns. If byte-identical run belongs to obsolete attempt or owner disposition is uncertain, refuse merge and quarantine only ambiguous scoped scratch, do not import foreign object or instantly refund. Alternate memory execution requires independently admitted original-cut attempt before exposure.

## Master clause reconciliation R119 M17-008

[Pinned master clause M17-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L915-L915) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m17-008). Reviewed-partial; design only, runtime NotRun.

Publish only approved scratch-usage observations distinguishing reserved, actual written, retained reader ownership and verified reclaim. Replacement run can seal while prior run remains required, so its old bytes remain charged. Do not report predicted lower steady-state bytes as current free storage or expose private temp-path labels through telemetry.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later protected optional parallel query spill, never first G1-V process-memory baseline. Release gate requires exact safe provider/custody qualification, full owner/run lineage and completion/physical disposal counters including interruption. No default filesystem allocation or unprotected temp fallback; use independently qualified memory plan within grant or refuse, and LV7 retained memory accounting remains separate.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use approved resource contracts and scoped provider ports passed by owning execution boundary, not direct filesystem/key-management/backend implementation dependencies. Query holds private run leases and verifies comparator/evidence; actual custodian owns disposal, with grant release after observed cleanup. If protected capability unavailable, refuse spill or choose independent eligible memory-only attempt, never borrow unrestricted path authority.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

In protected PAR-LOCAL-MERGE1 fixture hold same-cut runs R0,R1 for attempt A1 and present byte-identical R1 from A0 as control. Independent run ownership graph rejects A0 reuse despite equal digest; positive matches exact run roles and complete cover. Retain temporary custody authorization, peak live bytes/pinned predecessor passes and actual disposal/quarantine record, distinguishing private staging from release.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L33: JPAR1 exact parallel equijoin (R065) | Review section |
| Scalability | L31: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-291C3EED00B8C19B7BF8-813FFB0E44 | 12 | requirement_group |
| REQ-291C3EED00B8C19B7BF8-6D2BA34116 | 17 | requirement_group |
| TEST-291C3EED00B8C19B7BF8-A2E94225D0 | 22 | evidence_group |
| TEST-291C3EED00B8C19B7BF8-1865E8E7DD | 65 | evidence_group |
| TEST-291C3EED00B8C19B7BF8-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input ProtectedTempLease, RunOwner and SealedInputRefs; output independently verified sealed replacement run. Reserve peak bytes, exclusively create scratch under recorded cleanup intent, walk authenticated ordered input, then verify digest, frame cover and lineage before replacing dependency ownership. Failure closes readers and quarantines ambiguous objects without early refund. Fixture: correct second-pass seal retains reference to expected predecessor; byte-equal run copied from another atte […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Confirm medium and encryption policy before writing, account all spill bytes and clean up after completion, cancellation and qualified recovery.; existing IDs REQ-291C3EED00B8C19B7BF8-813FFB0E44, REQ-291C3EED00B8C19B7BF8-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R126; L100: Use approved resource contracts and scoped provider ports passed by owning execution boundary, not direct filesystem/key-management/backend implementation dependencies. Query holds private run leases and verifies comparator/evidence; actual custodian owns disposal, with grant release after observed cleanup. If protected capability unavailable, refuse spill or choose independent eligible memory-only attempt, never borrow unrestricted path authority.; existing IDs TEST-291C3EED00B8C19B7BF8-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R112; L82: If a sealed run matches attempt, custody and verified capability, merge owner may consume it under retained read lease; cleanup waits until the exact last owner returns. If byte-identical run belongs to obsolete attempt or owner disposition is uncertain, refuse merge and quarantine only ambiguous scoped scratch, do not import foreign object or instantly refund. Alternate memory execution requires independently admitted original-cut attempt before exposure. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: In protected PAR-LOCAL-MERGE1 fixture hold same-cut runs R0,R1 for attempt A1 and present byte-identical R1 from A0 as control. Independent run ownership graph rejects A0 reuse despite equal digest; positive matches exact run roles and complete cover. Retain temporary custody authorization, peak live bytes/pinned predecessor passes and actual disposal/quarantine record, distinguishing private staging from release.; existing IDs TEST-291C3EED00B8C19B7BF8-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-291C3EED00B8C19B7BF8-813FFB0E44, REQ-291C3EED00B8C19B7BF8-6D2BA34116 and existing verification identifiers TEST-291C3EED00B8C19B7BF8-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved temporary medium, reservation and ordered typed runs → scoped temporary handle.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [sort.contract.md](sort.contract.md) · [aggregation.contract.md](aggregation.contract.md).

### Normative behaviour and paired acceptance

**REQ-291C3EED00B8C19B7BF8-R153-01.** MUST verify protection and account bytes before writes

**TEST-291C3EED00B8C19B7BF8-R153-01 (NotRun; verifies REQ-291C3EED00B8C19B7BF8-R153-01).** NotRun: Offer unprotected medium for protected rows; assert no writes or unapproved alternative storage.

**REQ-291C3EED00B8C19B7BF8-R153-02.** MUST clean up protected temporary resources after explicit failure or cancellation

**TEST-291C3EED00B8C19B7BF8-R153-02 (NotRun; verifies REQ-291C3EED00B8C19B7BF8-R153-02).** NotRun: Interrupt after one encrypted run then exhaust disk; verify typed failure, registered run cleanup and no global success.

### Applicability and remaining decisions

Temporary execution spill; not durable database storage/backup authority.

**Open before D4:** Crash cleanup and actual medium protection evidence remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Before any write reserve scoped temporary backing and verify protected media/policy. Run identity includes attempt/profile/order context; stale runs cannot resume a replacement request. Cleanup evidence is independent of result status. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [F02.md](../../../../docs/implementation/features/F02.md) · [F17.md](../../../../docs/implementation/features/F17.md) · [F79.md](../../../../docs/implementation/features/F79.md) · [RUST-CONTRACT-INDEX.md](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

**REQ-291C3EED00B8C19B7BF8-R193-01.** Before any write reserve scoped temporary backing and verify protected media/policy; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-291C3EED00B8C19B7BF8-R193-01 (NotRun; verifies REQ-291C3EED00B8C19B7BF8-R193-01).** Cancel one spill then start equivalent new request: old temporary run cannot be consumed; missing cleanup evidence remains held, no ordinary output.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Approved protected spill medium, run format, cleanup/recovery qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

QUERY-SPILL0-volatile-run-fixture: Own volatile private temporary run custody: reserve/write/typed validate/seal under unique attempt+run lineage, keep immutable read leases and charges until exact drain, merge bounded sorted run heads by exact key+ordinal, transfer complete independent output only after full coverage and scratch cleanup. No path, real protected spill or persistence. Retire after actual disposal, not predicted release.

This narrow positive role is a real deterministic private typed operation on an admitted complete synthetic fixture; not mocked EnginePort, actual network, history archive, live source, provider proof, policy grant, clock, receipt or publicly authorized database result. Fixture authority freezes expected identity/type/use context independently of arrived material. Hold original input immutable until complete semantic result or refusal; use original admitted Resource-owned grant, RetainedTicket and ChargedBuffer for exact logical backing, checked host conversions only after extent admission, measured fallible allocation, prepay output/copy/scratch and exact comparison/numeric limb work. No implicit fallback, partial success, provider activation, I/O or secret disclosure. Candidate/result remains fixture-owned and local. Actual implementation, selected build graph and runtime NotRun; live authority independently held.

Controlling exact interface and algorithm is the governing profile above; existing broader runtime gates unchanged.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md) · [accounting.contract.md](../../../samueldb-resource/src/accounting.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-291C3EED00B8C19B7BF8-R197-01.** This execution/spill MUST produce the exact complete private typed operation result only after independent expected context/input coverage and ownership check.

**TEST-291C3EED00B8C19B7BF8-R197-01 (NotRun; verifies REQ-291C3EED00B8C19B7BF8-R197-01).** W2 seals 3 distinct immutable charged runs for 5 rows; stable merged ordinal [1,3,2,0,4]. Record reserve/seal/borrow/drain/dispose counts; reject duplicate interval, equal-content other attempt and incomplete seal. Cancellation while merging holds tickets until disposal, never returns partial order. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion crates/samueldb-query/src/execution/spill.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): QUERY-SPILL0-volatile-run-fixture. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-291C3EED00B8C19B7BF8-R198-01.** Preserve exact approved role crates/samueldb-query/src/execution/spill.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-291C3EED00B8C19B7BF8-R198-01 (NotRun; verifies REQ-291C3EED00B8C19B7BF8-R198-01).** RV198-APPROVAL: compare exact crates/samueldb-query/src/execution/spill.contract.md membership and scope QUERY-SPILL0-volatile-run-fixture with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-291C3EED00B8C19B7BF8-R236-01.** Explicit bounded work window, separately charged sealed volatile runs, exact interval/ordinal proof, stable key+ordinal merge, complete result and actual drained/disposed counts; not real spill. Existing actual provider, authorization and release scopes held independently.

**TEST-291C3EED00B8C19B7BF8-R236-01 (NotRun in design; verifies REQ-291C3EED00B8C19B7BF8-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
