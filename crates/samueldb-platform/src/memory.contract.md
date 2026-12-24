---
document_id: "SDB-DOC-27B3D11B3D89C417DD7D"
title: "Rust contract: crates/samueldb-platform/src/memory.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 190
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/memory.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/memory.contract.md"
implementation_path: "crates/samueldb-platform/src/memory.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-27B3D11B3D89C417DD7D-813FFB0E44","REQ-27B3D11B3D89C417DD7D-6D2BA34116","REQ-27B3D11B3D89C417DD7D-R153-01","REQ-27B3D11B3D89C417DD7D-R153-02","REQ-27B3D11B3D89C417DD7D-R158-01","REQ-27B3D11B3D89C417DD7D-R158-02","REQ-27B3D11B3D89C417DD7D-R190-01"]
test_ids: ["TEST-27B3D11B3D89C417DD7D-A2E94225D0","TEST-27B3D11B3D89C417DD7D-55116AEEF9","TEST-27B3D11B3D89C417DD7D-83E15902D6","TEST-27B3D11B3D89C417DD7D-R153-01","TEST-27B3D11B3D89C417DD7D-R153-02","TEST-27B3D11B3D89C417DD7D-R158-01","TEST-27B3D11B3D89C417DD7D-R158-02","TEST-27B3D11B3D89C417DD7D-R190-01"]
referenced_requirement_ids: ["F03","F20","F50","F79"]
prior_document_sha256: "6af3b48c2f9c17c93833d8906c11cec881dd7e3d308dd982e97454c34a4475d1"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1f4d2ecacb1c2d98ef1834887806921a699beb3f57daef090f83a51d43e85013"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-27B3D11B3D89C417DD7D-813FFB0E44","REQ-27B3D11B3D89C417DD7D-6D2BA34116"],"dependency":["TEST-27B3D11B3D89C417DD7D-83E15902D6"],"verification":["TEST-27B3D11B3D89C417DD7D-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-27B3D11B3D89C417DD7D-R153-01","test":"TEST-27B3D11B3D89C417DD7D-R153-01","status":"NotRun"},{"requirement":"REQ-27B3D11B3D89C417DD7D-R153-02","test":"TEST-27B3D11B3D89C417DD7D-R153-02","status":"NotRun"},{"requirement":"REQ-27B3D11B3D89C417DD7D-R158-01","test":"TEST-27B3D11B3D89C417DD7D-R158-01","status":"NotRun"},{"requirement":"REQ-27B3D11B3D89C417DD7D-R158-02","test":"TEST-27B3D11B3D89C417DD7D-R158-02","status":"NotRun"},{"requirement":"REQ-27B3D11B3D89C417DD7D-R190-01","test":"TEST-27B3D11B3D89C417DD7D-R190-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-platform/src/memory.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/memory.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Tenant/profile grant, size/alignment and lifetime → safe bounded allocation, read handle or explicit Unsupported

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Checked arithmetic precedes admission; record ownership and pin immutable backing, refund once on failed/ended calls, and never emulate a mapped/persistent guarantee with RAM. Mmap and custom media need compliant safe APIs; no unsafe wrapper or native FFI.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ResourceExhausted; InvalidLayout; StaleHandle; Unsupported.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A request of 65 bytes with 64-byte grant allocates nothing; canceled granted allocation refunds once; mmap requirement without compliant safe API is refused.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Sealed profile wiring and provider boundaries (R080)

Distinguish allocation layout from the lifetime of initialized readable bytes. Check length arithmetic and alignment before charge, retain the charge while any qualified owned read view exists, and refund precisely once after the last owner releases. Test that releasing the allocating wrapper while a read pin exists does not make the capacity available again, and that an unsupported persistent-memory request does not return a RAM handle.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AcquireReadBuffer accepts exact bounded byte count and owner grant, returning initialized immutable backing and counted borrowers. Reserve accounted capacity before allocation, track initialized extent separately from capacity, and reject read past exact initialized bytes. Fixture allocate 64 and fill 8: only [0,8) is available; releasing original owner's reference with an authorized reader retains charge until reader ends. No persistent storage proof is implied.

## Paired interface R092 · R03

[Integration rule R03](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r03) · [Counterpart](../../../crates/samueldb-resource/src/backpressure.contract.md).

R03 producer for resource/src/backpressure: signal actual initialized capacity and retained borrower ownership; a storage allocation's nominal size is not available queue credit. Report release only after last scoped reader. Fixture two readers share buffer, first close leaves reservation charged, second returns exactly one allocation's credit.

## Implementation acceptance R096-ROOT-06

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C06. Reserve 64 bytes within budget 80 and initialize only first 8. Before granting read view, verify only range [0,8) can become readable. Between allocation and final publish, close the scope; no accessible view escapes, and memory is not reused until owned release. With existing two eligible retained readers, closing one never permits reuse or credit to another tenant.

## End-to-end schedule R102-S02-1

[Implementation schedule S02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s02) · [Step 2](../../../crates/samueldb-platform/src/memory_provider.contract.md#end-to-end-schedule-r102-s02-2) · [Step 3](../../../crates/samueldb-composition/src/ports/mod.contract.md#end-to-end-schedule-r102-s02-3). Documentary acceptance only; not executed.

S02 reservation phase 1: for an expressly volatile G1-V operation compute alignment/padding and full requested capacity with checked arithmetic, then obtain exact tenant/profile reservation. A grant with exactly enough charge supports one owned allocation candidate; one byte less refuses before acquisition. Hold reservation until transfer is accepted or conclusively refused; no mapped or persistent promise is inferred from sufficient RAM.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: instrument exact tenant, size/alignment calculation, counted borrow state and refund around budget boundary. Independent arithmetic oracle supplies valid aligned exact fit, last-byte shortage and overflow inputs, then delays a child loan after parent close. Overflow or shortage must grant no buffer; parent cancellation cannot refund before remaining borrower drains. Persistent/mapped request may not become RAM masquerading as requested mode.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

The resource owner supplies a tenant-scoped grant and the caller supplies checked size, alignment and requested memory mode. Validate arithmetic and reserve before allocation or handing an owned buffer to the caller. Overflow, shortage or unsupported persistent/mapped mode stops the transfer; borrow accounting retains the charge until the final outstanding child drains.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A correctly aligned allocation within the tenant's checked grant can transfer one owned buffer. Overflow, last-byte shortage or unsupported mapped/persistent mode yields no buffer, not a smaller or volatile substitute. Parent cancellation with a live child retains its charge until the final borrow drains. Retry only a newly admitted exact request after confirmed capacity release or acquisition.

## Master clause reconciliation R119 M30-004

[Pinned master clause M30-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1266-L1266) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m30-004). Reviewed-partial; design only, runtime NotRun.

Offer a bounded memory capability based on verified allocation semantics, checked alignment and configured allowance, not a claim of unlimited size. Reserve actual dimension requirements before allocation and preserve independent charges for held versus measured use. Unsupported memory layout or exhausted grants refuses without pretending durable storage or relaxing exact numeric meaning.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V's volatile memory boundary requires independent evidence of checked allocation size/alignment, configured grant and last-borrow retention. Allocation on overflow/shortage, premature refund or a false persistent guarantee blocks release. Refuse unavailable mode/shape instead of trimming data; requalify provider behavior and accounting before resuming admitted bounded allocation.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the allowed resource grant and error authority to check exact dimensions and alignment before allocating platform memory. Do not couple memory allocation to storage/durability providers or use borrowed memory as evidence of persistence. If reservation, extent or compatible mode cannot be established, refuse before transfer and retain outstanding-borrow charges until the last release.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H05: Request an admitted allocation within a byte grant and approved alignment, then request a layout beyond the same grant or with invalid alignment. External checked layout worksheet predicts refusal before provider allocation on invalid input. Retain requested/effective alignment and baseline/after budget without depending on arbitrary addresses.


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
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-27B3D11B3D89C417DD7D-813FFB0E44 | 12 | requirement_group |
| REQ-27B3D11B3D89C417DD7D-6D2BA34116 | 17 | requirement_group |
| TEST-27B3D11B3D89C417DD7D-A2E94225D0 | 22 | evidence_group |
| TEST-27B3D11B3D89C417DD7D-55116AEEF9 | 55 | evidence_group |
| TEST-27B3D11B3D89C417DD7D-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: AcquireReadBuffer accepts exact bounded byte count and owner grant, returning initialized immutable backing and counted borrowers. Reserve accounted capacity before allocation, track initialized extent separately from capacity, and reject read past exact initialized bytes. Fixture allocate 64 and fill 8: only [0,8) is available; releasing original owner's reference with an authorized reader retains charge until reader ends. No persistent storage proof is implied. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Checked arithmetic precedes admission; record ownership and pin immutable backing, refund once on failed/ended calls, and never emulate a mapped/persistent guarantee with RAM. Mmap and custom media need compliant safe APIs; no unsafe wrapper or native FFI.; existing IDs REQ-27B3D11B3D89C417DD7D-813FFB0E44, REQ-27B3D11B3D89C417DD7D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Use the allowed resource grant and error authority to check exact dimensions and alignment before allocating platform memory. Do not couple memory allocation to storage/durability providers or use borrowed memory as evidence of persistence. If reservation, extent or compatible mode cannot be established, refuse before transfer and retain outstanding-borrow charges until the last release.; existing IDs TEST-27B3D11B3D89C417DD7D-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A correctly aligned allocation within the tenant's checked grant can transfer one owned buffer. Overflow, last-byte shortage or unsupported mapped/persistent mode yields no buffer, not a smaller or volatile substitute. Parent cancellation with a live child retains its charge until the final borrow drains. Retry only a newly admitted exact request after confirmed capacity release or acquisition. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: R134-H05: Request an admitted allocation within a byte grant and approved alignment, then request a layout beyond the same grant or with invalid alignment. External checked layout worksheet predicts refusal before provider allocation on invalid input. Retain requested/effective alignment and baseline/after budget without depending on arbitrary addresses.; existing IDs TEST-27B3D11B3D89C417DD7D-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-27B3D11B3D89C417DD7D-813FFB0E44, REQ-27B3D11B3D89C417DD7D-6D2BA34116 and existing verification identifiers TEST-27B3D11B3D89C417DD7D-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped owner grant, checked layout and lifetime -> initialized bounded buffer/read lease with accounted ownership or refusal.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [memory_provider.contract.md](memory_provider.contract.md) · [provider.contract.md](provider.contract.md).

### Normative behaviour and paired acceptance

**REQ-27B3D11B3D89C417DD7D-R153-01.** Memory MUST account for alignment padding and checked layout overflow before allocation.

**TEST-27B3D11B3D89C417DD7D-R153-01 (NotRun; verifies REQ-27B3D11B3D89C417DD7D-R153-01).** NotRun: Request layout whose aligned extent exceeds representable size though payload count fits; require InvalidLayout/resource refusal and no allocation.

**REQ-27B3D11B3D89C417DD7D-R153-02.** Memory MUST hold backing/accounting until last admitted borrower releases and settle the reservation exactly once.

**TEST-27B3D11B3D89C417DD7D-R153-02 (NotRun; verifies REQ-27B3D11B3D89C417DD7D-R153-02).** NotRun: Grant buffer with two borrowers, cancel owner then release borrowers one by one; verify no premature release and one final refund.

### Applicability and remaining decisions

Memory owns leased backing only; no persistent mapping semantics or file spill authority.

**Open before D4:** Actual allocator limits, lease types and accounting evidence remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### G1-V checked layout and measured-capacity refusal

Validate requested supported safe layout and use checked padding, count×element-size and usize conversion before acquiring backing. Malformed/unsupported layout is InvalidValue or Unsupported as applicable to the native error precedence; an otherwise supported request whose checked extent cannot be represented or admitted returns ResourceExhausted, not a new InvalidLayout code. Use only safe standard allocation. Reserve conservative logical capacity under resource owner before allocation. If observable returned capacity exceeds the pre-held ticket, the private excess remains unqualified: do not expose buffer, do not adopt it into a larger grant, do not release held ticket while backing still exists. Record separate excess through resource accounting, dispose the private allocation, then release the original ticket exactly once or fence Unavailable if cleanup cannot be proved. A legal borrowed buffer remains charged until its final actual borrower drains.

Controlling design references: [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [memory_provider.contract.md](memory_provider.contract.md).

**REQ-27B3D11B3D89C417DD7D-R158-01.** MUST map native layout/extent failure using the existing G1-V code set and prevent allocation before invalid or unrepresentable input is refused.

**TEST-27B3D11B3D89C417DD7D-R158-01 (NotRun; verifies REQ-27B3D11B3D89C417DD7D-R158-01).** NotRun: request supported element layout with count×size overflowing u64/usize, require ResourceExhausted and zero allocator calls; independently pass invalid layout and require InvalidValue or Unsupported according to existing scope/profile gate, never invented InvalidLayout.

**REQ-27B3D11B3D89C417DD7D-R158-02.** MUST reject observed allocation capacity beyond its pre-held ticket, retaining charge until confirmed disposal without publication or grant widening.

**TEST-27B3D11B3D89C417DD7D-R158-02 (NotRun; verifies REQ-27B3D11B3D89C417DD7D-R158-02).** NotRun: hold 8 logical bytes, inject safe allocator return capacity 12, verify no handle, private excess 4, held 8 until disposal, then one refund; repeated cleanup cannot return another 8.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

The proposed ordered selection inherits the original G1-V measurable logical capacity definition, not physical RSS certification. Existing safe fallible collection allocation and actual returned measurement remain controlling. The subject requesting capacity must use checked count, size, alignment and representation arithmetic before the call. If actual capacity is excessive or cannot serve the requested fixed slot count, it is not eligible backing, even when allocation succeeds; refuse before adoption, record actual excess and dispose before refund. No physical host exhaustion recovery promise.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [memory_provider.contract.md](memory_provider.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-27B3D11B3D89C417DD7D-R190-01.** The volatile memory design MUST preserve measured logical capacity qualification and refuse unqualified allocation without asserting physical caps.

**TEST-27B3D11B3D89C417DD7D-R190-01 (NotRun; verifies REQ-27B3D11B3D89C417DD7D-R190-01).** O-40: receive measurable 12 logical units against pre-held 8 and distinguish held 8, observed 12 and excess 4; no adoption or assertion of RSS limit.

## Revision 259 — selected observation of exact original charged backing identity

**REQ-27B3D11B3D89C417DD7D-R259-CUSTODY-01.** Under existing default-off d1c-process-crash-verify only, internal ByteBuffer may obtain its Resource BufferCustody and compare an inert exact original custody to its own backing. This distinguishes independently allocated equal sibling bytes while permitting ordinary moves of original owning backing. Does not expose allocation, raw Vec, resource mutation/refund, permission or writer. No new dependency or default feature.

**TEST-27B3D11B3D89C417DD7D-R259-CUSTODY-01 (NotRun in contract; execution evidence separately).** Selected actual Platform candidate recheck retains original target/read-member name and byte Resource identities across moves, rejects separately reread identical sibling backing, settles all owned charges to zero, ordinary profile regression and strict Clippy.
