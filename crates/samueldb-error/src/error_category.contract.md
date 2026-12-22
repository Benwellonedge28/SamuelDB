---
document_id: "SDB-DOC-C6D09394C5D02B8EABC4"
title: "Rust contract: crates/samueldb-error/src/error_category.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 182
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-error/src/error_category.rs"
contract_level: 4
design_path: "crates/samueldb-error/src/error_category.contract.md"
implementation_path: "crates/samueldb-error/src/error_category.rs"
parent_contract: "docs/implementation/crates/error.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C6D09394C5D02B8EABC4-813FFB0E44","REQ-C6D09394C5D02B8EABC4-6D2BA34116","REQ-C6D09394C5D02B8EABC4-R147-01","REQ-C6D09394C5D02B8EABC4-R147-02","REQ-C6D09394C5D02B8EABC4-R156-01","REQ-C6D09394C5D02B8EABC4-R182-01"]
test_ids: ["TEST-C6D09394C5D02B8EABC4-A2E94225D0","TEST-C6D09394C5D02B8EABC4-1559B87472","TEST-C6D09394C5D02B8EABC4-988B5DEC8E","TEST-C6D09394C5D02B8EABC4-R147-01","TEST-C6D09394C5D02B8EABC4-R147-02","TEST-C6D09394C5D02B8EABC4-R156-01","TEST-C6D09394C5D02B8EABC4-R182-01"]
referenced_requirement_ids: ["F04"]
prior_document_sha256: "9473d3a63233083a180525435d0f2ffa64a6e55a61f3b8f3f428baa1b11c4bb9"
source_revision: "Rev145"
coverage_status: "U1-F source owner handoff; proposed scope only, no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ee4fc2e3ab1814ef3edbb0188eb83e0642bb044f1ccde03781f5d8d3340ca11d"
paired_requirement_tests: [{"requirement":"REQ-C6D09394C5D02B8EABC4-R147-01","test":"TEST-C6D09394C5D02B8EABC4-R147-01","status":"NotRun"},{"requirement":"REQ-C6D09394C5D02B8EABC4-R147-02","test":"TEST-C6D09394C5D02B8EABC4-R147-02","status":"NotRun"},{"requirement":"REQ-C6D09394C5D02B8EABC4-R156-01","test":"TEST-C6D09394C5D02B8EABC4-R156-01","status":"NotRun"},{"requirement":"REQ-C6D09394C5D02B8EABC4-R182-01","test":"TEST-C6D09394C5D02B8EABC4-R182-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-error/src/error_category.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-error/src/error_category.rs` · **Owner:** [error authority](../../../docs/implementation/crates/error.md) · **Origin:** Pinned blueprint.  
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

Derive categories from authoritative phase and cause, not display text. The category is for grouping and does not replace the retry discipline or disposition; resource refusal before admission and resource failure during an unresolved submission can share a category without sharing a retry action. Verify telemetry truncation cannot alter disposition.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ClassifyFailure(checked owner phase, exact failure domain, known terminal evidence) → existing stable category.** Match definitive disposition before local delivery state, then use the versioned category registry. A pre-dispatch invalid value maps deterministically to input refusal; the same socket symptom after dispatch without terminal evidence remains unresolved, not validation failure. Category choice has no retry or mutation side effect.

## Paired interface R092 · R06

[Integration rule R06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r06) · [Counterpart](../../../crates/samueldb-transaction/src/deadlock.contract.md).

R06 consumer of transaction/src/deadlock: group conflict, stale proposal, cancellation and authoritative abort without overwriting exact known disposition. An internal cycle observation cannot produce safe retry advice for a request with unresolved effect. Verify late obsolete proposal never emits a terminal abort while confirmed authority outcome remains separately reportable.

## Paired interface R093 · U02

[Integration rule U02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u02) · [Counterpart](../../../crates/samueldb-error/src/error_code.contract.md).

**U02 producer → Error Code (crates/samueldb-error/src/error_code.rs).** Derive inert outcome category from exact owner stage and validated decision evidence; attach no raw user text. An interrupted response lacking terminal evidence remains unresolved, not canceled/before-effect. Dispose temporary classification inputs after selecting a category.

## Implementation acceptance R097-OPS-07

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D07.** Same transport close occurs pre-dispatch and after a write was admitted with unknown decision; only verified absence of dispatch supports the first's definitive no-effect category. Post-dispatch remains unresolved, and a separate known-abort fixture maps to its registered different category. Categorization performs zero retries.

## End-to-end schedule R102-O02-3

[Implementation schedule O02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o02) · [Step 1](../../../crates/samueldb-server/src/lib.contract.md#end-to-end-schedule-r102-o02-1) · [Step 2](../../../crates/samueldb-server/src/server.contract.md#end-to-end-schedule-r102-o02-2). Documentary acceptance only; not executed.

**O02 · Separate lifecycle failures.** Report no-dispatch for a request refused before route acquisition; an earlier admitted write whose response was lost through drain cannot use the same definitive category without authoritative evidence. Two closures with identical local transport symptoms therefore compare differently. Category projection closes diagnostic lease and performs zero retries.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Category phase sign-off.** Compare actual admission counters for pre-route refusal and accepted-write delivery interruption carrying same local transport symptom. Classifier may assert noneffect only where no dispatch is proved; independent owner evidence determines committed/aborted versus unknown. Assert zero additional execution and detached diagnostic resources on both paths.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Classify by existing typed phase, failure domain and checked authority disposition before mapping actual codes. Give inert category to scoped projection only, retaining decisive noneffect versus terminal and unresolved distinctions. Unknown stage/evidence blocks stronger classification; same transport symptom may not erase disposition or generate a new retry.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Use known pre-dispatch refusal only when the admitting owner proves no handoff; same local symptom after dispatch stays unresolved absent decision. Category failure retains prior checked evidence and frees diagnostic state, not a synthetic terminal type. Corrected projection/lookup may retry; fresh operation is not authorized by code alone.

## Master clause reconciliation R120 M24-012

[Pinned master clause M24-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1150-L1150) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m24-012). Reviewed-partial; design only, runtime NotRun.

Count classified errors under existing bounded semantic category and observed phase, not exception text, secret inputs or caller-controlled labels. Local delivery failure with known approved commit increments the relevant delivery category, not abort count; unresolved post-dispatch is distinct from both. Report scope/telemetry resets explicitly rather than deriving an authoritative success/abort total from available sampled categories.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Typed failure partitions are required in first G1-V scope; remote/durable categories need their own owner evidence and admitted transport. Verify actual pre-owner vs post-dispatch phase controls, including no owner route when admission fails. If lacking evidence never certify noneffect/abort; requalify whenever a profile widens possible effect or retry promises.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Dependency-free error category must work on caller-supplied checked stage/disposition facts, not consult protocol, CLI or owner ledger imports to infer effect. If authority evidence is absent, preserve unresolved/unsupported as applicable. Categorizing local failure neither authorizes retry nor changes decision state.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Phase evidence worksheet.** Reproduce same local close symptom before dispatch and after admitted owner operation with no observed decision. Separate admission counters establish category oracle: no dispatch is known noneffect; after dispatch remains unresolved. Add verified owner-terminal comparison without altering report scope. Retain projected categories and real dispatch/decision counters, treating lost output as independent evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-error/src/error_category.rs | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| REQ-C6D09394C5D02B8EABC4-813FFB0E44 | 12 | requirement_group |
| REQ-C6D09394C5D02B8EABC4-6D2BA34116 | 17 | requirement_group |
| TEST-C6D09394C5D02B8EABC4-A2E94225D0 | 22 | evidence_group |
| TEST-C6D09394C5D02B8EABC4-1559B87472 | 61 | evidence_group |
| TEST-C6D09394C5D02B8EABC4-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: checked phase, exact failure domain and owner disposition. Output: stable grouping category, not a receipt or retry directive.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/error.md) · [error_code boundary](error_code.contract.md) · [error boundary](error.contract.md) · [result boundary](result.contract.md).

### Normative behaviour and paired acceptance

**REQ-C6D09394C5D02B8EABC4-R147-01.** MUST classify from cause/phase/evidence, never display string. Separate validation, numeric, resource, conflict, access and persistence classes using the existing 02 authority; terminal state is orthogonal. Unknown effect after admitted handoff may coexist with a local resource/transport cause.

**TEST-C6D09394C5D02B8EABC4-R147-01 (NotRun; verifies REQ-C6D09394C5D02B8EABC4-R147-01).** Compare same timeout text at pre-dispatch and after dispatch without evidence; observe same cause group when applicable but different proven dispositions. Changing text cannot change group. Neither point may emit a committed receipt.

**REQ-C6D09394C5D02B8EABC4-R147-02.** MUST preserve prior checked disposition when a category is unsupported or ambiguous; choose no unqualified fallback. Consumers must evaluate retry using disposition and profile, not the category itself.

**TEST-C6D09394C5D02B8EABC4-R147-02 (NotRun; verifies REQ-C6D09394C5D02B8EABC4-R147-02).** Inject an unsupported cause mapping for a verified committed operation, then try a category-only retry. Projection refuses/omits unsupported grouping without changing commit evidence; retry denied unless exact owner proof separately permits.

### Applicability, inherited policy and residual decisions

No persistent state, network scheduling, concurrency arbitration or authorization changes: immutable classification only.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Explicit category-to-code table must be reviewed with the owning error-code contract; labels in this file do not allocate new stable wire identifiers.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 156 — G1-V semantic reconciliation

The native first-profile grouping is fixed by this local code mapping, not display or serialized ordinal: Access = Denied; Capability = Unsupported; Resource = ResourceExhausted/Deadline/Expired/Cancelled; Contention = Busy/StaleCursor/Serialization; Validation = InvalidValue/Constraint/DuplicateIdentity; Numeric = Inexact/NonTerminating (InvalidValue with typed numeric reason still preserves Validation code/group); Availability = Unavailable/Corrupt. Expired means admitted transaction/handle age under otherwise known authorized scope; closed or foreign opaque handle stays Denied. Unavailable covers invalid injected clock or fenced inconsistent host availability; Corrupt is reserved for independently proved invalid local invariant, not inferred from an unknown or refused allocation. Numeric subtype remains typed eligible reason independent of category. Category is derived from code, not separately mutable. No future wire category or numeric mapping allocated; no persistence/unknown-effect resolution category asserted for ordinary G1-V calls. Advice for normal local errors uses Never except NewTx when a fresh authorized transaction is explicitly permitted by owner (Busy, expiry, conflict or canceled transaction after confirmed no publication). No automatic retry, and same live valid writer may stage again only under owning stage-failure contract with new operation admission.

Controlling design references: [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [error_code.contract.md](error_code.contract.md) · [error.contract.md](error.contract.md).

**REQ-C6D09394C5D02B8EABC4-R156-01.** Native category MUST be derived deterministically from the selected native code and retain structured cause without granting retry.

**TEST-C6D09394C5D02B8EABC4-R156-01 (NotRun; verifies REQ-C6D09394C5D02B8EABC4-R156-01).** NotRun: Construct approved InvalidValue/division_by_zero and ResourceExhausted/checked bound overflow under same approved phase; verify Validation versus Resource groups and retained internal typed causes, with public diagnostic projection limited to class and phase. Render localized messages twice, mapping unchanged; request automatic retry from category alone, no dispatch.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 182 — U1-F exact per-file implementation handoff

R147-02 forbids deriving disposition from category alone. Category groups descriptive cause signals only, so outer build qualification and core verification remain separate.

Controlling design references: [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [error.contract.md](error.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C6D09394C5D02B8EABC4-R182-01.** Category projection MUST leave prior verified disposition and scope unchanged; a resource, configuration or sink category alone MUST NOT map to a new verifier verdict or release result.

**TEST-C6D09394C5D02B8EABC4-R182-01 (NotRun; verifies REQ-C6D09394C5D02B8EABC4-R182-01).** Attach the same resource category to a refused pre-verification grant and a failed post-settlement sink. First remains Indeterminate only if the verifier reached an eligible attempt; second preserves the settled structural fact with delivery failure separately.
