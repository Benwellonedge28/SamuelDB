---
document_id: "SDB-DOC-852B8B8BB45C19C1C55A"
title: "Rust contract: crates/samueldb-platform/src/memory_provider.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 190
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/memory_provider.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/memory_provider.contract.md"
implementation_path: "crates/samueldb-platform/src/memory_provider.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-852B8B8BB45C19C1C55A-813FFB0E44","REQ-852B8B8BB45C19C1C55A-6D2BA34116","REQ-852B8B8BB45C19C1C55A-R153-01","REQ-852B8B8BB45C19C1C55A-R153-02","REQ-852B8B8BB45C19C1C55A-R158-01","REQ-852B8B8BB45C19C1C55A-R190-01"]
test_ids: ["TEST-852B8B8BB45C19C1C55A-A2E94225D0","TEST-852B8B8BB45C19C1C55A-55116AEEF9","TEST-852B8B8BB45C19C1C55A-83E15902D6","TEST-852B8B8BB45C19C1C55A-R153-01","TEST-852B8B8BB45C19C1C55A-R153-02","TEST-852B8B8BB45C19C1C55A-R158-01","TEST-852B8B8BB45C19C1C55A-R190-01"]
referenced_requirement_ids: ["F03","F79"]
prior_document_sha256: "14e4fb0eaff93918f2b5e31dcb9ebe2011c713c1b17c0107b72dadbc2baf93af"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5da5d1ea58ec6a6c7fb52448a5bcac73452c1bb5e86dc9c6c8570beced804aef"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-852B8B8BB45C19C1C55A-813FFB0E44","REQ-852B8B8BB45C19C1C55A-6D2BA34116"],"dependency":["TEST-852B8B8BB45C19C1C55A-83E15902D6"],"verification":["TEST-852B8B8BB45C19C1C55A-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-852B8B8BB45C19C1C55A-R153-01","test":"TEST-852B8B8BB45C19C1C55A-R153-01","status":"NotRun"},{"requirement":"REQ-852B8B8BB45C19C1C55A-R153-02","test":"TEST-852B8B8BB45C19C1C55A-R153-02","status":"NotRun"},{"requirement":"REQ-852B8B8BB45C19C1C55A-R158-01","test":"TEST-852B8B8BB45C19C1C55A-R158-01","status":"NotRun"},{"requirement":"REQ-852B8B8BB45C19C1C55A-R190-01","test":"TEST-852B8B8BB45C19C1C55A-R190-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-platform/src/memory_provider.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/memory_provider.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped byte reservation and qualified media → bounded allocation or staged spill grant

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use safe standard buffers/checked sizes, pins and ownership; advertise only proven media semantics

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ResourceExhausted or Unsupported; no pretend durability or unsafe path

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Volatile cannot satisfy durable open; fail protected spill without safe provider
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Memory backing lease and physical identity (R078)

Optional safe mapped immutable view needs admitted immutable identity, exact bounded range and ownership evidence preventing external truncation/replacement while used. When verified Safe Rust ownership is unavailable prefer owned verified buffers or refuse. Volatile buffer pin and persistence qualification are different capabilities.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

QualifyMemoryBackend accepts requested mem-kind, exact allocator safety evidence and applicable host/backend guard. Confirm zero-length and alignment behaviors, reclamation and resource evidence before exposing capability. A typed request for persistent/mapped media cannot receive an ordinary volatile byte vector with a durability label; if only RAM qualifies, return explicit refusal for other mode and no borrowed mapping.

## Paired interface R090 · F03

[Integration rule F03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f03) · [Counterpart](../../../crates/samueldb-resource/src/budget.contract.md).

F03 consumer of resource/src/budget: require an owned reservation issued against the exact eligible layout after checked size/alignment and proof. Return memory media and root handle with proven semantics only; never reinterpret ordinary RAM as persistent. Retain charge while a verified view is live; a failure before acquisition returns owned reservation to its proper owner exactly once.

## Implementation acceptance R095-ROOT-08

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-08. Provide qualified volatile allocator with 32 units. Request mapped durable ownership for same size and prove no allocation is observable on unsupported selector. Request 12 volatile bytes, initialize 8 and check safe readable extent excludes unwritten tail. Release allocating owner while current counted read view survives; only final actual release returns charged bytes.

## End-to-end schedule R102-S02-2

[Implementation schedule S02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s02) · [Step 1](../../../crates/samueldb-platform/src/memory.contract.md#end-to-end-schedule-r102-s02-1) · [Step 3](../../../crates/samueldb-composition/src/ports/mod.contract.md#end-to-end-schedule-r102-s02-3). Documentary acceptance only; not executed.

S02 provider phase 2: consume same scoped volatile reservation under current media/instance, allocate safe bounded buffer and attach counted ownership before publishing handle to caller. Inject cancellation after allocation but before ownership handoff: settle the same candidate, return charge once only when never-owned or after borrowers drain, and expose no partial success. Exact successful control remains volatile; alternate persistent/spill guarantee without independent qualification refuses.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: for qualified volatile G1-V reservation probe, record reservation identity and allocation owner before/after transfer. Independent schedule cancels after private allocation and retries only confirmed non-effect under exact accounting oracle. No exposed partial handle, double refund or persistent promise from buffered allocation; positive exact transmission shows charge once and appropriate scoped allocation eligibility, not D1C durable support.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Begin with the resource owner's valid scoped reservation and independently confirmed volatile provider capability for the selected G1-V target. Transfer ownership only after private allocation succeeds and exact accounting is attached; give composition the qualified volatile allocation role only. Cancellation before transfer drains private work; never convert that role into persistence or refund capacity still borrowed.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Successful private volatile allocation under the matching G1-V reservation may transfer one scoped buffer and one charge. Cancellation before transfer drains the private allocation without a visible handle; after transfer the owner and active borrows govern release. Check settled ownership before any retry and reserve fresh scope as required, not double-refunding or promising persistence.

## Master clause reconciliation R120 M05-024

[Pinned master clause M05-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L112-L112) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m05-024). Reviewed-partial; design only, runtime NotRun.

A memory implementation must allocate only from a bounded scoped grant and report refusal when size/alignment or current source capacity cannot be proven. An mmap-like capability, unknown page disposition or larger advertised capacity is no persistence proof. Return only valid exact ownership to its requesting profile and do not recycle another grant after failure.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Only exact scoped volatile allocations belong to the first G1-V provider route. Require matching reservation, positive ownership transfer and cancellation/one-refund evidence from the provider and resource owners. Partial exposed buffers, borrowed capacity refunded early or paging/mapping advertised as durability stops release. Leave the affected provider unavailable pending exact accounting requalification.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use resource-authorized scoped allocation and error reporting to hand one exact volatile ownership role to the requesting composition path. No direct storage, transaction or catalog edge may turn allocation or mapping into a durable commit guarantee. Missing capacity/alignment or cancellation before transfer stops handle publication; unwind only private held capacity.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H06: Admit a scoped in-memory reservation and force exhaustion while no spill is authorized. The independent provider-call ledger shows no filesystem action or allocation above the grant; an available authorized spill provider requires separate admission with its own cleanup. Preserve budget and grant identities per attempt.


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
| REQ-852B8B8BB45C19C1C55A-813FFB0E44 | 12 | requirement_group |
| REQ-852B8B8BB45C19C1C55A-6D2BA34116 | 17 | requirement_group |
| TEST-852B8B8BB45C19C1C55A-A2E94225D0 | 22 | evidence_group |
| TEST-852B8B8BB45C19C1C55A-55116AEEF9 | 55 | evidence_group |
| TEST-852B8B8BB45C19C1C55A-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: QualifyMemoryBackend accepts requested mem-kind, exact allocator safety evidence and applicable host/backend guard. Confirm zero-length and alignment behaviors, reclamation and resource evidence before exposing capability. A typed request for persistent/mapped media cannot receive an ordinary volatile byte vector with a durability label; if only RAM qualifies, return explicit refusal for other mode and no borrowed mapping. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use safe standard buffers/checked sizes, pins and ownership; advertise only proven media semantics; existing IDs REQ-852B8B8BB45C19C1C55A-813FFB0E44, REQ-852B8B8BB45C19C1C55A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Use resource-authorized scoped allocation and error reporting to hand one exact volatile ownership role to the requesting composition path. No direct storage, transaction or catalog edge may turn allocation or mapping into a durable commit guarantee. Missing capacity/alignment or cancellation before transfer stops handle publication; unwind only private held capacity.; existing IDs TEST-852B8B8BB45C19C1C55A-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Successful private volatile allocation under the matching G1-V reservation may transfer one scoped buffer and one charge. Cancellation before transfer drains the private allocation without a visible handle; after transfer the owner and active borrows govern release. Check settled ownership before any retry and reserve fresh scope as required, not double-refunding or promising persistence. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: R134-H06: Admit a scoped in-memory reservation and force exhaustion while no spill is authorized. The independent provider-call ledger shows no filesystem action or allocation above the grant; an available authorized spill provider requires separate admission with its own cleanup. Preserve budget and grant identities per attempt.; existing IDs TEST-852B8B8BB45C19C1C55A-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-852B8B8BB45C19C1C55A-813FFB0E44, REQ-852B8B8BB45C19C1C55A-6D2BA34116 and existing verification identifiers TEST-852B8B8BB45C19C1C55A-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Requested memory kind, scoped reservation and qualified backend evidence -> bounded allocation or separately admitted spill grant.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [memory.contract.md](memory.contract.md) · [capabilities.contract.md](capabilities.contract.md).

### Normative behaviour and paired acceptance

**REQ-852B8B8BB45C19C1C55A-R153-01.** Memory backend qualification MUST reject unproved media semantics even when allocation succeeds.

**TEST-852B8B8BB45C19C1C55A-R153-01 (NotRun; verifies REQ-852B8B8BB45C19C1C55A-R153-01).** NotRun: Offer volatile allocator returning a valid buffer for protected durable memory request; refuse role despite successful memory primitive.

**REQ-852B8B8BB45C19C1C55A-R153-02.** Memory provider MUST preserve distinct spill custody and reject unavailable protected spill without consuming unqualified disk resources.

**TEST-852B8B8BB45C19C1C55A-R153-02 (NotRun; verifies REQ-852B8B8BB45C19C1C55A-R153-02).** NotRun: Request protected spill after RAM admission fails but spill proof missing; verify no disk create and memory reservations settled.

### Applicability and remaining decisions

Memory provider does not decide transaction durability, storage placement or spill recovery.

**Open before D4:** Backend qualification and safe media behavior remain runtime obligations.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### Qualified local allocation handoff

For G1-V the provider may hand off only a matching memory allocation already admitted under the exact owner reservation and qualified observed capacity. A successfully returned primitive is a private candidate, not evidence of fitting capacity or durable/spill support. Honor the memory owner’s measured-excess refusal and disposal order; never retry with disk spill or enlarge the resource grant implicitly. On valid transfer move the same counted backing and ticket to the receiving owner, keeping all current borrowers charged; unpublished cancellation drains the private backing and settles its ticket once.

Controlling design references: [memory.contract.md](memory.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [capabilities.contract.md](capabilities.contract.md).

**REQ-852B8B8BB45C19C1C55A-R158-01.** MUST verify exact allocation and reservation identities and measured capacity before provider handoff, and refuse local spill fallback.

**TEST-852B8B8BB45C19C1C55A-R158-01 (NotRun; verifies REQ-852B8B8BB45C19C1C55A-R158-01).** NotRun: allocate under ticket A but supply ticket B of same nominal size, assert no transferred handle and no B refund; repeat with over-capacity candidate and unavailable memory spill, and verify no disk access or grant widening.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

The existing host may establish eligibility for original volatile logical allocation behavior. It does not directly allocate Query stage/key/index/output objects or furnish a new dynamic allocation callback to Query. Query uses owner-local collection backing and Resource custody; Types and Numeric retain their own exact child allocation responsibilities. Do not extend the eight selected normal Query edges. Host support evidence must identify compatible original capacity/cleanup contract, not merely sufficient nominal RAM.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [memory.contract.md](memory.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [bigint.contract.md](../../samueldb-numeric/src/bigint.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-852B8B8BB45C19C1C55A-R190-01.** Host eligibility MUST attest compatible existing logical measurement and cleanup behavior without supplying new Query allocator authority.

**TEST-852B8B8BB45C19C1C55A-R190-01 (NotRun; verifies REQ-852B8B8BB45C19C1C55A-R190-01).** O-41: large apparent device RAM but no qualified measurable volatile backing behavior; ordered cell unavailable, no scan or disk fallback.
