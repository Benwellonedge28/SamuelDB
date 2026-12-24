---
document_id: "SDB-DOC-1660330634294A6AB7E1"
title: "Rust contract: crates/samueldb-error/src/result.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-error/src/result.rs"
contract_level: 4
design_path: "crates/samueldb-error/src/result.contract.md"
implementation_path: "crates/samueldb-error/src/result.rs"
parent_contract: "docs/implementation/crates/error.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1660330634294A6AB7E1-813FFB0E44","REQ-1660330634294A6AB7E1-6D2BA34116","REQ-1660330634294A6AB7E1-R147-01","REQ-1660330634294A6AB7E1-R147-02","REQ-1660330634294A6AB7E1-R156-01","REQ-1660330634294A6AB7E1-R157-01","REQ-1660330634294A6AB7E1-R157-02","REQ-1660330634294A6AB7E1-R160-01","REQ-1660330634294A6AB7E1-R182-01","REQ-1660330634294A6AB7E1-R223-01"]
test_ids: ["TEST-1660330634294A6AB7E1-A2E94225D0","TEST-1660330634294A6AB7E1-1559B87472","TEST-1660330634294A6AB7E1-FCECD3959D","TEST-1660330634294A6AB7E1-R147-01","TEST-1660330634294A6AB7E1-R147-02","TEST-1660330634294A6AB7E1-R156-01","TEST-1660330634294A6AB7E1-R157-01","TEST-1660330634294A6AB7E1-R157-02","TEST-1660330634294A6AB7E1-R160-01","TEST-1660330634294A6AB7E1-R182-01","TEST-1660330634294A6AB7E1-R223-01"]
referenced_requirement_ids: ["F04"]
prior_document_sha256: "cb9bb647257c06d4082b8fcc5d8d6600ac9bdad988da9d9b2fb055bf8aa889c5"
source_revision: "Rev145"
coverage_status: "U1-F source owner handoff; proposed scope only, no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fae3893c65f7740d51ff27aacdc5a1b78e7d5126b413d6adc2a4c4941a7ad6d8"
paired_requirement_tests: [{"requirement":"REQ-1660330634294A6AB7E1-R147-01","test":"TEST-1660330634294A6AB7E1-R147-01","status":"NotRun"},{"requirement":"REQ-1660330634294A6AB7E1-R147-02","test":"TEST-1660330634294A6AB7E1-R147-02","status":"NotRun"},{"requirement":"REQ-1660330634294A6AB7E1-R156-01","test":"TEST-1660330634294A6AB7E1-R156-01","status":"NotRun"},{"requirement":"REQ-1660330634294A6AB7E1-R157-01","test":"TEST-1660330634294A6AB7E1-R157-01","status":"NotRun"},{"requirement":"REQ-1660330634294A6AB7E1-R157-02","test":"TEST-1660330634294A6AB7E1-R157-02","status":"NotRun"},{"requirement":"REQ-1660330634294A6AB7E1-R160-01","test":"TEST-1660330634294A6AB7E1-R160-01","status":"NotRun"},{"requirement":"REQ-1660330634294A6AB7E1-R182-01","test":"TEST-1660330634294A6AB7E1-R182-01","status":"NotRun"},{"requirement":"REQ-1660330634294A6AB7E1-R223-01","test":"TEST-1660330634294A6AB7E1-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-error/src/result.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-error/src/result.rs` · **Owner:** [error authority](../../../docs/implementation/crates/error.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Phase, cause, scope and known decision → safe structured error/outcome code

This file operates inside the error boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Scoped database handles and truthful public outcomes (R080)

Do not turn missing or unknown terminal evidence into an empty successful result. A completion mapper consumes the precise authority variant and preserves logical identity and resolved disposition across SDK presentation. Test true zero-row success, pre-effect refusal and accepted operation without a terminal reply as three distinct cases.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: one owner variant and allowed disclosure. Output: distinct success, refusal or unresolved public observation without losing admitted effect identity. Known uncommitted empty request differs from successful zero-row read; known volatile success cannot carry durable receipt data. Verify a mapper that strips denied details leaves disposition untouched and a delivery exception never supplies retry-safe proof.

## Paired interface R092 · R05

[Integration rule R05](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r05) · [Counterpart](../../../crates/samueldb-transaction/src/durability.contract.md).

R05 consumer of transaction/src/durability: wrap exact owner disposition with allowed redaction and delivery context, retaining original resolution semantics. A transport error after possible terminal attempt cannot map to a retry-safe no-effect error, and a known durable disposition is never inferred from the presence of a response envelope. Compare pre-admission timeout vs ambiguous post-handoff timeout as different results.

## Paired interface R093 · U03

[Integration rule U03](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u03) · [Counterpart](../../../crates/samueldb-error/src/error.contract.md).

**U03 producer → Error Value (crates/samueldb-error/src/error.rs).** Preserve disjoint authoritative terminal, definitive noneffect and unresolved states across bounded result composition. A missing transport reply cannot be projected to definite failure; cleanup of a result holder releases only its owned references and leaves original operation identity available for authorized resolution.

## Implementation acceptance R097-OPS-11

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D11.** Compose read result with bounded nested diagnostic: completed result has one complete typed value, definitive rejection has no result, and loss after dispatch has no inferred terminal variant. Mismatched owner origin on a purported receipt refuses verified composition. Dispose staging without creating an authoritative decision.

## End-to-end schedule R100-O03-3

[Implementation schedule O03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o03) · [Step 1](../../../crates/samueldb-protocol/src/codec.contract.md#end-to-end-schedule-r100-o03-1) · [Step 2](../../../crates/samueldb-protocol/src/error.contract.md#end-to-end-schedule-r100-o03-2). Documentary acceptance only; not executed.

**O03 · Preserve disposition.** Keep disconnected-before-dispatch and disconnected-after-possible-effect distinctly represented. Attack-like or arbitrary malformed transport text never synthesizes authority credentials or receipt. The successful finite path admits only matching checked owner result; both failure paths release result buffers without replay.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Typed-result sign-off.** Observe actual owner acceptance/terminal receipt independently from projection and trigger disconnect on both sides of admission. Definite noneffect is correct only before dispatch; afterward unknown stays distinct absent verified evidence. Mismatch a test owner/operation proof and require refusal without newly minted disposition and with cleanup of untrusted payload.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Carry checked owner value/disposition distinctly from pre-dispatch refusal and ambiguous completion through composition helpers. Give downstream adapter an inert scoped result without retry or publication rights. If decision metadata is absent or foreign, do not synthesize commit/abort; release intermediate bounded context while preserving original authorized resolution references.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** If authoritative result origin/identity mismatches the operation, waiters may be closed but no checked terminal result is admitted. A valid definitive rejection is distinct from delivery lost after possible success. Release typed buffers and preserve independently accepted disposition; retry only authorized resolution/projection, or corrected new work where no effect is proven by owner.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/error.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Separate applicable data result, authoritative operation disposition and local projection/delivery state in composition. If a returned redacted result is unsupported by target encoding, report a local inability to project without selecting fallback values or changing verified owner disposition. A caller may seek authorized resolution using exact original identity when the disposition is absent.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Native G1-V result must preserve verified volatile outcomes and proven pre-effect refusal under actual owner schedules. Optional D1C/W1 result resolution requires original operation/digest and independent durable-owner evidence. Without proof preserve unresolved and avoid durable-looking receipts; requalify per carrier and effect family, not simply by returning matching JSON strings.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Dependency-free result composition transports typed decision/evidence provided by owners, not direct query/transaction/protocol calls. Keep local error and authoritative disposition separately projected; unsupported or ambiguous evidence stays unresolved. No fallback mutation, alternate output owner or retry authority may be fabricated from a Result variant.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Use LV5 before/after volatile publication outcomes as primary witness. Independently count root switch and owner local disposition; prepublication cancel shows no effect, postpublication local visibility shows known volatile success even if caller wait ended. No durable outcome or remote resolution identity under G1-V. Review record keeps typed output and actual owner accounting separate, marking unsupported profiles unrun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-010

**Exact output never partial.**

- **Input and exact expected result:** After parsing an admitted wide Integer, inject failure reserving its complete exact result before publication. The returned outcome is explicit refusal, not a shorter decimal representation, approximate number, or empty successful result; the unchanged input still compares equal to its known reference.
- **Scope, failure and reviewer evidence:** Capture typed result envelope and zero output publication. Separate arithmetic exactness before output from transport delivery and durable status, neither of which this fixture claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-error/src/result.rs | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L57: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1660330634294A6AB7E1-813FFB0E44 | 12 | requirement_group |
| REQ-1660330634294A6AB7E1-6D2BA34116 | 17 | requirement_group |
| TEST-1660330634294A6AB7E1-A2E94225D0 | 22 | evidence_group |
| TEST-1660330634294A6AB7E1-1559B87472 | 61 | evidence_group |
| TEST-1660330634294A6AB7E1-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: trusted owner operation result and phase plus separate delivery status. Output: typed success (possibly empty or zero), known refusal/abort when proved, or unresolved disposition with scoped original reference if applicable. Rust Result shape is abstract; no durable receipt in volatile profile.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/error.md) · [error boundary](error.contract.md) · [error_code boundary](error_code.contract.md) · [error_context boundary](error_context.contract.md).

### Normative behaviour and paired acceptance

**REQ-1660330634294A6AB7E1-R147-01.** MUST distinguish empty successful output from a failure, and verified terminal success from unknown delivery. G1-V known volatile publication returns success even when cancel arrives after root switch; before publication refusal has no new root, and no durable receipt may be fabricated.

**TEST-1660330634294A6AB7E1-R147-01 (NotRun; verifies REQ-1660330634294A6AB7E1-R147-01).** Run LV5 schedule with cancel before root switch vs after root switch: independently compare old/new root and returned typed results; earlier refusal retains old root, later success observes new root. Separately successful zero-row scan remains success, not absent/error.

**REQ-1660330634294A6AB7E1-R147-02.** MUST preserve durable uncertain result and exact original reference when applicable. Caller timeout, transport status, or an absent receipt is not proof of no effect. Resolution consumes authenticated same-scope identity through owner; no fresh logical write is initiated here.

**TEST-1660330634294A6AB7E1-R147-02 (NotRun; verifies REQ-1660330634294A6AB7E1-R147-02).** Simulate lost durable-reply after one owner commit, then wrong-scope resolve request and correct original lookup. Wrapper reports unresolved until independent proof; wrong scope reveals no existence; correct scoped receipt preserves one effect. This durable case remains conditional/NotRun for G2.

### Applicability, inherited policy and residual decisions

State transition/decision ownership is transaction/core. This leaf has no persistent storage, scheduler, network or direct dependency on their crates.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Exact public Rust result variants and compatibility adapter need decision review; G1-V must not expose durable semantics by fallback.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 156 — G1-V semantic reconciliation

For the native G1-V API use core::result::Result<T,G1vError> with T selected by the operation owner, not universal wire outcome. Open succeeds with opaque owner database handle, effective capabilities and genesis frontier/catalog epoch; BeginRead/BeginWrite return respective scoped handles. CreateRelation/CreateKV and Put return staged acknowledgement only; Get returns Found(T) or NotFound; Delete returns Staged or NotFound; Scan returns complete page and optional scoped continuation as specified by 85. CommitWrite success is CommittedVolatile containing checked process-local position, with owner-observed catalog/frontier coherent; no durable receipt, original retry identity or restart status. End/Abort/Close return unit success only after specified owner cleanup. Error side records proved no new publication, or fences unavailable affected handle where state cannot safely be trusted; never synthesize abort from presentation failure. Explicit known CommittedVolatile returned for switch-before-cancel. Empty valid Scan page remains Ok, and absent key remains normal NotFound only on already authorized lookup. Concrete Rust enum/struct naming is native and no external compatibility promise or integer discriminants established. Do not expose arbitrary success payload construction as permission or transaction evidence.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [error.contract.md](error.contract.md) · [state.contract.md](../../samueldb-transaction/src/state.contract.md).

**REQ-1660330634294A6AB7E1-R156-01.** G1-V operation-specific native success variants MUST distinguish authorized absence, empty page and volatile committed decision from failures, without durable outcome fields.

**TEST-1660330634294A6AB7E1-R156-01 (NotRun; verifies REQ-1660330634294A6AB7E1-R156-01).** NotRun: Under authorized scope Get of missing key returns Ok(NotFound), empty range Scan returns Ok with zero rows and no continuation; successful Put stage returns only Staged; CommitWrite returns CommittedVolatile with local position. Denied lookup returns Err(Denied), unrelated cancel after switch still returns committed result. Inspect native carrier contract and ensure no durable receipt/Resolve field.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

Supersede only the R156 sentence grouping End/Abort/Close into unit success. G1vError remains the uniform error side of native Result; success carriers remain operation-owner defined. EndRead uses owner cleanup unit acknowledgment through the internal EnginePort after completed qualified release/detachment; retained child dependencies still drain under their exact accounting. Internal EnginePort.abort_write unit is a proven cleanup acknowledgment, not a durable or logical commit receipt. Existing transaction-owner public Abort presents its scoped AbortedVolatile only for a proved unpublished transaction and completed applicable private detachment; the error crate does not construct it from an arbitrary unit or a close error. Core close_admission produces owner DrainObservation, whose public Closed or DrainIncomplete remains distinct. DrainIncomplete indicates admission closed/fenced with unresolved owned cleanup; not Ready and not evidence of absent/aborted transaction. No generic error or success truth is inferred from cleanup state. Existing owner operation contract determines precise wrappers and permitted current authorization; stale public token must not reopen drain or fabricate result.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-1660330634294A6AB7E1-R157-01.** Lifecycle result MUST preserve the owner distinct Closed/DrainIncomplete observation and must not collapse incomplete drain to successful unit, a known abort, or a usable open handle.

**TEST-1660330634294A6AB7E1-R157-01 (NotRun; verifies REQ-1660330634294A6AB7E1-R157-01).** NotRun — Close at a deadline with one existing child borrow paused; observe DrainIncomplete, refuse public re-admission through all aliases, and retain the exact charge until actual drain. After qualified cleanup only owner may observe Closed.

**REQ-1660330634294A6AB7E1-R157-02.** Abort success MUST be distinguished from cleanup transport acknowledgment, and must not rewrite a previously known CommittedVolatile result.

**TEST-1660330634294A6AB7E1-R157-02 (NotRun; verifies REQ-1660330634294A6AB7E1-R157-02).** NotRun — Abort an admitted unpublished writer, verify exact private state detached, receive owner-proven AbortedVolatile; attempt late cleanup after different writer publishes, verify no abort of its known volatile result or fabricated durable status.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### D1C-ID1 durable observation vocabulary
For the named candidate project only transaction-owner durable observations: positively established first-call pre-admission NotAdmitted, original committed receipt with the matching authorized coherent applied state, DefinitelyAborted from the original qualified abort record/retained outcome, and UnknownOutcome (including qualified reserve-only with no authoritative terminal). Same-key digest mismatch is a scoped conflict/refusal, never mint another request. A known durably committed but unapplied decision is owner-retained evidence with ordinary serving fenced, not a new success manufactured by the shared Result helper. No public volatile receipt, local cleanup result, parsed reserve, checksum, timeout, missing history, expired scope or transport result substitutes. Error classification is not proof; preserve owner provenance and redacted scope.

Controlling design references: [error.contract.md](error.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [retry.contract.md](../../samueldb-transaction/src/retry.contract.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md).

**REQ-1660330634294A6AB7E1-R160-01.** The result boundary MUST distinguish durably reserved identity from a durable terminal result without disclosing foreign scope or permitting retry from unknown.

**TEST-1660330634294A6AB7E1-R160-01 (NotRun; verifies REQ-1660330634294A6AB7E1-R160-01).** NotRun: compare pre-reservation refusal with known reserve-only and matching original abort-only terminal; report NotAdmitted, UnknownOutcome and DefinitelyAborted respectively against exact owner evidence. Present foreign scoped key, require nondisclosing refusal.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 182 — U1-F exact per-file implementation handoff

Reuse the generic result boundary without conflating completed verification with projection/sink delivery, or staged partial evidence with successful verification.

Controlling design references: [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [error.contract.md](error.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-1660330634294A6AB7E1-R182-01.** The result boundary MUST expose a positive structural result only from settled full verification; refused, interrupted or still-owned incomplete work MUST NOT become a success or authorize another source. After settlement sink failure changes only delivery.

**TEST-1660330634294A6AB7E1-R182-01 (NotRun; verifies REQ-1660330634294A6AB7E1-R182-01).** Cancel one exact synthetic fixture before final proof: no structural output. Settle a second fixture, then lose local sink delivery: keep underlying unauthenticated fact and record delivery failure separately.


## Revision 223 — Scoped D1C-ID1 foundation candidate

**REQ-1660330634294A6AB7E1-R223-01.** D1C-only durable owner observation and projection distinguish first call not admitted, unknown (including possible submitted and reserve-only), qualified abort, committed unapplied/fenced, and matching original committed+applied receipt. Scope denial precedes digest/original conflict, both use no retry. Receipt is always borrowed from transaction owner; no parser, provenance verifier, transport, receipt allocator or serving authorization here. Shared generic Result unchanged.

**TEST-1660330634294A6AB7E1-R223-01 (verifies REQ-1660330634294A6AB7E1-R223-01).** Use independent synthetic observation branches, assert same original receipt reference, scope/digest rejection and redacted error display; no inferred abort or known success from unknown or unapplied observation. Runtime/host qualification and actual durable transaction acceptance remain NotRun.
