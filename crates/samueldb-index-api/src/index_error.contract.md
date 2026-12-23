---
document_id: "SDB-DOC-05EDC8FB800665B37B3B"
title: "Rust contract: crates/samueldb-index-api/src/index_error.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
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
requirement_ids: ["REQ-05EDC8FB800665B37B3B-813FFB0E44","REQ-05EDC8FB800665B37B3B-6D2BA34116","REQ-05EDC8FB800665B37B3B-R153-01","REQ-05EDC8FB800665B37B3B-R153-02","REQ-05EDC8FB800665B37B3B-R164-01","REQ-05EDC8FB800665B37B3B-R193-01","REQ-05EDC8FB800665B37B3B-R196-01","REQ-05EDC8FB800665B37B3B-R197-01","REQ-05EDC8FB800665B37B3B-R234-01"]
test_ids: ["TEST-05EDC8FB800665B37B3B-A2E94225D0","TEST-05EDC8FB800665B37B3B-054E306228","TEST-05EDC8FB800665B37B3B-988B5DEC8E","TEST-05EDC8FB800665B37B3B-R153-01","TEST-05EDC8FB800665B37B3B-R153-02","TEST-05EDC8FB800665B37B3B-R164-01","TEST-05EDC8FB800665B37B3B-R193-01","TEST-05EDC8FB800665B37B3B-R196-01","TEST-05EDC8FB800665B37B3B-R197-01","TEST-05EDC8FB800665B37B3B-R234-01"]
referenced_requirement_ids: ["F18","F46","P099"]
prior_document_sha256: "a4ddbac784e7a50d2ee6393b98e3ffbb00e07ab8db2d4bb12d3d35a95acea56a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef634dc47825786f928d6235b72f43dce1e5c2c939020c892911b13a942fe535"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-05EDC8FB800665B37B3B-813FFB0E44","REQ-05EDC8FB800665B37B3B-6D2BA34116"],"dependency":["TEST-05EDC8FB800665B37B3B-988B5DEC8E"],"verification":["TEST-05EDC8FB800665B37B3B-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-05EDC8FB800665B37B3B-R153-01","test":"TEST-05EDC8FB800665B37B3B-R153-01","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R153-02","test":"TEST-05EDC8FB800665B37B3B-R153-02","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R164-01","test":"TEST-05EDC8FB800665B37B3B-R164-01","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R193-01","test":"TEST-05EDC8FB800665B37B3B-R193-01","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R196-01","test":"TEST-05EDC8FB800665B37B3B-R196-01","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R197-01","test":"TEST-05EDC8FB800665B37B3B-R197-01","status":"NotRun"},{"requirement":"REQ-05EDC8FB800665B37B3B-R234-01","test":"TEST-05EDC8FB800665B37B3B-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Map provider evidence classes to actual Error owner taxonomy and qualified cleanup/diagnostic projection."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-BTREE-F1: D4 scoped; runtime NotRun","IX-HASH-F1: D4 scoped; runtime NotRun","IX-INVERTED-F1: D4 scoped; runtime NotRun","IX-SPATIAL-F1: D4 scoped; runtime NotRun","IX-VECTOR-F1: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Classify the actual evidence reached, not guessed cause: stale generation, unsupported request, explicit denied, incomplete stream, corrupt witness, complete verified empty. Keep primary outcome, cleanup disposition and reporting failure independent. Do not expose a stale/corrupt candidate count across scope; route resolution/fallback only via owner admission.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md).

**REQ-05EDC8FB800665B37B3B-R193-01.** A failure during final proof MUST NOT be converted to empty success merely because all earlier fragments were accepted.

**TEST-05EDC8FB800665B37B3B-R193-01 (NotRun; verifies REQ-05EDC8FB800665B37B3B-R193-01).** Receive two private candidates, then a final witness fails integrity verification and release of a provider pin is unconfirmed. Report invalid/incomplete according to reached proof owner, retain unresolved cleanup separately, expose zero IDs and no weaker auto-fallback.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Map provider evidence classes to actual Error owner taxonomy and qualified cleanup/diagnostic projection..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Project actual reached admission/validation/coverage using existing G1vError and private typed evidence. Wrong scope Denied without inspection; unsupported operation Unsupported; proved malformed predicate InvalidValue; incomplete input is private IncompleteEvidence (not new shared error wire code); proved corruption Corrupt only where owner evidence establishes it. Resource/cancel/deadline exact actual owner outcome; cleanup uncertainty separate; no automatic fallback or protected IDs.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-05EDC8FB800665B37B3B-R196-01.** Error projection MUST preserve reached evidence independently of empty candidate buffer or cleanup uncertainty.

**TEST-05EDC8FB800665B37B3B-R196-01 (NotRun; verifies REQ-05EDC8FB800665B37B3B-R196-01).** IXE01 wrong scope plus malformed query returns Denied before payload; complete zero matches Complete(empty), incomplete zero candidates IncompleteEvidence, never empty success. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-api/src/index_error.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-05EDC8FB800665B37B3B-R197-01.** Preserve exact approved role crates/samueldb-index-api/src/index_error.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-05EDC8FB800665B37B3B-R197-01 (NotRun; verifies REQ-05EDC8FB800665B37B3B-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-api/src/index_error.contract.md membership and scope IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-05EDC8FB800665B37B3B-R234-01: Native Denied/InvalidValue/Unavailable/Unsupported/budget/cancel projection for reached private fixture state; incomplete inventory is never empty result.

TEST-05EDC8FB800665B37B3B-R234-01: Wrong scope, incomplete inventory, malformed predicate and cancel controls. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
