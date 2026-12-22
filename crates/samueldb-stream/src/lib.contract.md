---
document_id: "SDB-DOC-5487496C662FAE375A35"
title: "Rust contract: crates/samueldb-stream/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-stream/src/lib.contract.md"
implementation_path: "crates/samueldb-stream/src/lib.rs"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5487496C662FAE375A35-813FFB0E44","REQ-5487496C662FAE375A35-6D2BA34116","REQ-5487496C662FAE375A35-R154-01","REQ-5487496C662FAE375A35-R154-02"]
test_ids: ["TEST-5487496C662FAE375A35-A2E94225D0","TEST-5487496C662FAE375A35-55116AEEF9","TEST-5487496C662FAE375A35-83E15902D6","TEST-5487496C662FAE375A35-R154-01","TEST-5487496C662FAE375A35-R154-02"]
referenced_requirement_ids: ["F24","F34","F40"]
prior_document_sha256: "0b3b779ac2031d690f2c70fbb20fc341ba15aef83373dfb8950a4f5ba3671c39"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "851d59a570c666af1e19114f4e111edb7ba9a0549eac537cc5482e2e7bc159b0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5487496C662FAE375A35-813FFB0E44","REQ-5487496C662FAE375A35-6D2BA34116"],"dependency":["TEST-5487496C662FAE375A35-83E15902D6"],"verification":["TEST-5487496C662FAE375A35-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-5487496C662FAE375A35-R154-01","test":"TEST-5487496C662FAE375A35-R154-01","status":"NotRun"},{"requirement":"REQ-5487496C662FAE375A35-R154-02","test":"TEST-5487496C662FAE375A35-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-stream/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-stream/src/lib.rs` · **Owner:** [stream authority](../../../docs/implementation/crates/stream.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F34](../../../docs/implementation/features/F34.md), [F40](../../../docs/implementation/features/F40.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the stream boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for stream; bind declared sibling modules (checkpoint, delivery, publisher, stream, subscriber), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact ownership through movement and replication (R081)

Keep local cursor and durable delivery claims distinct in the façade. An ungranted or unsupported resume cannot be silently recast as a fresh subscription. Verify successful schema discovery alone grants neither original-history replay nor terminal acknowledgment.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenStreamSurface accepts one declared delivery/resume mode and submits only scoped requests to qualified owners. Keep ordinary payload delivery, authorized end-of-stream and durable ACK proof as distinct outcomes. Fixture same cursor bit pattern from another stream is not permitted resume, and disabled checkpoint capability cannot be emulated with a volatile local number. Import contains no ambient provider startup.

## Paired interface R093 · P06

[Integration rule P06](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p06) · [Counterpart](../../../crates/samueldb-stream/src/delivery.contract.md).

P06 consumer boundary for stream/src/delivery: expose StreamId, CreditGrant, StreamBatch and TerminalStatus only at their owned evidence phases. A replenished transport credit proves capacity, not receipt/application; require exact admitted batch identity and scoped delivery evidence to change confirmed disposition. Drain transport queues on refused or revoked session. Fixture consuming then replenishing credit permits another offer but does not acknowledge the prior application effects.

## Implementation acceptance R097-STORAGE-27

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate TERMINAL-STATUS-PHASE: publish StreamBatch and successful socket send under a known stream grant, then fail consumer receipt acknowledgement. Public result can state transport result but cannot certify durable consumer completion. Appropriate same-session owned queue resources drain independently; resume evidence remains protected to qualified cutoff. With current distinct application proof, exact qualified completion may be reported.

## End-to-end schedule R102-T06-1

[Implementation schedule T06](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t06) · [Step 2](../../../crates/samueldb-stream/src/stream.contract.md#end-to-end-schedule-r102-t06-2) · [Step 3](../../../crates/samueldb-sync/src/lib.contract.md#end-to-end-schedule-r102-t06-3). Documentary acceptance only; not executed.

T06 · Step 1 of 3. Qualify a bounded stream façade under its own named profile with principal/tenant and projection. Distinguish a data-change transport session from an OFF1 uploaded-action session. A token from the other interface is not portable, and unsupported surfaces open no subscription or worker.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-T06 compare independent registries for scoped stream delivery and OFF1 upload; use a valid delivery credential at the wrong interface in negative control. Inspect actual session creation, worker issuance and disclosed fields. No active session, sender task or cross-profile grant may be opened by borrowing a token signed for another purpose.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire a named stream profile facade only after qualified authenticated definitions, resource scope and appropriate source/delivery interfaces exist. Map external intents to the stream owner without inventing authorization or bridging to offline sync from token resemblance. Unsupported mode or lookup scope must not open a reader, subscription producer or transport listener.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

The scoped stream facade may admit only its own authenticated qualified session and exact projection. A token or progress claim from the offline-sync interface cannot open a reader, issue credits or settle pending actions. Dispose only work allocated by the refused attempt; reuse requires proper interface qualification and exact fresh binding.

## Master clause reconciliation R120 M39-208

[Pinned master clause M39-208](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2731-L2731) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-208). Reviewed-partial; design only, runtime NotRun.

An optional streaming facade and offline synchronization must be separately qualified, even when both run on an edge node. Authenticated delivery progress can inform the stream owner only; it cannot settle offline group intent. Unsupported or mixed-purpose scope opens no implicit alternate route or request-owned worker.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

SNAPTAIL1, SDL STREAM1 and STREAM2 must be qualified only for their documented distinct surfaces. Scope-mismatched tokens, unsolicited cursor reopening or mode fallback block this facade. Keep refused session unopened until explicit current named capability and real delivery/retention controls prove admission; in-process G1-V enables none of them.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Expose independently selected scoped delivery routes through permitted protocol/core/resource/security/error dependencies only. Do not import CDC, sync or transaction owners to treat a transport ACK as reconciliation or commit. A stream request without current named profile and continuation proof refuses at the façade without reopening another session or substituting another delivery mode.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Register STREAM1 process-local and unregistered STREAM2 restart profile as separate fixtures. Offer an otherwise valid current live acknowledgement under STREAM1 and replay it after restart while only STREAM1 remains enabled. Only live scoped continuation may be admitted; no restart resume nor switch to SNAPTAIL1. Retain profile dispatch counts, attempt lease counts and independently marked cursor incarnation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5487496C662FAE375A35-813FFB0E44 | 12 | requirement_group |
| REQ-5487496C662FAE375A35-6D2BA34116 | 17 | requirement_group |
| TEST-5487496C662FAE375A35-A2E94225D0 | 22 | evidence_group |
| TEST-5487496C662FAE375A35-55116AEEF9 | 55 | evidence_group |
| TEST-5487496C662FAE375A35-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: OpenStreamSurface accepts one declared delivery/resume mode and submits only scoped requests to qualified owners. Keep ordinary payload delivery, authorized end-of-stream and durable ACK proof as distinct outcomes. Fixture same cursor bit pattern from another stream is not permitted resume, and disabled checkpoint capability cannot be emulated with a volatile local number. Import contains no ambient provider startup. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for stream; bind declared sibling modules (checkpoint, delivery, publisher, stream, subscriber), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-5487496C662FAE375A35-813FFB0E44, REQ-5487496C662FAE375A35-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Expose independently selected scoped delivery routes through permitted protocol/core/resource/security/error dependencies only. Do not import CDC, sync or transaction owners to treat a transport ACK as reconciliation or commit. A stream request without current named profile and continuation proof refuses at the façade without reopening another session or substituting another delivery mode.; existing IDs TEST-5487496C662FAE375A35-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: The scoped stream facade may admit only its own authenticated qualified session and exact projection. A token or progress claim from the offline-sync interface cannot open a reader, issue credits or settle pending actions. Dispose only work allocated by the refused attempt; reuse requires proper interface qualification and exact fresh binding. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Register STREAM1 process-local and unregistered STREAM2 restart profile as separate fixtures. Offer an otherwise valid current live acknowledgement under STREAM1 and replay it after restart while only STREAM1 remains enabled. Only live scoped continuation may be admitted; no restart resume nor switch to SNAPTAIL1. Retain profile dispatch counts, attempt lease counts and independently marked cursor incarnation.; existing IDs TEST-5487496C662FAE375A35-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5487496C662FAE375A35-813FFB0E44, REQ-5487496C662FAE375A35-6D2BA34116 and existing verification identifiers TEST-5487496C662FAE375A35-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inert stream facade exposing scoped session, credit grants, bounded delivery and terminal status.

Controlling and related design paths: [stream.md](../../../docs/implementation/crates/stream.md) · [subscriber.contract.md](subscriber.contract.md) · [publisher.contract.md](publisher.contract.md).

### Normative behaviour and paired acceptance

**REQ-5487496C662FAE375A35-R154-01.** Facade MUST expose no direct source commit or CDC cursor mutation as part of transport acknowledgement.

**TEST-5487496C662FAE375A35-R154-01 (NotRun; verifies REQ-5487496C662FAE375A35-R154-01).** NotRun: Compile consumer attempting to derive transaction receipt from StreamBatch ACK; no such exported authority.

**REQ-5487496C662FAE375A35-R154-02.** Facade MUST not open transport or create subscription while importing module or inspecting types.

**TEST-5487496C662FAE375A35-R154-02 (NotRun; verifies REQ-5487496C662FAE375A35-R154-02).** NotRun: Instrument provider opens, load public stream namespace only; no sockets, credits or source pins created.

### Applicability and remaining decisions

Stream owns transport presentation, not source history, CDC formats or subscription identity authority outside its role.

**Open before D4:** Rust visibility and inert startup build evidence remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
