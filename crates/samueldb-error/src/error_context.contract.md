---
document_id: "SDB-DOC-BBC7B48B99146876F2C4"
title: "Rust contract: crates/samueldb-error/src/error_context.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 182
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-error/src/error_context.rs"
contract_level: 4
design_path: "crates/samueldb-error/src/error_context.contract.md"
implementation_path: "crates/samueldb-error/src/error_context.rs"
parent_contract: "docs/implementation/crates/error.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BBC7B48B99146876F2C4-813FFB0E44","REQ-BBC7B48B99146876F2C4-6D2BA34116","REQ-BBC7B48B99146876F2C4-R147-01","REQ-BBC7B48B99146876F2C4-R147-02","REQ-BBC7B48B99146876F2C4-R158-01","REQ-BBC7B48B99146876F2C4-R161-01","REQ-BBC7B48B99146876F2C4-R182-01"]
test_ids: ["TEST-BBC7B48B99146876F2C4-A2E94225D0","TEST-BBC7B48B99146876F2C4-E3641F06A0","TEST-BBC7B48B99146876F2C4-765BC025D7","TEST-BBC7B48B99146876F2C4-R147-01","TEST-BBC7B48B99146876F2C4-R147-02","TEST-BBC7B48B99146876F2C4-R158-01","TEST-BBC7B48B99146876F2C4-R161-01","TEST-BBC7B48B99146876F2C4-R182-01"]
referenced_requirement_ids: ["F04"]
prior_document_sha256: "f06278b7021b9a1f04f2acdc8e53e76462e56df0eccdbe4e6bb22cda62ec7469"
source_revision: "Rev145"
coverage_status: "U1-F source owner handoff; proposed scope only, no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7846b17a8763e207c6d4416513db7e920f5e47a0ed302e056133c814e8e513d0"
paired_requirement_tests: [{"requirement":"REQ-BBC7B48B99146876F2C4-R147-01","test":"TEST-BBC7B48B99146876F2C4-R147-01","status":"NotRun"},{"requirement":"REQ-BBC7B48B99146876F2C4-R147-02","test":"TEST-BBC7B48B99146876F2C4-R147-02","status":"NotRun"},{"requirement":"REQ-BBC7B48B99146876F2C4-R158-01","test":"TEST-BBC7B48B99146876F2C4-R158-01","status":"NotRun"},{"requirement":"REQ-BBC7B48B99146876F2C4-R161-01","test":"TEST-BBC7B48B99146876F2C4-R161-01","status":"NotRun"},{"requirement":"REQ-BBC7B48B99146876F2C4-R182-01","test":"TEST-BBC7B48B99146876F2C4-R182-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-error/src/error_context.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-error/src/error_context.rs` · **Owner:** [error authority](../../../docs/implementation/crates/error.md) · **Origin:** Pinned blueprint.  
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

Maintain separate internal and caller-visible fields. A nested provider cause can be retained only in the authorized evidence path and cannot override scope or supply an unvalidated public message. Enforce context depth and byte budgets independent of transaction disposition. Fixture: a nested provider path and credential are absent from the public view even when its typed retry status survives.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BoundContext(operation phase, non-secret correlation token, approved context fields, budget) → safe context or omission.** Check classification and bounded field lengths before cloning, and do not derive authorization from token possession. A registered phase survives repeated projection without changing type; an injected credential or filesystem locator is omitted with no external bytes or retained private allocation.

## Paired interface R093 · U01

[Integration rule U01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u01) · [Counterpart](../../../crates/samueldb-error/src/diagnostic.contract.md).

**U01 producer → Error Diagnostic (crates/samueldb-error/src/diagnostic.rs).** Prepare a phase-tagged context containing only bounded allowlisted correlation and typed observations. Drop secret-bearing raw causes before transfer; rejected oversized fields cannot appear as truncation prefixes. Proof of context hygiene does not certify audience approval or terminal decision.

## Implementation acceptance R097-OPS-09

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D09.** Build context with known phase and public correlation plus forbidden credential locator. Allowed metadata remains stable even when forbidden text varies length; no prefix, hash or count derived from that text. Scope about-to-expire or over-budget contexts close allocations without admitting additional data sources.

## End-to-end schedule R101-O04-1

[Implementation schedule O04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o04) · [Step 2](../../../crates/samueldb-error/src/diagnostic.contract.md#end-to-end-schedule-r101-o04-2) · [Step 3](../../../crates/samueldb-error/src/error_code.contract.md#end-to-end-schedule-r101-o04-3). Documentary acceptance only; not executed.

**O04 · Prepare bounded context.** Capture observed stage, allowed correlation and candidate span without copying credential values. A denied raw field contributes no encoded size, prefix or equality token. Dispose original source text before passing scoped context forward.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Error context sign-off.** Feed comparable fixture causes with distinct private credentials but identical approved phase and span; compare independent serialized output and permitted lengths. Credentials must not affect data-bearing bytes, equality tokens or visible sizes. Confirm unapproved detail is discarded before serialization and no retained raw context survives a thrown sink error.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Bind approved phase/correlation and disclosure labels to bounded context before formatting; hand sanitized inert fields to diagnostic owner, not raw payload or secrets. Unknown field scope must omit/refuse rather than truncate protected material into a visible prefix or derived token. Keep external release separate from intake sanitization.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unapproved locator, credential or correlation is omitted/refused before cloning public context, even if output budget is ample. Over-budget rendering retires context staging and cannot turn protected field into truncated detail. A fresh current audience may authorize a narrower projection, not recover original hidden values or imply an owner decision.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/error.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind bounded context to source phase, stable authorized correlation and declared visibility before formatting. Partial diagnostic construction must use private temporary buffers and not yield a prefix after quota release failure. Independent local evidence cannot include raw payload, key material or hidden object locator unless specifically authorized in the qualified projection.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V safe result context requires bounded non-secret evidence; optional hosted correlation/export needs separate authorization and supported projection tests. If exact audience or allowed fields cannot be proved, suppress protected detail and keep owner disposition unchanged. Requalify on context schema, size-limit or audience changes; no best-effort protected text fallback.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Keep context assembly dependency-free of internal crates; callers provide exact approved scope/phase and safe details, not raw handles to owner records. No registry/security/CLI imports to recover credentials, tokens or hosted diagnostics. Missing fact or exposure evidence means omit/refuse, and context cannot be interpreted as a command or operation grant.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Scoped context worksheet.** Generate two owner errors with identical approved phase/correlation but unequal forbidden field bytes and lengths. Scope and projection oracle expects identical public contextual fields, and refused audience gets no hidden source hint. Independently capture permitted output bytes and private-buffer retirement; retain only safe metadata and comparison verdict, not raw hidden tokens.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-error/src/error_context.rs | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L59: literal candidate | Review context |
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
| REQ-BBC7B48B99146876F2C4-813FFB0E44 | 12 | requirement_group |
| REQ-BBC7B48B99146876F2C4-6D2BA34116 | 17 | requirement_group |
| TEST-BBC7B48B99146876F2C4-A2E94225D0 | 22 | evidence_group |
| TEST-BBC7B48B99146876F2C4-E3641F06A0 | 55 | evidence_group |
| TEST-BBC7B48B99146876F2C4-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: original typed outcome, operation/scope, named phase and explicitly approved contextual fields. Output: immutable safe context, with scope-bound correlation only if authorized; optional absent data distinguished from empty data.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/error.md) · [diagnostic boundary](diagnostic.contract.md) · [error boundary](error.contract.md).

### Normative behaviour and paired acceptance

**REQ-BBC7B48B99146876F2C4-R147-01.** MUST check field allowlist and audience before copying or rendering. Admit only approved typed contextual fields; source span is a half-open byte range of the exact authorized UTF-8 input, not source text. Unknown scope omits detail rather than attempting a lookup.

**TEST-BBC7B48B99146876F2C4-R147-01 (NotRun; verifies REQ-BBC7B48B99146876F2C4-R147-01).** Use sensitive fixtures differing only in private text and denied audience. Output class/phase and permitted fields are identical; no source text or cross-scope label appears. An offset bisecting a UTF-8 scalar is rejected/omitted.

**REQ-BBC7B48B99146876F2C4-R147-02.** MUST retain original scope, operation identity and phase/disposition across context attachment. If an attempted context update is stale, conflicts with evidence or exceeds caller detail budget, omit/refuse that addition; release its temporary buffer and do not modify the established result.

**TEST-BBC7B48B99146876F2C4-R147-02 (NotRun; verifies REQ-BBC7B48B99146876F2C4-R147-02).** Attach a new context with operation B to an error for A, and a too-large field to A. A retains original disposition/identity; temporary data is retired, no retry or owner call occurs.

### Applicability, inherited policy and residual decisions

Security/policy owner supplies current disclosure eligibility; this leaf does not fetch it or persist private context.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Exact approved public field vocabulary and correlation policy must be set per profile; no raw diagnostic escape hatch.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 158 — G1-V semantic reconciliation

### G1-V context projection boundary

Internal cause/context is not the public diagnostic. For the exact first local profile restrict any exposed error context to the class and named phase already allowed by diagnostic; sanitized correlation only if independently approved. Source positions, text, raw descriptors, reservation IDs and owner evidence remain private even when generic context supports a qualified audience in another profile. Apply field filtering before copying; a rejected detail attachment cannot alter the original code or operation disposition.

Controlling design references: [diagnostic.contract.md](diagnostic.contract.md) · [error.contract.md](error.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-BBC7B48B99146876F2C4-R158-01.** MUST apply the same G1-V disclosure allowlist to contextual attachment and diagnostic output, omitting unapproved source ranges before materialization.

**TEST-BBC7B48B99146876F2C4-R158-01 (NotRun; verifies REQ-BBC7B48B99146876F2C4-R158-01).** NotRun: supply an authorized-looking context with valid UTF-8 byte span plus private descriptor and no explicit correlation policy; assert public local view contains class and phase only, preserving original typed error.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-BBC7B48B99146876F2C4-R161-01.** Error context MUST refuse tentative ID and unqualified directory or extent facts at caller projection; authorized reconciliation may retain opaque original reference without changing outcome.

**TEST-BBC7B48B99146876F2C4-R161-01 (NotRun; verifies REQ-BBC7B48B99146876F2C4-R161-01).** NotRun: Try to attach a tentative ID and incompatible epoch to a synthetic unknown outcome; original authorized classification remains and neither extra field is emitted.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 182 — U1-F exact per-file implementation handoff

R161-01 permits only opaque retained context for authorized reconciliation. When attaching U1-F observation context, original private attempt identity and evidence state remain frozen; no key or source identities in default output.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [diagnostic.contract.md](diagnostic.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-BBC7B48B99146876F2C4-R182-01.** Context attachment MUST reject stale/cross-attempt or over-budget evidence and retain the original checked disposition and bounded scope without borrowing, repairing, or rereading another source.

**TEST-BBC7B48B99146876F2C4-R182-01 (NotRun; verifies REQ-BBC7B48B99146876F2C4-R182-01).** Attach validated metadata from synthetic source B with matching display names to source A’s Indeterminate result. Reject attachment, retain A phase, suppress both raw scope/path and avoid opening B.
