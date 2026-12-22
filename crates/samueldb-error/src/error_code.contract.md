---
document_id: "SDB-DOC-5EF8ED8F8EB4AB05C1D5"
title: "Rust contract: crates/samueldb-error/src/error_code.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 183
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-error/src/error_code.rs"
contract_level: 4
design_path: "crates/samueldb-error/src/error_code.contract.md"
implementation_path: "crates/samueldb-error/src/error_code.rs"
parent_contract: "docs/implementation/crates/error.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5EF8ED8F8EB4AB05C1D5-813FFB0E44","REQ-5EF8ED8F8EB4AB05C1D5-6D2BA34116","REQ-5EF8ED8F8EB4AB05C1D5-R147-01","REQ-5EF8ED8F8EB4AB05C1D5-R147-02","REQ-5EF8ED8F8EB4AB05C1D5-R156-01","REQ-5EF8ED8F8EB4AB05C1D5-R156-02","REQ-5EF8ED8F8EB4AB05C1D5-R156-03","REQ-5EF8ED8F8EB4AB05C1D5-R157-01","REQ-5EF8ED8F8EB4AB05C1D5-R157-02","REQ-5EF8ED8F8EB4AB05C1D5-R182-01","REQ-5EF8ED8F8EB4AB05C1D5-R183-01"]
test_ids: ["TEST-5EF8ED8F8EB4AB05C1D5-A2E94225D0","TEST-5EF8ED8F8EB4AB05C1D5-1559B87472","TEST-5EF8ED8F8EB4AB05C1D5-462CB555EF","TEST-5EF8ED8F8EB4AB05C1D5-R147-01","TEST-5EF8ED8F8EB4AB05C1D5-R147-02","TEST-5EF8ED8F8EB4AB05C1D5-R156-01","TEST-5EF8ED8F8EB4AB05C1D5-R156-02","TEST-5EF8ED8F8EB4AB05C1D5-R156-03","TEST-5EF8ED8F8EB4AB05C1D5-R157-01","TEST-5EF8ED8F8EB4AB05C1D5-R157-02","TEST-5EF8ED8F8EB4AB05C1D5-R182-01","TEST-5EF8ED8F8EB4AB05C1D5-R183-01"]
referenced_requirement_ids: ["F04","P099"]
prior_document_sha256: "bce877f1abfb7993fb52cfacf084363da30a01e20fb9f90bc74e77455b1209e5"
source_revision: "Rev145"
coverage_status: "U1-F structural decision order design; no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "639a6b87ca82bae4ed355bd5e7315f1d9ef15781f980dde7b101b108881b24cb"
paired_requirement_tests: [{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R147-01","test":"TEST-5EF8ED8F8EB4AB05C1D5-R147-01","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R147-02","test":"TEST-5EF8ED8F8EB4AB05C1D5-R147-02","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R156-01","test":"TEST-5EF8ED8F8EB4AB05C1D5-R156-01","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R156-02","test":"TEST-5EF8ED8F8EB4AB05C1D5-R156-02","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R156-03","test":"TEST-5EF8ED8F8EB4AB05C1D5-R156-03","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R157-01","test":"TEST-5EF8ED8F8EB4AB05C1D5-R157-01","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R157-02","test":"TEST-5EF8ED8F8EB4AB05C1D5-R157-02","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R182-01","test":"TEST-5EF8ED8F8EB4AB05C1D5-R182-01","status":"NotRun"},{"requirement":"REQ-5EF8ED8F8EB4AB05C1D5-R183-01","test":"TEST-5EF8ED8F8EB4AB05C1D5-R183-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-error/src/error_code.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-error/src/error_code.rs` · **Owner:** [error authority](../../../docs/implementation/crates/error.md) · **Origin:** Pinned blueprint.  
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

Keep externally published codes stable across display changes; do not recycle a retired code with different meaning or collapse unknown recognized-envelope codes into success. Cross-edition adapters preserve safe unknown disposition or reject the envelope per profile. Test that two localization variants of the same typed refusal emit the same code.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-028](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-028), [M05-037](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-037), [M05-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-038).

Classify denied, unsupported, exhaustion, unresolved delivery and authoritative terminal disposition using typed phase evidence. A proposed provider without durable barrier may report visible volatile completion only when the original request explicitly admits it. A timeout or resource exhaustion after possible handoff is not proof of rollback and cannot carry invented commit success.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: typed phase and evidence, not text, from owner. Output: stable public class and allowed advice. Handle/scope errors take precedence over protected payload; observable boundary shape and resource gates precede privileged content validation. After publication prefer proved terminal evidence over local delivery failure. Test identical timeout before admission versus after D1C append attempt, with the latter unresolved if no authoritative receipt.

## Paired interface R093 · U02

[Integration rule U02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u02) · [Counterpart](../../../crates/samueldb-error/src/error_category.contract.md).

**U02 consumer ← Error Category (crates/samueldb-error/src/error_category.rs).** Map only the approved category and registered error domain to a stable code under the selected projection version. Collisions or missing required version mappings refuse projection; never generate an alias to a definitive abort. No code itself confers authority to retry or proves a terminal outcome.

## Implementation acceptance R097-OPS-08

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D08.** Select a registry version where input-invalid and decision-unresolved have distinct representations; preserve both across repeated projection. Unknown required category/table version yields refusal, not an alias to either accepted code. No projection can attach retry advice permitting a fresh write solely from a code.

## End-to-end schedule R101-O04-3

[Implementation schedule O04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o04) · [Step 1](../../../crates/samueldb-error/src/error_context.contract.md#end-to-end-schedule-r101-o04-1) · [Step 2](../../../crates/samueldb-error/src/diagnostic.contract.md#end-to-end-schedule-r101-o04-2). Documentary acceptance only; not executed.

**O04 · Keep exact class.** Pair safe diagnostic with previously checked authoritative category and select exact existing projection. Unknown or unsupported output version does not invent a code or reinterpret refusal as certified abort. Missing owner evidence after dispatch stays indeterminate; release context refs, no retry performed.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Projection-code sign-off.** Check decoder/renderer output against independent expected mapping for exact qualified projection version. Unknown required enum or unsupported mapping must refuse representation, never map to known no-dispatch or success. Capture raw permissible output and retry flag, and prove no dispatch or inferred result in the projection path.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Accept already classified profile-owned category, selected registered projection version and permitted detail; supply inert typed code to wire/CLI adapter without stage inference. Unsupported critical projection fails rather than inventing a code or success. No mapping grants a receipt, activity scope or permission to reexecute.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported required mapping or conflicting projection version does not invent code, fallback to generic noneffect or alter known owner decision. Dispose bounded representation and return governed unsupported outcome. Retry projection with explicitly qualified version and current disclosure, without reexecuting operation to derive a different status or treating code as a receipt.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/error.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Treat public numeric/text code mappings as versioned projections over existing categories and supported outcome evidence. Unsupported version, unknown required class or unrepresentable private reason must not borrow the code for a different terminal disposition. A registry lookup is inert; codes cannot manufacture retry authority, confirm cancellation or prove server-side effects.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Existing stable code mapping applies only where versioned projection is separately verified; optional wire and CLI consumers cannot inherit G1-V representation by matching names. Compare external expected encodings and unknown-required refusal. Keep unsupported versions disabled and return explicit local projection failure, not generic success/rollback; requalify exact changed mappings.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** The dependency-free error crate owns stable code/class projection, not wire session, CLI exit execution or transaction resolution. Those owners consume inert codes and separately supply evidence. Missing version mapping refuses exact projection rather than importing protocol/CLI or inventing a terminal disposition to preserve adapter output.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Versioned error-code worksheet.** Compare exact typed projection from two distinct known categories against independently selected registered code-profile table, including unsupported version variant. Refused mapping never aliases to success or definitively absent effect. Record table revision, encoded safe output and independent zero owner invocation during classification failures.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-009

**Scalar stage error order.**

- **Input and exact expected result:** After scope admission compare three independent paths: a structurally complete valid wide value under too-low budget; a received zero denominator observed under adequate budget; and a malformed inner value never reached because outer work budget is exhausted. Only the observed arithmetic-domain case is InvalidValue; resource refusals do not certify uninspected contents.
- **Scope, failure and reviewer evidence:** Retain sanitized phase and error class with no numeric payload in public diagnostics. A later higher-budget successful parse does not reclassify the earlier refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L77: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-error/src/error_code.rs | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5EF8ED8F8EB4AB05C1D5-813FFB0E44 | 12 | requirement_group |
| REQ-5EF8ED8F8EB4AB05C1D5-6D2BA34116 | 17 | requirement_group |
| TEST-5EF8ED8F8EB4AB05C1D5-A2E94225D0 | 22 | evidence_group |
| TEST-5EF8ED8F8EB4AB05C1D5-1559B87472 | 61 | evidence_group |
| TEST-5EF8ED8F8EB4AB05C1D5-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: owner-supplied cause/phase and selected supported projection version. Output: stable named code and safe structured reason, or explicit unsupported projection. Numeric code values and wire IDs remain with qualified versioned protocol.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/error.md) · [error_category boundary](error_category.contract.md) · [error boundary](error.contract.md) · [result boundary](result.contract.md).

### Normative behaviour and paired acceptance

**REQ-5EF8ED8F8EB4AB05C1D5-R147-01.** MUST apply the G1-V precedence of handle/scope/profile, observable envelope and reserve, typed validation/domain, then publication. A rejected protected handle MUST NOT inspect inner bytes. For exact numeric divide by zero use InvalidValue with reason division_by_zero, not an independently allocated DivisionByZero transport code.

**TEST-5EF8ED8F8EB4AB05C1D5-R147-01 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R147-01).** Feed a denied handle and malformed inner numeric payload: deny without reading the payload. Compare valid authorized operands 3/0 to the previously frozen numeric reconciliation: InvalidValue plus division_by_zero; no success or independent numeric top-level code.

**REQ-5EF8ED8F8EB4AB05C1D5-R147-02.** MUST compare code identity independently of text or localization and refuse absent required version mapping. Valid authorized input blocked by budget is ResourceExhausted in G1-V, not InvalidValue based solely on size; unresolved disposition remains unresolved regardless of code projection.

**TEST-5EF8ED8F8EB4AB05C1D5-R147-02 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R147-02).** Project equivalent typed failures under two localized messages; code and reason equal. Try unsupported projection version and over-budget valid payload: refusal/ResourceExhausted respectively, no accidental success/no-effect claim.

### Applicability, inherited policy and residual decisions

Wire serialization belongs to encoding/protocol; code selection is pure, no persistent registry mutation or transport retry.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Numeric/octet code registry and external compatibility versions remain separately versioned; do not introduce new code values in this document.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 156 — G1-V semantic reconciliation

Approved G1-V native typed code selection. Use Rust enum names without assigned integer discriminants or serialization: Denied, Unsupported, Unavailable, Cancelled, Deadline, Expired, ResourceExhausted, InvalidValue, Inexact, NonTerminating, Busy, StaleCursor, Serialization, Constraint, DuplicateIdentity, Corrupt. No general UnknownOutcome/Resolve endpoint is activated here; durability-specific families and wire/code projections remain separately gated. The first-build ordered checks use the evidence observed at one designated safe checkpoint: (1) opaque handle validity/current scoped membership, then scope/action, then required profile. Unrecognized, closed-incarnation or wrong-scope opaque handles use nondisclosing Denied; do not probe object existence or return profile facts. An active authorized handle with unsupported required profile yields Unsupported. (2) On admitted scope validate monotonic clock evidence, then explicit cancellation, then expired admitted lifetime, then elapsed operation deadline; invalid clock fences affected work as Unavailable. Denied/Unsupported precede these checks. Cancellation checked at a safe checkpoint precedes deadline when both flags are observed there; previously selected terminal result is never reclassified by a later signal. Check available bounded header-inspection work before reading the prefix: absent grant yields ResourceExhausted without inner validity inference. A complete charged observable header with proven malformed/nonminimal grammar or declared extent larger than actual available authorized frame is InvalidValue before body reserve, even if body quota is also insufficient. A complete structurally valid extent that exceeds body grant is ResourceExhausted. No semantic verdict about uninspected bytes. (3) Validate materialized typed data and operation rules under admitted grant. Exact proven division by zero is InvalidValue with numeric reason division_by_zero, not independent wire code; Inexact and NonTerminating retain specified semantics. Busy is authorized exclusive-writer contention; a previously valid same-incarnation/same-transaction cursor invalidated by a successful overlay mutation uses StaleCursor after authorized scope proof. Expected catalog/version conflicts use Serialization where already a proved conflict, not foreign-handle existence disclosure. A known terminal/closed state may be surfaced only where the owning operation contract explicitly allows the already authorized caller to observe that state; never use a closed or foreign handle to discover protected existence. (4) At final publication boundary revalidate scope/writer/grant and cancellation/deadline in the same pre-switch order. A known successful root switch yields the existing CommittedVolatile result even if later cancellation or presentation fails. No code alone grants retry or implies effect. Codes are native identifiers only, future wire strings or numeric values remain undecided.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [error_category.contract.md](error_category.contract.md) · [result.contract.md](result.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [decoder.contract.md](../../samueldb-encoding/src/decoder.contract.md).

**REQ-5EF8ED8F8EB4AB05C1D5-R156-01.** At a G1-V safe checkpoint simultaneous refusals MUST obey the native priority specified above without accessing protected payload on denied scope or inventing inner error causes.

**TEST-5EF8ED8F8EB4AB05C1D5-R156-01 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R156-01).** NotRun: Combine foreign handle, unsupported required profile, cancelled flag, expired deadline and malformed frame; expect Denied with zero payload/provider/hold events. With authorized scope but unsupported profile expect Unsupported even when cancelled. With supported scope, valid clock and cancellation/deadline together expect Cancelled. With valid authorized complete header declaring extent larger than known actual frame, sufficient prefix work and insufficient body hold expect InvalidValue; with no prefix allowance expect ResourceExhausted and zero inspected prefix bytes. No scope-specific private fields in any denial.

**REQ-5EF8ED8F8EB4AB05C1D5-R156-02.** Final publication MUST preserve its proved CommittedVolatile outcome independently of later cancellation or an unrelated error projection failure.

**TEST-5EF8ED8F8EB4AB05C1D5-R156-02 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R156-02).** NotRun: Stage one valid write, inject cancellation immediately before check and assert Cancelled, old root and no commit; repeat with cancel immediately after actual switch and diagnostic sink failure, independently assert one new root and CommittedVolatile, no durable receipt/Resolve capability or redispatch.

**REQ-5EF8ED8F8EB4AB05C1D5-R156-03.** Same-scope known stale overlay cursor MUST return StaleCursor only after opaque transaction and incarnation authorization; mismatched scope MUST return nondisclosing Denied.

**TEST-5EF8ED8F8EB4AB05C1D5-R156-03 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R156-03).** NotRun: Admit writer W1 with a valid scan cursor at overlay generation 7 and successfully stage mutation raising generation to 8. Resume W1 cursor with valid scope: observe StaleCursor and no rows. Separately present same cursor from W2 or new incarnation: Denied, no cursor generation details or owner read.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

R156 ordinary operation precedence applies before data admission, not to invent a second permission gate for the exact owner-bound internal cleanup capability. Public operation on stale/closed/wrong-incarnation handle remains nondisclosing Denied; a pre-existing owner-only CleanupPermit may detach/drain only the exact previously owned lease after closure, expiry or cancellation, through proof of its own identity. Cleanup may not read or disclose data, open another handle, mutate live root, assign a new grant or return a terminal business decision. If ownership or release evidence is missing, fence Unavailable and retain actual unresolved charge; do not issue Denied as if no earlier owner cleanup remained. The cleanup-specific proof comes from the existing core/provider owner, not a copied stale public handle.

For CV1 exact enclosing single frame, charged proved canonical prefix with declared length smaller than remaining outer-body extent also proves trailing bytes and InvalidValue, not ResourceExhausted even if the body materialization grant is insufficient. Nested child framing may occupy a proper prefix when parent grammar requires it; do not reject by outer-frame rule at a nested boundary. A grant insufficient to inspect the prefix still proves no inner validity. This is the already approved decoder R156 precedence, not another numeric rule.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [decoder.contract.md](../../samueldb-encoding/src/decoder.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-5EF8ED8F8EB4AB05C1D5-R157-01.** Ordinary scope refusal MUST remain separate from internal exact-owner cleanup authorization after handle closure; only the latter may drain an already owned lease without exposing data or new admission.

**TEST-5EF8ED8F8EB4AB05C1D5-R157-01 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R157-01).** NotRun — Close A with paused borrowed page; user attempts Get through stale token and receives Denied, while matching internal cleanup disposes A page and returns its charge once. A forged cleanup token with A ordinal under fresh B is inert.

**REQ-5EF8ED8F8EB4AB05C1D5-R157-02.** Error selection MUST report proved extra top-level frame bytes as InvalidValue after charged canonical prefix, independently of unavailable body grant; nested child prefix rule remains governed by enclosing grammar.

**TEST-5EF8ED8F8EB4AB05C1D5-R157-02 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R157-02).** NotRun — An admitted outer frame declares length one but has two body bytes and zero body allocation credit; prefix is readable and proves trailing byte, so InvalidValue. With prefix inspection grant missing, ResourceExhausted. Within a permitted multi-child enclosing frame, one-byte child may precede next child; no outer trailing refusal is synthesized.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 182 — U1-F exact per-file implementation handoff

R157-02 classifies observed trailing bytes in the named G1-V grammar; do not import that profile’s precedence wholesale into U1-F. No new codes.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [error_category.contract.md](error_category.contract.md) · [member.contract.md](../../samueldb-archive-format/src/ap1/member.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5EF8ED8F8EB4AB05C1D5-R182-01.** For U1-F existing selected vocabulary MUST distinguish recognized unsupported mode, proved invalid input, and unavailable decisive evidence; use the first conclusively established phase under its owner rule, never guess based on bytes it could not inspect.

**TEST-5EF8ED8F8EB4AB05C1D5-R182-01 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R182-01).** Observe complete foreign version => Unsupported; exact selected version with proved trailing byte => Invalid; stop before verifying extent => Indeterminate. Credential, build authorisation or process exit mapping is unchanged.


## Revision 183 — U1-F deterministic structural decision order

Use existing conceptual U1-F dispositions without adding stable codes: display Refused for unmet independent authority/binding, Unsupported for confirmed unsupported format/capability at the applicable phase, Invalid only at a reached conclusive structure stage, and Indeterminate when resource or evidence prevents decision. First completed authoritative stage controls rather than sorting free-form text labels.

Controlling design references: [manifest.contract.md](../../samueldb-archive-format/src/ap1/manifest.contract.md) · [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [diagnostic.contract.md](diagnostic.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5EF8ED8F8EB4AB05C1D5-R183-01.** Selected Error vocabulary MUST preserve the owner-established qualification stage and not flatten an independent scope mismatch into malformed archive evidence.

**TEST-5EF8ED8F8EB4AB05C1D5-R183-01 (NotRun; verifies REQ-5EF8ED8F8EB4AB05C1D5-R183-01).** Read P-05 and P-06 future trace side by side; known wrong selected field type stays Invalid, external scope/role disagreement stays request refusal.
