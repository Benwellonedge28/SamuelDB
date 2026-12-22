---
document_id: "SDB-DOC-05EDC8FB800665B37B3B"
title: "Rust contract: crates/samueldb-index-api/src/index_error.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 164
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-api/src/index_error.rs"
contract_level: 4
design_path: "crates/samueldb-index-api/src/index_error.contract.md"
implementation_path: "crates/samueldb-index-api/src/index_error.rs"
parent_contract: "docs/implementation/crates/index-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-05EDC8FB800665B37B3B-813FFB0E44","REQ-05EDC8FB800665B37B3B-6D2BA34116","REQ-05EDC8FB800665B37B3B-R153-01","REQ-05EDC8FB800665B37B3B-R153-02","REQ-05EDC8FB800665B37B3B-R164-01"]
test_ids: ["TEST-05EDC8FB800665B37B3B-A2E94225D0","TEST-05EDC8FB800665B37B3B-054E306228","TEST-05EDC8FB800665B37B3B-988B5DEC8E","TEST-05EDC8FB800665B37B3B-R153-01","TEST-05EDC8FB800665B37B3B-R153-02","TEST-05EDC8FB800665B37B3B-R164-01"]
referenced_requirement_ids: ["F18","F46","P099"]
prior_document_sha256: "a4ddbac784e7a50d2ee6393b98e3ffbb00e07ab8db2d4bb12d3d35a95acea56a"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f393cb40ae9b6336750420a6d2c806917f453b5f0e116a6ccacb4564253097c2"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-05EDC8FB800665B37B3B-813FFB0E44","REQ-05EDC8FB800665B37B3B-6D2BA34116"],"dependency":["TEST-05EDC8FB800665B37B3B-988B5DEC8E"],"verification":["TEST-05EDC8FB800665B37B3B-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-05EDC8FB800665B37B3B-R153-01","test":"TEST-05EDC8FB800665B37B3B-R153-01","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R153-02","test":"TEST-05EDC8FB800665B37B3B-R153-02","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R164-01","test":"TEST-05EDC8FB800665B37B3B-R164-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-index-api/src/index_error.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-api/src/index_error.rs` · **Owner:** [index-api authority](../../../docs/implementation/crates/index-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md), [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Candidate-provider status, expected evidence class and owned-lease state → scope-safe classified outcome; no rows or candidates.

This file operates inside the index-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep incompatible, incomplete, corrupt and verified empty distinct. This classifier neither scans nor authorizes reference fallback.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

Use separate categories for pre-scan ineligibility, interrupted candidate scan and invalid provider evidence. Only the planner may authorize a new exact plan on the same logical snapshot; the scan error must never carry a prefix as a complete set. Revoked access stays a disclosure refusal, not a reason to run a weaker fallback.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M16-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m16-008).

Keep incompatible family, incomplete coverage and verified empty separate through optional scan adapters. Lost temporal stripe cover or incompatible CRS permits only qualified original-cut reference fallback or refusal, not successful empty candidates. Redact denied extent and provider evidence.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ProviderOutcome and ExpectedProofClass; output validated candidate evidence or scope-safe typed denial/ineligibility. Preserve distinct corruption, wrong generation, unknown cover and verified empty; no generic conversion into successful empty hint. Close provider handle prior to reference fallback. Fixture: a valid empty seal passes, while same empty payload with absent cover marker is ineligible.

## Paired interface R089 · Q07

[Integration rule Q07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q07) · [Counterpart](../../../crates/samueldb-query/src/physical_plan.contract.md).

Q07 · Producer for query physical_plan. Classify ineligible, incomplete, corrupted and unsupported evidence without mapping any to successful candidate EOF. Normalize diagnostic with no denied descriptor contents; carry ownership status separately so the consumer cannot refund live lease. Fixture: missing final page and verified empty seal yield distinct outcomes even with both payload row counts zero.

## Implementation acceptance R096-QUERY-08

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C08 same apparent empty outcomes. Complete authorized extent with zero matching candidates and a valid empty coverage proof can be certified; structurally valid empty payload from expired generation must classify ineligible. Public result cannot become successful empty on second path; retain separate scoped error and lease ownership status and verify no early charge refund.

## End-to-end schedule R100-Q04-3

[Implementation schedule Q04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q04) · [Step 1](../../../crates/samueldb-index-api/src/index_key.contract.md#end-to-end-schedule-r100-q04-1) · [Step 2](../../../crates/samueldb-index-btree/src/lib.contract.md#end-to-end-schedule-r100-q04-2). Documentary acceptance only; not executed.

Q04 role 3. Classify normal covered empty, bounded complete candidate and incomplete/unsupported as distinct outcomes without cross-tenant key disclosure. In fixture verified range can proceed to authoritative refinement; same partial bytes without proof trigger independently eligible reference/refusal, never empty exact answer. Keep explicit lease-return status and no early refund.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Capture classified status and exact lease-generation ownership from equal visible no-row cases: covered empty, stale/unsupported, incomplete and corrupt. Independent fixture table maps only sealed same-cut zero cover to exact empty; others require qualified reference or refusal. Completing a cached partial as empty or refunding a live stale lease blocks signoff, even when outward row count is zero.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build scoped error mapping using qualified provider-phase/ownership evidence and the existing error boundary. Return typed candidate-ineligible, incomplete, corruption or unavailable disposition while preserving actual lease/charge release status. Query owns same-cut fallback and publication; this mapper neither walks providers nor converts absent proof into successful empty, and no cross-layer workaround can broaden read permission.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A scoped empty candidate cursor with verified terminal cover maps to eligible empty evidence, while same apparent empty cursor with corrupt or unproved suffix maps to typed incomplete/corruption. Index adapter closes only its exact cursor; query may use independently admitted original-cut reference or refuse, not silently switch generation/cut or refund a held lease by classifying it as closed.

## Master clause reconciliation R117 M16-018

[Pinned master clause M16-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L896-L896) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m16-018). Reviewed-partial; design only, runtime NotRun.

