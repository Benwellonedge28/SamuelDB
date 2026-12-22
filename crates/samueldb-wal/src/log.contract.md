---
document_id: "SDB-DOC-0554A058CD5CEBEF44BA"
title: "Rust contract: crates/samueldb-wal/src/log.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 165
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/log.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/log.contract.md"
implementation_path: "crates/samueldb-wal/src/log.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0554A058CD5CEBEF44BA-813FFB0E44","REQ-0554A058CD5CEBEF44BA-6D2BA34116","REQ-0554A058CD5CEBEF44BA-R151-01","REQ-0554A058CD5CEBEF44BA-R151-02","REQ-0554A058CD5CEBEF44BA-R159-01","REQ-0554A058CD5CEBEF44BA-R165-01"]
test_ids: ["TEST-0554A058CD5CEBEF44BA-A2E94225D0","TEST-0554A058CD5CEBEF44BA-BD8C88C062","TEST-0554A058CD5CEBEF44BA-765BC025D7","TEST-0554A058CD5CEBEF44BA-R151-01","TEST-0554A058CD5CEBEF44BA-R151-02","TEST-0554A058CD5CEBEF44BA-R159-01","TEST-0554A058CD5CEBEF44BA-R165-01"]
referenced_requirement_ids: ["F09","F11"]
prior_document_sha256: "c52781dd83888e058a0cb36f208b932c4128201560e1372c57906d81996f5ef4"
source_revision: "Rev145"
coverage_status: "R165 remaining owner-contract review; scoped readiness dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c64e2057f3e1cbd53a4934cb1900d539c61ce553311c775c6ec4f00de7c40ca7"
paired_requirement_tests: [{"requirement":"REQ-0554A058CD5CEBEF44BA-R151-01","test":"TEST-0554A058CD5CEBEF44BA-R151-01","status":"NotRun"},{"requirement":"REQ-0554A058CD5CEBEF44BA-R151-02","test":"TEST-0554A058CD5CEBEF44BA-R151-02","status":"NotRun"},{"requirement":"REQ-0554A058CD5CEBEF44BA-R159-01","test":"TEST-0554A058CD5CEBEF44BA-R159-01","status":"NotRun"},{"requirement":"REQ-0554A058CD5CEBEF44BA-R165-01","test":"TEST-0554A058CD5CEBEF44BA-R165-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-wal/src/log.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/log.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped runtime/case evidence → bounded redacted diagnostic/typed output

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Suppress unauthorized details; no fabricated success

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Malformed or sensitive fixture cannot appear in emitted diagnostic; cap cardinality
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Derive active append target from winning manifest and writer fence, not newest discovered name/time. Header-only replacement cannot create a fake seal edge; unadmitted successor stage stays inert.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

WAL diagnostic emission accepts scoped read/write phase, record role, terminal location reference and safe cause code; emit bounded redacted evidence only after effect classification without dumping logical payload. Drop temporary diagnostics on exhausted logging credit rather than altering durability or recovery verdict. Fixture rejected request containing a secret produces scope-safe error category without secret and without advancing any WAL frontier.

## Paired interface R092 · P01

[Integration rule P01](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p01) · [Counterpart](../../../crates/samueldb-storage-api/src/error.contract.md).

P01 consumer of storage-api/src/error phase facts via existing diagnostic presentation path: interpret the already-classified scoped outcome, apply redaction/credit before emission and keep missing log delivery separate from operation outcome. Dropped diagnostics release private work and cannot clear an owner-held resolution identity. Fixture a full diagnostic queue after possibly completed append leaves the terminal unresolved; no default Abort or retry instruction from failure to log.

## Implementation acceptance R096-STORAGE-26

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate OBSERVER-FAILURE-ISOLATION: lose diagnostic sink credit immediately after possibly accepted D1C terminal append. Compare against run with successful scoped log emission: both preserve exact same original unresolved terminal until independent proof, no newly emitted data, and no log-driven retry or ACK. Permit bounded redacted outcome observation only after classification; dropping diagnostics returns private observation charges without freeing WAL/authority pins.

## End-to-end schedule R100-S07-3

[Implementation schedule S07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s07) · [Step 1](../../../crates/samueldb-wal/src/lib.contract.md#end-to-end-schedule-r100-s07-1) · [Step 2](../../../crates/samueldb-wal/src/sequence.contract.md#end-to-end-schedule-r100-s07-2). Documentary acceptance only; not executed.

S07 diagnostic isolation, phase 3: observe owner’s confirmed or unresolved terminal classification then simulate redacted sink backpressure. Positive credit emits only safe phase and scoped diagnostic reference; zero credit neither changes classified outcome, frees unresolved proof nor schedules a replay. Compare effect trace with diagnostics entirely absent: same terminal and no newly asserted ACK or abort. Return temporary diagnostic capacity without touching WAL retention.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: synthetic D1C diagnostic target captures bounded redacted output and independent terminal/effect witness with sink available and sink-credit lost after possible terminal writes. Same safety classification and original operation Resolve in both, despite fewer diagnostics. Any trace-side disclosure, retry, implicit abort/ACK or proof-release event blocks design acceptance; diagnostic buffers alone may return after cancellation.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume classified bounded scoped WAL observations from writer/reader/barrier owners after exact effect phase is known, then emit redacted diagnostics through existing error/observability surface without adding independent protocol or audit authority. Diagnostic skip, no credit or sink failure cannot resolve uncertainty, authorize retry/abort or free protected WAL. Unknown or sensitive labels remain omitted or typed unavailable.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: bounded redacted log may report already classified outcome, while sink failure or truncation of diagnostic detail changes no effect status. Return diagnostic-only charges without releasing unresolved terminal evidence or source pins. Original operation owner alone resolves uncertainty; retries of reporting are not retries of the write, no fabricated abort/ACK, and no leak of raw payload in error paths.

## Master clause reconciliation R120 M14-060

[Pinned master clause M14-060](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L777-L777) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m14-060). Reviewed-partial; design only, runtime NotRun.

Diagnostic WAL output is not audit history or a substitute for immutable receipt/outcome evidence. A missing log message, redacted field or exhausted sink cannot prove an operation absent, and a redacted acknowledgement cannot be replayed as the original evidence. Record stable scoped observability separately under permission; audit-history retrieval must use its designated authorized evidence owner without inferring effects from diagnostic traces alone.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C diagnostic release may report bounded redacted already classified evidence only; separate observer credit from writer, barrier, physical terminal and logical outcome. Sink failure blocks diagnostic delivery, not existing storage operation, and never establishes abort/ACK or replay permission. Resume reporting through eligible scoped channels independently; leave original outcome resolution and required proof ownership untouched.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: use WAL's already classified scoped observations and approved core/error/resource facts for bounded outputs without direct observability, transaction or external audit owner dependency. Dropped diagnostic cannot reclassify terminal state, emit retry authority or retire original history. Unspecified/unapproved payload and trust fields remain redacted, not replay inputs or evidence of effect.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet DIAGNOSTICS-SINK-INDEPENDENCE, NotRun: run same synthetic scoped ambiguous terminal with logging credit present and then exhausted, keeping independent provider-write and owner-outcome oracle fixed. Outcome uncertainty and exact original resolve scope must match, with only diagnostic delivery differing. Reviewer confirms redaction, zero log-driven resubmission/abort/ACK and disposable diagnostic buffers released independently of WAL retention.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0554A058CD5CEBEF44BA-813FFB0E44 | 12 | requirement_group |
| REQ-0554A058CD5CEBEF44BA-6D2BA34116 | 17 | requirement_group |
| TEST-0554A058CD5CEBEF44BA-A2E94225D0 | 22 | evidence_group |
| TEST-0554A058CD5CEBEF44BA-BD8C88C062 | 55 | evidence_group |
| TEST-0554A058CD5CEBEF44BA-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Diagnostic boundary consumes already classified scoped read/write/barrier phase facts, safe typed causes, eligible terminal locator and finite diagnostic grant. Output: bounded redacted diagnostic or safe omission; no raw WAL payload or logical authority.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [flush.contract.md](flush.contract.md) · [writer.contract.md](writer.contract.md) · [diagnostic.contract.md](../../samueldb-error/src/diagnostic.contract.md) · [04-wal-and-local-commit.md](../../../docs/implementation/04-wal-and-local-commit.md).

### Normative behaviour and paired verification

**REQ-0554A058CD5CEBEF44BA-R151-01.** MUST project only authorized fields after effect classification; suppress payload, private request bytes, credential/tenant detail or unapproved labels before allocating output. An omitted cause remains unavailable, not fabricated success or abort.

**TEST-0554A058CD5CEBEF44BA-R151-01 (NotRun; verifies REQ-0554A058CD5CEBEF44BA-R151-01).** Send same scoped rejection class/phase with two distinct unauthorized embedded secrets. Under identical approved audience, compare emitted allowed bytes and lengths: no secret, payload or distinguishing private label. Missing log credit causes safe omission and no added WAL append.

**REQ-0554A058CD5CEBEF44BA-R151-02.** MUST keep diagnostic sink failure, truncation, retry and buffer retirement independent of the owner outcome and required physical retention. Log delivery cannot change unknown persistence, release original evidence/pin or authorize resubmission.

**TEST-0554A058CD5CEBEF44BA-R151-02 (NotRun; verifies REQ-0554A058CD5CEBEF44BA-R151-02).** Hold an unresolved terminal and source pin, inject log sink error midway through rendering then retry only projection. Original locator/fence remains retained, no new append/terminal/ACK; release diagnostic scratch alone. Compare independent provider progress and transaction owner state unchanged.

### Applicability and open decisions

Diagnostic role only; no direct external audit/observability, transaction or native-provider dependency; uses allowed error/core/resource facts.

**Open before D4:** Qualified field allowlist/diagnostic envelope and actual sink/cleanup instrumentation require implementation review; NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Diagnostic log retry confuses original business retry.

Controlling design references: [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-0554A058CD5CEBEF44BA-R159-01.** A missing or failed WAL diagnostic write MUST NOT alter retained original locator, fence, classification or consumption of the attempted terminal ordinal. Project only allowed fields.

**TEST-0554A058CD5CEBEF44BA-R159-01 (NotRun; verifies REQ-0554A058CD5CEBEF44BA-R159-01).** NotRun: Inject log outage during P03; no second append, no unpin, Unknown unchanged and diagnostics expose no payload.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. A verified archive WAL prefix MUST remain read-only evidence and must not authorize append, repair, rotation or reclaim in either source or restored historical scope. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-0554A058CD5CEBEF44BA-R165-01.** A verified archive WAL prefix MUST remain read-only evidence and must not authorize append, repair, rotation or reclaim in either source or restored historical scope.

**TEST-0554A058CD5CEBEF44BA-R165-01 (NotRun; verifies REQ-0554A058CD5CEBEF44BA-R165-01).** A fully sealed exact historical WAL extent publishes a read-only target. Attempt append using the verified extent locator; deny without changing the seal or either store.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
