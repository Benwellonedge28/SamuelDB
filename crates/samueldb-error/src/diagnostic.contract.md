---
document_id: "SDB-DOC-EBABE1C8EB9CC3ADFEEB"
title: "Rust contract: crates/samueldb-error/src/diagnostic.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 191
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-error/src/diagnostic.rs"
contract_level: 4
design_path: "crates/samueldb-error/src/diagnostic.contract.md"
implementation_path: "crates/samueldb-error/src/diagnostic.rs"
parent_contract: "docs/implementation/crates/error.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EBABE1C8EB9CC3ADFEEB-813FFB0E44","REQ-EBABE1C8EB9CC3ADFEEB-6D2BA34116","REQ-EBABE1C8EB9CC3ADFEEB-R147-01","REQ-EBABE1C8EB9CC3ADFEEB-R147-02","REQ-EBABE1C8EB9CC3ADFEEB-R155-01","REQ-EBABE1C8EB9CC3ADFEEB-R161-01","REQ-EBABE1C8EB9CC3ADFEEB-R162-01","REQ-EBABE1C8EB9CC3ADFEEB-R176-01","REQ-EBABE1C8EB9CC3ADFEEB-R182-01","REQ-EBABE1C8EB9CC3ADFEEB-R183-01","REQ-EBABE1C8EB9CC3ADFEEB-R184-01","REQ-EBABE1C8EB9CC3ADFEEB-R191-01"]
test_ids: ["TEST-EBABE1C8EB9CC3ADFEEB-A2E94225D0","TEST-EBABE1C8EB9CC3ADFEEB-E3641F06A0","TEST-EBABE1C8EB9CC3ADFEEB-83E15902D6","TEST-EBABE1C8EB9CC3ADFEEB-R147-01","TEST-EBABE1C8EB9CC3ADFEEB-R147-02","TEST-EBABE1C8EB9CC3ADFEEB-R155-01","TEST-EBABE1C8EB9CC3ADFEEB-R161-01","TEST-EBABE1C8EB9CC3ADFEEB-R162-01","TEST-EBABE1C8EB9CC3ADFEEB-R176-01","TEST-EBABE1C8EB9CC3ADFEEB-R182-01","TEST-EBABE1C8EB9CC3ADFEEB-R183-01","TEST-EBABE1C8EB9CC3ADFEEB-R184-01","TEST-EBABE1C8EB9CC3ADFEEB-R191-01"]
referenced_requirement_ids: ["F04"]
prior_document_sha256: "e870828b77b46d0612bcc904b97e443414b6faedb6a001489dfb69f2cfff9ac5"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f52799be330c2bd2b3b65cf656380a38825045ddd62cd611bc8287ef22e433d5"
paired_requirement_tests: [{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R147-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R147-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R147-02","test":"TEST-EBABE1C8EB9CC3ADFEEB-R147-02","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R155-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R155-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R161-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R161-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R162-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R162-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R176-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R176-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R182-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R182-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R183-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R183-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R184-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R184-01","status":"NotRun"},{"requirement":"REQ-EBABE1C8EB9CC3ADFEEB-R191-01","test":"TEST-EBABE1C8EB9CC3ADFEEB-R191-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-error/src/diagnostic.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-error/src/diagnostic.rs` · **Owner:** [error authority](../../../docs/implementation/crates/error.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped runtime/case evidence → bounded redacted diagnostic/typed output

This file operates inside the error boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Scoped database handles and truthful public outcomes (R080)

Render only typed allowlisted arguments with pinned spans when a source is still authorized. Use half-open byte offsets against the exact original input; strip source spans or previews from public output when authorization is absent or encoding validation prevents a valid span. Verify an invalid byte span cannot split a scalar and a denied diagnostic cannot disclose statement text.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ProjectDiagnostic(typed failure, audience policy, byte budget) → governed public detail or omission.** Validate supported fields and current exposure prior to allocating output. Project a known parse span without copying untrusted source text unless separately allowed. An oversized private value is never rendered then truncated; release any private buffers before returning a safe omission.

## Paired interface R093 · U01

[Integration rule U01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u01) · [Counterpart](../../../crates/samueldb-error/src/error_context.contract.md).

**U01 consumer ← Error Context (crates/samueldb-error/src/error_context.rs).** Apply current audience and case scope to sanitized context before rendering bounded detail. Internal safe correlation may still be externally forbidden; test that the same code renders no identifier under the narrower policy. Drop private formatting state on refusal or failed sink without changing outcome.

## Implementation acceptance R097-OPS-05

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D05.** Prepare public diagnostic over allowed line span and forbidden source fragment. Approved line information is preserved; injecting a different hidden fragment must not change public bytes or length. A too-small output budget omits/refuses rather than exposing a truncated protected prefix. Return zero staged diagnostic buffers.

## End-to-end schedule R101-O04-2

[Implementation schedule O04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o04) · [Step 1](../../../crates/samueldb-error/src/error_context.contract.md#end-to-end-schedule-r101-o04-1) · [Step 3](../../../crates/samueldb-error/src/error_code.contract.md#end-to-end-schedule-r101-o04-3). Documentary acceptance only; not executed.

**O04 · Apply audience.** Govern current audience separately from internal sanitization; allow same source span if explicitly admitted. Withhold guessed subject/correlation from nondisclosing refusal; cap final bytes and drop temporary output on sink error while retaining authority disposition unchanged.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Diagnostic audience sign-off.** Compare safe view under two approval audiences to independently specified permitted fields. A sanitized correlation for internal use cannot appear in a refused external diagnostic, including truncation artifacts. Confirm independently captured sink bytes and zero remaining staging reservations after forced sink failure.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Accept verified owner disposition separately from scoped bounded observation; use approved context projection and exact error registry before rendering diagnosis. Transfer only permitted output to its audience and discard private staging on refusal. Missing scope, source coverage or valid category does not authorize raw cause text, untrusted clauses or success inferred from a complete-looking message.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unapproved context field remains omitted/refused before encoding, even when it fit internal validation. If sink fails after bounded projection, release render buffer without changing original operation outcome or producing a second full-looking report. Retry only permitted diagnostic projection under current audience, not by echoing raw source or effect replay.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/error.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A diagnostic projection shall bind the exact observer audience and view of allowed contextual fields to the validated result class. Admitting a source span does not authorize original source contents, derived stable locator or suppressed key count. Withhold unauthorized detail from both localized text and machine rendering; omit/refuse without redefining the owner decision.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Bounded private diagnostics are required for fixture reporting under the admitted platform, not blanket permission for externally visible telemetry. Exact allowed projection and forbidden field/sink failure controls are needed before CLI-MACHINE1 or W1 externally emits detail. If not qualified withhold details and preserve existing safe categories; requalify changed audience/profile rather than emit raw context.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** The error crate has no internal dependencies. Consume inert approved contextual and disposition fields from caller rather than importing observability/security/transaction to fetch evidence. Unknown visibility or absent authority evidence blocks detail/terminal claims; preserve bounded safe output and no mutation in diagnostic rendering.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Bounded diagnosis worksheet.** Compare two independent fixture errors with equal approved typed phase but different private causes under same audience; public details and byte lengths must not encode the forbidden variants. Cut sink midprojection and check private staging retirement without altered decision. Retain allowed output bytes and actual owner-result class separately.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-error/src/diagnostic.rs | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L1: Rust contract: crates/samueldb-error/src/diagnostic.rs | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EBABE1C8EB9CC3ADFEEB-813FFB0E44 | 12 | requirement_group |
| REQ-EBABE1C8EB9CC3ADFEEB-6D2BA34116 | 17 | requirement_group |
| TEST-EBABE1C8EB9CC3ADFEEB-A2E94225D0 | 22 | evidence_group |
| TEST-EBABE1C8EB9CC3ADFEEB-E3641F06A0 | 55 | evidence_group |
| TEST-EBABE1C8EB9CC3ADFEEB-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: structured error, allowed audience/detail set and finite output-byte budget. Output: bounded safe detail or omission; original operation outcome is unchanged. Optional valid source coordinates are half-open byte ranges.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/error.md) · [error_context boundary](error_context.contract.md) · [error boundary](error.contract.md).

### Normative behaviour and paired acceptance

**REQ-EBABE1C8EB9CC3ADFEEB-R147-01.** MUST project only approved fields and validate UTF-8 boundaries before copying; compute or reserve bounded encoded length before materializing. A private payload MUST NOT be rendered and then truncated. Missing audience proof omits details. Equivalent approved inputs with different prohibited content yield equivalent output.

**TEST-EBABE1C8EB9CC3ADFEEB-R147-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R147-01).** Two 1000-byte private values differ in data and length. Under equal approved phase/class and denied private field, projected bytes and length equal. With a multibyte source, invalid midpoint offset is omitted; output never contains raw source.

**REQ-EBABE1C8EB9CC3ADFEEB-R147-02.** MUST keep presentation failures independent from owner outcome. If sink closes mid-projection, release only projection resources and report sink failure/omission; retry only the permitted projection under current audience, never rerun operation.

**TEST-EBABE1C8EB9CC3ADFEEB-R147-02 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R147-02).** Inject bounded sink failure after a verified committed operation and before complete diagnostic delivery. Independently verify one committed operation, dropped buffer, and no second full-looking message or dispatch.

### Applicability, inherited policy and residual decisions

Physical serialization and observability sinks belong to encoding/protocol/observability; the leaf produces safe bounded detail via caller-owned budget, not resource-crate dependency.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Approved structured field schema and adapter byte limits remain profile-specific; no raw SQL/SDL or credential rendering authorized.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 155 — G1-V semantic reconciliation

The G1-V projection permitted by 87 is class and named phase only, plus a sanitized correlation value only under independently supplied explicit policy. In absence of that policy omit correlation. Optional source byte ranges, payload fragments, descriptor identities, row or receipt existence and protected field information do not belong to this local projection. A budget failure may omit optional detail but must not recategorize or modify the authoritative typed operation disposition. This does not impose a new external serialized representation or change other qualified projection profiles.

Controlling design references: [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [error_context.contract.md](error_context.contract.md) · [error_code.contract.md](error_code.contract.md) · [result.contract.md](result.contract.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R155-01.** Without explicit G1-V correlation policy, diagnostic projection MUST contain only allowed class and named phase and exclude source coordinates or protected metadata regardless of input length/content.

**TEST-EBABE1C8EB9CC3ADFEEB-R155-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R155-01).** NotRun: Construct two denied local requests with identical approved stage/class, embedded differing protected row identifiers and different source-byte-range lengths. With no correlation policy, compare structured projected fields: class and phase equal, neither identifiers, ranges, counts nor correlation present; decoder and owner work spies remain zero.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R161-01.** Diagnostics MUST emit only authorized scope and accepted phase/class; no tentative reservation ID, path text, or inferred terminal outcome on an ambiguous reservation.

**TEST-EBABE1C8EB9CC3ADFEEB-R161-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R161-01).** NotRun: Present a synthetic ambiguous provider receipt containing tentative ID and private path to an ordinary output sink; omit both and keep unknown distinct from no submission.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R162-01.** MUST suppress later record identity/existence and out-of-scope cursor data on historical responses and diagnostic surfaces, including on required suffix verification failure. Restricted verification may classify failure without exposing which later reservation/receipt caused it.

**TEST-EBABE1C8EB9CC3ADFEEB-R162-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R162-01).** NotRun: With a target at reservation 2, corrupt a later sealed member; ordinary output contains no later ID, ordinal, count, result code or indication that a reserve or receipt specifically exists, and no target is published.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 176 — Real-source qualification boundary for U1-H

Separate Refused admission, Unsupported capability/profile, definitively observed Invalid structure, Indeterminate observation/closure, and local delivery failure. Expose only stable redacted stage/reason summaries under policy, no original native paths, raw names, expected IDs, payloads or underlying driver message. An unresolved cleanup obligation can accompany evidence refusal without converting unseen data into Invalid.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R176-01.** The diagnostic boundary MUST not conflate incomplete source evidence with observed invalid data, and must never preserve raw host path or object payload in default reports.

**TEST-EBABE1C8EB9CC3ADFEEB-R176-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R176-01).** Inject an incomplete source closure with an underlying diagnostic containing a synthetic path label; report only local phase and reason class, retain no raw label.


## Revision 182 — U1-F exact per-file implementation handoff

R176-01 already separates incomplete evidence from invalid input. Reuse only bounded allowlisted phase and disposition to describe the distinction; keep digest, path, identity, role-specific payload and exact source range out of ordinary reports.

Controlling design references: [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [error_context.contract.md](error_context.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R182-01.** Default diagnostic projection MUST suppress private evidence before rendering or allocating variable detail and MUST NOT turn an incomplete observation into observed malformed input.

**TEST-EBABE1C8EB9CC3ADFEEB-R182-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R182-01).** A synthetic interrupted fixture carries private member details and a cause with oversized display text. Render bounded Indeterminate without those fields, no string materialization from source; verify a fully observed malformed sibling still gives separated Invalid.


## Revision 183 — U1-F deterministic structural decision order

Default reports project only redacted phase and allowed disposition. No guessed unsupported kind when type/extent could not be observed, no unknown profile body content, no raw selector strings or expected roles. Namespace observations kept before enumeration closure are private evidence only; report incomplete rather than prematurely leaking a duplicate.

Controlling design references: [manifest.contract.md](../../samueldb-archive-format/src/ap1/manifest.contract.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [error_code.contract.md](error_code.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R183-01.** Diagnostic output MUST use only reached, disclosable phase facts and never materialize a rejected selector or role string in default U1-F reports.

**TEST-EBABE1C8EB9CC3ADFEEB-R183-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R183-01).** P-02 reports unsupported edition and phase only; no arbitrary selector/body text while P-07 reports incomplete observation without a syntactic failure claim.


## Revision 184 — U1-F terminal arbitration and cleanup evidence

Project only the admitted caller-visible disposition. Independently witnessed private candidate or reached facts differ from the winning terminal selection and later delivery. Cancellation must not disclose discarded candidate details. The absence of a sink event is not proof of termination or refusal. No stable status codes or serialized record format are introduced.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [error_code.contract.md](error_code.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R184-01.** Diagnostic MUST NOT project a canceled candidate or unseen terminal or delivery facts as a final observed result.

**TEST-EBABE1C8EB9CC3ADFEEB-R184-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R184-01).** T-03 vs T-07: canceled malformed candidate versus interrupted collection with no observed winner; neither publishes an archive verdict.


## Revision 191 — Q0-ORDER1 consolidated design review and evidence crosswalk

For Q0-ORDER1 use only inherited owner-defined G1-V/Q0 error vocabulary. Profile/type/authority refusal precedes scan by existing admission rules, and original source validation precedes ranking on that source. Capacity or work refusal remains refusal, not an inferred comparison or ordinary empty success. Errors attributable to reached phases retain their owner disposition; avoid sorting labels or overwriting a known observation merely because later cleanup remains unconfirmed. Keep semantic refusal, custody pending and caller-visible delivery distinct. Emit no hidden key, ordinal, private allocation identity, raw row or policy generation where not independently authorized. No new stable status codes, telemetry fields or serialized error format assigned.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-EBABE1C8EB9CC3ADFEEB-R191-01.** Ordered query diagnostics MUST preserve reached owner refusal and report cleanup separately without disclosing hidden rank input.

**TEST-EBABE1C8EB9CC3ADFEEB-R191-01 (NotRun; verifies REQ-EBABE1C8EB9CC3ADFEEB-R191-01).** O-51: comparison work denied and disposal still pending; no guessed order, no hidden key, no ordinary empty success and no false cleanup acknowledgment.