On detected inconsistency carry a scope-safe ineligibility status immediately, separate from later investigation, repair or resource disposal. A provider with covered healthy scan evidence can be used only for its verified generation; quarantine status for one artifact is not a claim that all replicas or authoritative rows are corrupt. No rebuild or retry may reuse the old eligibility witness, and no successful empty proof results from quarantine.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later evidence requirement for optional candidate/refinement profiles, not proof of G1-V source support. Need runtime covered-empty versus corrupt/incomplete classification and real cursor cleanup under exact owner; wrong mapping can suppress visible rows. While gated preserve reference failure semantics and no verified candidate success, never normalize missing provider proof to empty or refund live reads early.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted error/core/types/resource evidence to classify candidate failure and actual lease ownership, without callback to query or provider internals. Query's existing refinement/replan owner decides allowed same-cut fallback. A missing cover or typed failure cannot become a reported valid empty span or release proof; never walk backing data to repair provider claims.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Hold user-visible result initially at no rows for two candidate attempts: one with authenticated empty span/terminal, other missing final page. Independent status table says first can proceed to exact refinement, second ineligible or incomplete. Retain typed public error class, matched scope and actual lease release status separately, proving mapping cannot make a failed scan look empty or instantaneously refund active resources.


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
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-index-api/src/index_error.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-index-api/src/index_error.rs | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-api/src/index_error.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-05EDC8FB800665B37B3B-813FFB0E44 | 12 | requirement_group |
| REQ-05EDC8FB800665B37B3B-6D2BA34116 | 17 | requirement_group |
| TEST-05EDC8FB800665B37B3B-A2E94225D0 | 22 | evidence_group |
| TEST-05EDC8FB800665B37B3B-054E306228 | 61 | evidence_group |
| TEST-05EDC8FB800665B37B3B-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-api.md](../../../docs/implementation/crates/index-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: Input ProviderOutcome and ExpectedProofClass; output validated candidate evidence or scope-safe typed denial/ineligibility. Preserve distinct corruption, wrong generation, unknown cover and verified empty; no generic conversion into successful empty hint. Close provider handle prior to reference fallback. Fixture: a valid empty seal passes, while same empty payload with absent cover marker is ineligible. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Keep incompatible, incomplete, corrupt and verified empty distinct. This classifier neither scans nor authorizes reference fallback.; existing IDs REQ-05EDC8FB800665B37B3B-813FFB0E44, REQ-05EDC8FB800665B37B3B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use permitted error/core/types/resource evidence to classify candidate failure and actual lease ownership, without callback to query or provider internals. Query's existing refinement/replan owner decides allowed same-cut fallback. A missing cover or typed failure cannot become a reported valid empty span or release proof; never walk backing data to repair provider claims.; existing IDs TEST-05EDC8FB800665B37B3B-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: A scoped empty candidate cursor with verified terminal cover maps to eligible empty evidence, while same apparent empty cursor with corrupt or unproved suffix maps to typed incomplete/corruption. Index adapter closes only its exact cursor; query may use independently admitted original-cut reference or refuse, not silently switch generation/cut or refund a held lease by classifying it as closed. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: Hold user-visible result initially at no rows for two candidate attempts: one with authenticated empty span/terminal, other missing final page. Independent status table says first can proceed to exact refinement, second ineligible or incomplete. Retain typed public error class, matched scope and actual lease release status separately, proving mapping cannot make a failed scan look empty or instantaneously refund active resources.; existing IDs TEST-05EDC8FB800665B37B3B-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-05EDC8FB800665B37B3B-813FFB0E44, REQ-05EDC8FB800665B37B3B-6D2BA34116 and existing verification identifiers TEST-05EDC8FB800665B37B3B-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Provider status, expected evidence and lease state to scope-safe typed disposition.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [index_scan.contract.md](index_scan.contract.md) · [index_provider.contract.md](index_provider.contract.md).

### Normative behaviour and paired acceptance

**REQ-05EDC8FB800665B37B3B-R153-01.** Classifier MUST distinguish unavailable, corrupt, incomplete and verified empty.

**TEST-05EDC8FB800665B37B3B-R153-01 (NotRun; verifies REQ-05EDC8FB800665B37B3B-R153-01).** NotRun — Compare missing stripe at cut 30 with complete verified zero-row span at same cut; outcomes differ.

**REQ-05EDC8FB800665B37B3B-R153-02.** Denied evidence MUST be redacted and MUST NOT cause implicit weaker fallback.

**TEST-05EDC8FB800665B37B3B-R153-02 (NotRun; verifies REQ-05EDC8FB800665B37B3B-R153-02).** NotRun — Provider sends unauthorized row IDs in denial payload; classifier exposes no IDs and launches no fallback.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [index.contract.md](index.contract.md) · [index_scan.contract.md](index_scan.contract.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-05EDC8FB800665B37B3B-R164-01.** Index error adjunct MUST keep unsupported shape, stale binding and unproved coverage as ineligibility; distinguish incomplete/interrupted/corrupt provider observations and verified empty, and never attach public partial rows. Existing authorization/input/stale cursor/cancellation/resource ordering remains controlling; none of these terminal request failures becomes fallback or empty success.

**TEST-05EDC8FB800665B37B3B-R164-01 (NotRun; verifies REQ-05EDC8FB800665B37B3B-R164-01).** NotRun: Compare ineligible predicate evidence, verified empty reference range, revoked scope and pre-canceled request; only separately authorized reference evaluation may yield empty; denial and cancellation remain core errors.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
