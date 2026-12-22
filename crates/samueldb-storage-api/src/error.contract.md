---
document_id: "SDB-DOC-D9499F426BBCBB024A25"
title: "Rust contract: crates/samueldb-storage-api/src/error.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/error.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/error.contract.md"
implementation_path: "crates/samueldb-storage-api/src/error.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D9499F426BBCBB024A25-813FFB0E44","REQ-D9499F426BBCBB024A25-6D2BA34116","REQ-D9499F426BBCBB024A25-R150-01","REQ-D9499F426BBCBB024A25-R150-02","REQ-D9499F426BBCBB024A25-R158-01","REQ-D9499F426BBCBB024A25-R160-01","REQ-D9499F426BBCBB024A25-R163-01"]
test_ids: ["TEST-D9499F426BBCBB024A25-A2E94225D0","TEST-D9499F426BBCBB024A25-E3641F06A0","TEST-D9499F426BBCBB024A25-765BC025D7","TEST-D9499F426BBCBB024A25-R150-01","TEST-D9499F426BBCBB024A25-R150-02","TEST-D9499F426BBCBB024A25-R158-01","TEST-D9499F426BBCBB024A25-R160-01","TEST-D9499F426BBCBB024A25-R163-01"]
referenced_requirement_ids: ["F03","F09","F49","F79"]
prior_document_sha256: "d46c751de97d6f35c8402e8351e1c82b65c67a7ee68a2edba119ab32f1a212a1"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5361e01dc5ab62613c95e4e4bb2b98b5081780372cdf38d0888d2b24050a90ca"
paired_requirement_tests: [{"requirement":"REQ-D9499F426BBCBB024A25-R150-01","test":"TEST-D9499F426BBCBB024A25-R150-01","status":"NotRun"},{"requirement":"REQ-D9499F426BBCBB024A25-R150-02","test":"TEST-D9499F426BBCBB024A25-R150-02","status":"NotRun"},{"requirement":"REQ-D9499F426BBCBB024A25-R158-01","test":"TEST-D9499F426BBCBB024A25-R158-01","status":"NotRun"},{"requirement":"REQ-D9499F426BBCBB024A25-R160-01","test":"TEST-D9499F426BBCBB024A25-R160-01","status":"NotRun"},{"requirement":"REQ-D9499F426BBCBB024A25-R163-01","test":"TEST-D9499F426BBCBB024A25-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/error.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/error.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Phase, cause, scope and known decision → safe structured error/outcome code

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve known abort vs commit vs unknown, category and advice; redact untrusted payload

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Do not map unsupported/denied/unknown to success

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Transport loss after decision carries Resolve advice not safe fresh replay
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Distinguish proved pre-effect refusal from uncertain write or barrier. ENOSPC before first write differs from ENOSPC after unknown terminal prefix; retain scoped evidence and do not claim definite abort.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Error projection accepts known phase and exact effect evidence; first distinguish no attempted external effect, definite result, and unresolved result, then map available typed code and safe resolver instructions without exposing object bytes. Preserve original scoped identity for uncertainty and release only private drained work. Fixture a denial before writer qualification is a refusal; a lost barrier after append is not downgraded to the same refusal or a safe fresh retry.

## Paired interface R092 · P01

[Integration rule P01](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p01) · [Counterpart](../../../crates/samueldb-wal/src/log.contract.md).

P01 producer of storage-phase classification to wal/src/log through the existing caller diagnostic path, not a new dependency or side effect. Match exact operation scope and effect boundary first, then expose only a safe reason and original correlation scope to diagnostics; never expose record bytes. Retain the owner Resolve identity if append/barrier may have landed. Fixture identical provider error code before any append versus after an uncertain append yields different certainty classifications even when both diagnostics redact payload.

## Implementation acceptance R095-STORAGE-04

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NO-EFFECT-VERSUS-UNKNOWN: inject identical provider error code at admission before opening a mutable destination and later after an effect possibly executed. In first case prove refusal and actor may retry only under its applicable policy; in second preserve exact operation scope and owner Resolve, without defaulting to Abort. Bounded diagnostic failure may suppress detail, never change the uncertainty class or return its ownership credit.

## End-to-end schedule R098-S08-2

[Implementation schedule S08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s08) · [Step 1](../../../crates/samueldb-storage-native/src/io.contract.md#end-to-end-schedule-r098-s08-1) · [Step 3](../../../crates/samueldb-recovery/src/undo.contract.md#end-to-end-schedule-r098-s08-3). Documentary acceptance only; not executed.

S08 classification, phase 2: with exact original operation and k/N evidence after effectful handoff, classify unresolved rather than definite pre-effect refusal. Control failure before opening/staging returns pre-effect refusal. Carry Resolver scope without leaking raw rows or path; diagnostics backpressure does not alter either status. Release private diagnostic budget but preserve exact effect and owner evidence while outcome unknown.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: for named staged provider operation replay same error code in pre-effect and post-handoff phases with independently scripted provider effect trace. Capture safe status, original scope/Resolve identity and transport diagnostic outcome. Mapping uncertain write to definite abort or presumed no-effect retry blocks signoff; the pre-effect case cannot claim a possible owner effect unsupported by trace. Close only associated observation resources.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: take explicit phase and known scope/decision evidence from calling provider plus shared bounded error vocabulary, then classify no-effect refusal, known result or uncertain effect before projecting redacted diagnostics. Return exact resolution identity only as already authorized by its owner. Do not invent a terminal state from OS error text or normalize uncertainty to retry; error mapping owns no repair or provider fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: confirmed pre-effect refusal can carry owner-governed retry advice, while possible provider effect carries original scoped resolution identity and no definite abort. Identical provider error code may map differently according to phase proof. Redaction or unavailable diagnostic capacity changes presentation only; clearing private logs/buffers does not free outstanding owner leases, and new key cannot resolve old effects.

## Master clause reconciliation R119 M39-023

[Pinned master clause M39-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2492-L2492) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-023). Reviewed-partial; design only, runtime NotRun.

Record error classification and resource disposition as separate proof facts at provider handoff. A typed refusal before effects can allow cleanup when actual owned work drains, but a diagnostic error does not prove all operations released or no write attempted. Include original owner resolution scope where effects are ambiguous, and report still-held charges against that scope rather than converting backpressure to logical absence or crediting an unconfirmed deletion.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: for G1-V/D1C provider phase outward outcome must retain no-effect refusal versus original possibly effected identity, including D1C durability still unproved. Missing exact effect evidence blocks definite ACK/abort and any automatic retry, whether diagnostics work or not. Requalify through responsible owner on same operation/scope, not through a lower-level exception or provider switch.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: shared error/core scope may describe provider phase and owner-given effect classification; avoid platform/code-specific interpretation, concrete provider imports or transaction-owner status generation. An ambiguous write remains an original resolution case, not translated to abort because OS/text or caller timeout matches known failure. Redact diagnostic payload and return only owner-supplied proof.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PHASE-CODE-SEPARATION, NotRun: inject same low-level failure before scope/append admission and after possibly accepted qualified write. Independent effect trace expects known pre-effect refusal in first case and original scoped uncertainty in second. Reviewer checks no retry/abort/durable ACK suggestion from collapsed provider error and no raw row/path leakage; diagnostic omission cannot change classified outcome.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/error.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-storage-api/src/error.rs | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D9499F426BBCBB024A25-813FFB0E44 | 12 | requirement_group |
| REQ-D9499F426BBCBB024A25-6D2BA34116 | 17 | requirement_group |
| TEST-D9499F426BBCBB024A25-A2E94225D0 | 22 | evidence_group |
| TEST-D9499F426BBCBB024A25-E3641F06A0 | 55 | evidence_group |
| TEST-D9499F426BBCBB024A25-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Storage-specific typed failure adapter consumes known phase, scope and exact provider effect classification supplied by owner. It projects through existing shared error vocabulary, preserving original scoped operation identity, safe detail and unresolved disposition; cannot determine that a transaction committed or aborted.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [error.contract.md](../../samueldb-error/src/error.contract.md) · [result.contract.md](../../samueldb-error/src/result.contract.md) · [transaction.contract.md](transaction.contract.md) · [engine.contract.md](engine.contract.md).

### Normative behaviour and paired verification

**REQ-D9499F426BBCBB024A25-R150-01.** MUST classify known pre-effect rejection, independently proved physical result and unresolved possible submission separately. A denial before a writer is acquired is not equivalent to a lost response after an attempted terminal append; absence of returned bytes or an OS error string alone cannot show no effect. Preserve current phase and disposition.

**TEST-D9499F426BBCBB024A25-R150-01 (NotRun; verifies REQ-D9499F426BBCBB024A25-R150-01).** Fixture A: reject mismatched fence before mutation, verify zero submitted calls and refusal. Fixture B: under separately admitted D1C, submit terminal append then lose response before verified barrier; require unresolved original attempt/owner resolution and not known-abort, retry-as-new or committed. Existing owner decision remains unchanged if later presentation fails.

**REQ-D9499F426BBCBB024A25-R150-02.** MUST sanitize fields prior to rendering and distinguish exact unknown physical evidence from typed error cause. Propagate known short read, unsupported capability or corrupted member under the named profile with safe structured context; never expose protected path/payload, retry with fresh identity or fabricate a successful result from same apparent symptom.

**TEST-D9499F426BBCBB024A25-R150-02 (NotRun; verifies REQ-D9499F426BBCBB024A25-R150-02).** For same protected missing/barrier-error public phase and approved audience emit identical permitted detail for two different private root paths and payload contents. A qualified exact 7/8 read failure remains non-complete; a valid over-budget read remains resource refusal rather than invalidity. Confirm no follow-up mutation from projection.

### Applicability and open decisions

G1-V has no historical resolve, WAL evidence or durability. Volatile publication known to owner remains volatile result across formatting/cancellation; native unknown terminal outcome remains separate only where qualified. Shared error owns stable code shape; no new code numbers or wire mappings.

**Open before D4:** Owner-provided physical phase/disposition tuple, safe field allowlist and profile-specific mapping to shared code/advice need implementation and negative-case review.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

The G1-V physical boundary returns the existing G1vError only. Use Denied for unrecognized/foreign/closed-incarnation authority (no provider metadata inspection), Unsupported for actual unsupported required capability on authorized scope, Unavailable for invalid clock, poisoned/internal ownership uncertainty or unavailable evidence, Cancelled/Deadline/Expired per authorized current checkpoint, ResourceExhausted for checked capacity/representability, InvalidValue for proved malformed caller extent, Busy for live exclusive-writer contention, StaleCursor for previously valid same-scope cursor stale after qualified successful overlay change, Serialization for proved same-scope expected-root mismatch, Corrupt for malformed or inconsistent owner-sealed internal membership. The generic storage aliases and durable UnknownOutcome/Resolve in earlier sections are not exported first-profile errors. The shared owner code precedence controls all joint conditions. Native error payload is bounded and redacted, no durable wire/numeric representation. Known installed volatile evidence after switch transports existing transaction result even if unrelated cleanup or presentation fails; retain unresolved cleanup ownership separately.

Controlling design references: [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [transaction.contract.md](transaction.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-D9499F426BBCBB024A25-R158-01.** Physical G1-V error projection MUST use native owner variants and MUST NOT expose generic aliases or historical durable resolution.

**TEST-D9499F426BBCBB024A25-R158-01 (NotRun; verifies REQ-D9499F426BBCBB024A25-R158-01).** NotRun: combine foreign handle and bad range -> Denied with zero data probe; eligible unsupported durable mode -> Unsupported; proved invalid member offset -> InvalidValue; valid extent but insufficient output grant -> ResourceExhausted; current expected root mismatch -> Serialization; installed switch plus cleanup failure returns known volatile result, no UnknownOutcome.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-D9499F426BBCBB024A25-R160-01.** A possibly submitted reservation without complete exact authority proof MUST preserve original scope as unknown and MUST NOT project NotAdmitted or an executable retry.

**TEST-D9499F426BBCBB024A25-R160-01 (NotRun; verifies REQ-D9499F426BBCBB024A25-R160-01).** NotRun: Inject timeout before any call and after possible append in separate fixtures; first has known absence, second remains unknown with no substitute operation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

In archive-id1, an ambiguous file/directory barrier or rename observation preserves original destination staging/attempt and cleanup responsibility; do not issue Published from readback or infer a source transaction outcome. Missing expected external cut/invalid archive/denied scope remain separate typed backup-owner results; private later-suffix validation error is projected as a scoped qualification failure, never its record identity or receipt. Storage returns physical facts only, no target-ready or terminal business result.

Controlling design references: [engine.contract.md](engine.contract.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [diagnostic.contract.md](../../samueldb-error/src/diagnostic.contract.md).

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Internally distinguish unsupported profile, unavailable current authority, absent/incomplete authenticated required allocation range, scope mismatch, unknown durable terminal and resource refusal. Outward response follows existing nondisclosure policy, not a more informative diagnostic for unauthorized inputs. Redact identifiers/extent details where unauthorized. Missing proof is never an abort, absent allocation or clean genesis; preserve externally authorized exact original unresolved scope and owner obligation.

Controlling design references: [engine.contract.md](engine.contract.md) · [transaction.contract.md](transaction.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-D9499F426BBCBB024A25-R163-01.** MUST distinguish missing authenticated coverage and unknown terminal internally without leaking protected metadata or fabricating absence.

**TEST-D9499F426BBCBB024A25-R163-01 (NotRun; verifies REQ-D9499F426BBCBB024A25-R163-01).** Proposed NotRun: same logical count with missing allocation proof vs authorized unknown terminal enters two internal categories; unauthorized read yields nondisclosing refusal and neither returns success/absence.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
