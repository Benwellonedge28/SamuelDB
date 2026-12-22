---
document_id: "SDB-DOC-552A2573BA4AF4AD4CE3"
title: "Rust contract: crates/samueldb-error/src/error.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 182
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-error/src/error.rs"
contract_level: 4
design_path: "crates/samueldb-error/src/error.contract.md"
implementation_path: "crates/samueldb-error/src/error.rs"
parent_contract: "docs/implementation/crates/error.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-552A2573BA4AF4AD4CE3-813FFB0E44","REQ-552A2573BA4AF4AD4CE3-6D2BA34116","REQ-552A2573BA4AF4AD4CE3-R147-01","REQ-552A2573BA4AF4AD4CE3-R147-02","REQ-552A2573BA4AF4AD4CE3-R156-01","REQ-552A2573BA4AF4AD4CE3-R158-01","REQ-552A2573BA4AF4AD4CE3-R161-01","REQ-552A2573BA4AF4AD4CE3-R182-01"]
test_ids: ["TEST-552A2573BA4AF4AD4CE3-A2E94225D0","TEST-552A2573BA4AF4AD4CE3-E3641F06A0","TEST-552A2573BA4AF4AD4CE3-83E15902D6","TEST-552A2573BA4AF4AD4CE3-R147-01","TEST-552A2573BA4AF4AD4CE3-R147-02","TEST-552A2573BA4AF4AD4CE3-R156-01","TEST-552A2573BA4AF4AD4CE3-R158-01","TEST-552A2573BA4AF4AD4CE3-R161-01","TEST-552A2573BA4AF4AD4CE3-R182-01"]
referenced_requirement_ids: ["F04"]
prior_document_sha256: "e3f298d2e75999bf48cbd103116773c6af6cf4c2e95cab4ca546516c1d8a0e92"
source_revision: "Rev145"
coverage_status: "U1-F source owner handoff; proposed scope only, no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bfa8d25392b4422eefe366947ea04062983995bc8d9832acb63d7225d863042b"
paired_requirement_tests: [{"requirement":"REQ-552A2573BA4AF4AD4CE3-R147-01","test":"TEST-552A2573BA4AF4AD4CE3-R147-01","status":"NotRun"},{"requirement":"REQ-552A2573BA4AF4AD4CE3-R147-02","test":"TEST-552A2573BA4AF4AD4CE3-R147-02","status":"NotRun"},{"requirement":"REQ-552A2573BA4AF4AD4CE3-R156-01","test":"TEST-552A2573BA4AF4AD4CE3-R156-01","status":"NotRun"},{"requirement":"REQ-552A2573BA4AF4AD4CE3-R158-01","test":"TEST-552A2573BA4AF4AD4CE3-R158-01","status":"NotRun"},{"requirement":"REQ-552A2573BA4AF4AD4CE3-R161-01","test":"TEST-552A2573BA4AF4AD4CE3-R161-01","status":"NotRun"},{"requirement":"REQ-552A2573BA4AF4AD4CE3-R182-01","test":"TEST-552A2573BA4AF4AD4CE3-R182-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-error/src/error.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-error/src/error.rs` · **Owner:** [error authority](../../../docs/implementation/crates/error.md) · **Origin:** Pinned blueprint.  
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

An authority-recorded commit followed by delivery failure is not a transaction abort; without verified commit evidence at the caller, preserve the applicable resolution handle rather than manufacturing a success. Wrapper errors append context without replacing the operation identity or known outcome. Test timeout before admission versus disconnect after accepted submission with no receipt.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AttachFailureCause(prior typed outcome, bounded diagnostic cause, execution phase) → same disposition with eligible detail.** Check whether the cause adds context rather than authority. A local acknowledgement failure can annotate verified terminal success but cannot turn it into proven failure or erase the receipt. Conflicting terminal sources require owner resolution and release temporary evidence handles.

## Paired interface R093 · U03

[Integration rule U03](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u03) · [Counterpart](../../../crates/samueldb-error/src/result.contract.md).

**U03 consumer ← Typed Result (crates/samueldb-error/src/result.rs).** Attach projected cause only after binding exact operation scope and result class. Known terminal success plus output failure retains verified authority evidence separately; unresolved result cannot gain a fabricated abort code from a local renderer. Drop candidate details even when the result must stay unresolved.

## Implementation acceptance R097-OPS-06

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D06.** Given authoritative committed disposition and local output failure, retain both as distinct evidence with one original operation identity. Vision of a commit-shaped transport string without authoritative evidence leaves unresolved; no generated receipt or claim of abort. Release optional cause buffers independent of verified owner disposition.

## End-to-end schedule R098-O05-3

[Implementation schedule O05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o05) · [Step 1](../../../crates/samueldb-cli/src/main.contract.md#end-to-end-schedule-r098-o05-1) · [Step 2](../../../crates/samueldb-cli/src/output.contract.md#end-to-end-schedule-r098-o05-2). Documentary acceptance only; not executed.

**O05 · Classify after delivery failure.** Attach local sink failure to already verified owner disposition without overwriting it; return projected status only as permitted by the current output profile. An unrelated sink exception cannot prove rollback. Confirm one owner effect and one canonical receipt, though no verified CLI output on failed run.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Error disposition sign-off.** Retain actual canonical owner receipt and separately capture short output/sink failure. Verify projected state keeps committed disposition independent of local failure and independently check owner mutation count remains one. Similar local exception without verified owner receipt must stay unresolved rather than generating same known conclusion or new retry.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Combine only typed stage/category and separately checked owner decision with bounded error context; send inert safe error/result evidence to the caller's projection. Never build owner authority from human text or local delivery state. Missing exact decision after dispatch remains unresolved, not an abort or pre-admission label, and no reporting path dispatches another request.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Verified committed owner disposition with failed local render remains committed and must not acquire retry-as-new advice. Missing owner evidence after submission remains unresolved; bounded error context can report the delivery problem without creating authoritative result. Dispose private diagnostics and use exact authorized lookup when offered, not local status reinterpretation.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/error.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep local layered error context subordinate to verified owner result, never overwriting decisive owner disposition with a later presentation exception. Compensation failure may describe an independently observed attempt but cannot erase prior committed decision. If owner proof conflicts or remains absent, represent unresolved under the existing profile and seek authorized resolution rather than selecting the most convenient label.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V core result categorization must distinguish local volatile owner result and failed local projection; durable uncertainty in optional D1C/W1 needs independent resolution tests. If owner or layer evidence is absent preserve unresolved/refused without rewriting owner state or advising replay. Requalify any revised code/disposition mapping before treating it as compatible.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Error crate's allowed direct internal dependencies are none. Accept inert typed owner evidence supplied by callers, never import transaction, protocol or CLI to determine actual effect or choose retries. Unverified terminal status remains unresolved where supported; a utility code path cannot synthesize a receipt or dispatch a replacement request.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Owner disposition worksheet.** Use an admitted effect owner fixture with one confirmed result and independently failed output sink. Project local delivery failure but retain verified decision and original operation identity; as separate control remove owner evidence entirely after dispatch to yield unresolved. Keep exact owner counts, projected class and cleanup records without generating fake terminal responses.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-error/src/error.rs | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-552A2573BA4AF4AD4CE3-813FFB0E44 | 12 | requirement_group |
| REQ-552A2573BA4AF4AD4CE3-6D2BA34116 | 17 | requirement_group |
| TEST-552A2573BA4AF4AD4CE3-A2E94225D0 | 22 | evidence_group |
| TEST-552A2573BA4AF4AD4CE3-E3641F06A0 | 55 | evidence_group |
| TEST-552A2573BA4AF4AD4CE3-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: inert cause, checked phase, scope and admitted-owner disposition, with original operation identity when relevant. Output: structured failure with category, stable code, phase, advice and permitted detail; effect disposition remains separate from local presentation.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/error.md) · [error_context boundary](error_context.contract.md) · [error_code boundary](error_code.contract.md) · [error_category boundary](error_category.contract.md) · [result boundary](result.contract.md).

### Normative behaviour and paired acceptance

**REQ-552A2573BA4AF4AD4CE3-R147-01.** MUST preserve the owner-provided disposition. Before dispatch, proven non-admission can be reported as no effect. After dispatch without terminal proof preserve unresolved; verified commit or abort must survive a later formatting or transport fault. Conflicting owner evidence is not a new decision: stop projection and seek authorized original resolution.

**TEST-552A2573BA4AF4AD4CE3-R147-01 (NotRun; verifies REQ-552A2573BA4AF4AD4CE3-R147-01).** Inject the identical local timeout (a) before any admission, (b) after dispatch without decision evidence, and (c) after independently verified commit. Expect known no effect, unresolved/Resolve where supported, and preserved committed disposition respectively. Count actual dispatch/commit independently; no new dispatch during projection.

**REQ-552A2573BA4AF4AD4CE3-R147-02.** MUST attach only bounded permitted cause detail without replacing original scope, operation identity or terminal evidence. Advice follows the controlling retry contract: Never/NewTx/OriginalKey/Resolve only as supported by the proved disposition and profile; failure class alone cannot authorize another attempt.

**TEST-552A2573BA4AF4AD4CE3-R147-02 (NotRun; verifies REQ-552A2573BA4AF4AD4CE3-R147-02).** Provide an admitted write with operation A and a later renderer error attempting to replace A by B. Output retains A and result if verified; never acts on B. Remove receipt evidence and expect unresolved rather than committed/aborted. Render failure leaves decision count unchanged.

### Applicability, inherited policy and residual decisions

Persistence and recovery of an actual database operation belong to transaction/recovery; this leaf builds an inert outcome, not a WAL or network representation.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Exact Rust visibility and versioned adapter mapping must be reviewed at build activation. No new code assignment or receipt proof is implied.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 156 — G1-V semantic reconciliation

Select native G1vError struct with privately constructed fields: ErrorCode, derived ErrorCategory (accessor), OperationPhase, eligible internal typed cause/reason, owner-verified effect disposition, RetryAdvice. Public diagnostic view is separate and limited by 87 to class/named phase and sanitized correlation only by explicit approved policy. For native G1-V OperationPhase use Scope, Admission, Validation, Publication, Cleanup (cleanup annotation only; no terminal outcome rewrite). Use NoNewPublication to state this attempted operation made no new root switch when actually proved, not that earlier staged work/transaction effects never existed. A failure attaching to already verified CommittedVolatile cannot replace success; preserve owner success and record only private/safe presentation cleanup detail. Fields are private and constructed through checked owner-projection APIs, not publicly forgeable terminal facts. No persistent error record, durable retry identity, public reason string fallback or external code numbers. RetryAdvice is Never or owner-proved NewTx only as locally applicable; OriginalKey/Resolve remain excluded.

Controlling design references: [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [error_code.contract.md](error_code.contract.md) · [error_category.contract.md](error_category.contract.md) · [result.contract.md](result.contract.md) · [diagnostic.contract.md](diagnostic.contract.md).

**REQ-552A2573BA4AF4AD4CE3-R156-01.** A failed stage MUST preserve prior valid staged writer state and report no new publication without implying prior independently successful stage was lost.

**TEST-552A2573BA4AF4AD4CE3-R156-01 (NotRun; verifies REQ-552A2573BA4AF4AD4CE3-R156-01).** NotRun: Stage Put A successfully, fail second stage Put B under insufficient quota without transaction cancellation. Assert G1vError ResourceExhausted in Admission with NoNewPublication, A remains visible to writer only and B absent; no automatic retry. Then commit authorized A and observe one volatile root transition.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

### Native error construction and provenance

The dependency-free error crate can check structural consistency of inert code, phase, typed reason and permitted retry/effect classification; it must not inspect an owner token or derive storage/transaction truth. A native error value, even one constructed with a consistent NoNewPublication classification, is not an independent proof of owner outcome and cannot authorize retry or effects. Only the scoped owner operation result path asserts its own observed classification, after checking the actual operation boundary. Keep owner terminal evidence and opaque handle state private to their owners; checked constructors project classifications, never make CommittedVolatile or AbortedVolatile. Public diagnostic receives only its permitted fields. This clarifies the existing checked owner-projection requirement, not a privileged constructor or a new owner dependency.

Controlling design references: [lib.contract.md](lib.contract.md) · [result.contract.md](result.contract.md) · [error_code.contract.md](error_code.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-552A2573BA4AF4AD4CE3-R158-01.** MUST keep structurally valid native error classifications distinct from owner-proven terminal facts and never grant retry authority through error construction alone.

**TEST-552A2573BA4AF4AD4CE3-R158-01 (NotRun; verifies REQ-552A2573BA4AF4AD4CE3-R158-01).** NotRun: construct a permitted native failure value with NoNewPublication via checked projection, then pass it as an alleged transaction receipt or fresh retry grant; assert no authority obtained, while a separately observed owner refusal remains correctly classified.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-552A2573BA4AF4AD4CE3-R161-01.** An error after possible reservation submission MUST preserve original operation scope and unknown disposition; it MUST NOT claim pre-admission absence or authorize a fresh attempt.

**TEST-552A2573BA4AF4AD4CE3-R161-01 (NotRun; verifies REQ-552A2573BA4AF4AD4CE3-R161-01).** NotRun: Compare injected pre-call refusal and post-call timeout for the same request shape; only first proves absence, and neither error allocates a new ID.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 182 — U1-F exact per-file implementation handoff

R158-01 keeps error construction distinct from owner terminal facts. Existing cause and phase may explain a U1-F refusal but must not manufacture terminal knowledge, authority, or retry.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [error_category.contract.md](error_category.contract.md) · [result.contract.md](result.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-552A2573BA4AF4AD4CE3-R182-01.** Error construction MUST preserve exactly the owner-established classification, reached phase and observation certainty; cancellation or custody cleanup cannot establish an unseen data defect or automatic fallback.

**TEST-552A2573BA4AF4AD4CE3-R182-01 (NotRun; verifies REQ-552A2573BA4AF4AD4CE3-R182-01).** Give identical observed prefixes, one known immutable short source and one with unobserved tail due to cancellation. Preserve Invalid versus Indeterminate while both clean up; no retry, trust or downstream effect requested.
