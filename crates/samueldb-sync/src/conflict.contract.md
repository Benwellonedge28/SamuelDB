---
document_id: "SDB-DOC-556C349EF477FFAFD386"
title: "Rust contract: crates/samueldb-sync/src/conflict.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/conflict.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/conflict.contract.md"
implementation_path: "crates/samueldb-sync/src/conflict.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-556C349EF477FFAFD386-9E73E878F3","REQ-556C349EF477FFAFD386-53D0C7ED15","REQ-556C349EF477FFAFD386-R154-01","REQ-556C349EF477FFAFD386-R154-02","REQ-556C349EF477FFAFD386-R193-01","REQ-556C349EF477FFAFD386-R195-01","REQ-556C349EF477FFAFD386-R196-01"]
test_ids: ["TEST-556C349EF477FFAFD386-2B1D6194EB","TEST-556C349EF477FFAFD386-34388968DE","TEST-556C349EF477FFAFD386-F61641013B","TEST-556C349EF477FFAFD386-R154-01","TEST-556C349EF477FFAFD386-R154-02","TEST-556C349EF477FFAFD386-R193-01","TEST-556C349EF477FFAFD386-R195-01","TEST-556C349EF477FFAFD386-R196-01"]
referenced_requirement_ids: ["F35","P082","P099"]
prior_document_sha256: "c4a283c5684468fe661b4234c1ca9c8d0c124d47a9d306d5c7a6a26d0536fef5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1510507f5f401f04cc2cc8b42fe12f3d7c58977be5b78fb585de24862baae037"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-556C349EF477FFAFD386-9E73E878F3","REQ-556C349EF477FFAFD386-53D0C7ED15"],"dependency":["TEST-556C349EF477FFAFD386-F61641013B"],"verification":["TEST-556C349EF477FFAFD386-F61641013B"]}}
paired_requirement_tests: [{"requirement":"REQ-556C349EF477FFAFD386-R154-01","test":"TEST-556C349EF477FFAFD386-R154-01","status":"NotRun"},{"requirement":"REQ-556C349EF477FFAFD386-R154-02","test":"TEST-556C349EF477FFAFD386-R154-02","status":"NotRun"},{"requirement":"REQ-556C349EF477FFAFD386-R193-01","test":"TEST-556C349EF477FFAFD386-R193-01","status":"NotRun"},{"requirement":"REQ-556C349EF477FFAFD386-R195-01","test":"TEST-556C349EF477FFAFD386-R195-01","status":"NotRun"},{"requirement":"REQ-556C349EF477FFAFD386-R196-01","test":"TEST-556C349EF477FFAFD386-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact scoped compatible-field proof, conflict record schema and OFF1 qualification remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-sync/src/conflict.rs

**Revision 042 P082:** [Candidate refinement](../../../docs/implementation/226-p082-offline-conflict-resolution.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/conflict.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F35](../../../docs/implementation/features/F35.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified base version, current value and scoped offline operation → admissible typed application, conflict receipt or refusal.

This file operates inside the sync boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply approved grow-only set union only to explicitly declared compatible nonfinancial fields; otherwise detect divergence and route to explicit scoped resolution.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ConflictNeedsReview or UnsupportedMerge preserves both candidate histories without choosing a clock-based winner.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Concurrent account adjustments with different base/current version remain unresolved, while replaying one permitted set insert converges without duplication.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

Use a separate scoped opaque current-dependency token, not redacted preview evidence, for compare-and-set. Reviewer cannot reuse another reviewer’s visible dimensions or preview token to gain authority.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-053](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-053).

Keep conflicting base, local intent and remote version identities under approved scope; settlement requires explicit policy or an authorized adjudicator and compare against exact conflict generation. No implicit last-write-wins or merge by matching timestamps. Race two distinct authorized settlements and require one authoritative outcome plus exact receipt lookup on retry.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ClassifyOfflineIntent accepts pinned base, current authoritative row and exact reviewed intent. Admit only the configured compatible merge class; if a declared grow-only set union applies, use canonical element identity and preserve all existing members, never arbitrary field-level last-write-wins. Fixture overlapping accepted sets yields union, while divergent financial values remain an explicit conflict; no partial acceptance from one matching member in an atomic group.

## Paired interface R092 · R12

[Integration rule R12](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r12) · [Counterpart](../../../crates/samueldb-migration/src/branch_merge.contract.md).

R12 offline-side guard paired with migration/src/branch_merge: submit a scoped immutable offline conflict candidate under original operation and frozen authoritative base, not branch result or reviewed migration outcome. Compatible grow-only rule, when qualified, applies only its exact field class. Signed branch approval does not settle divergent device changes.

## Implementation acceptance R096-ROOT-24

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C24. Under explicitly qualified nonfinancial grow-only set rule use base {a}, local {a,b}, remote {a,c}; result {a,b,c} under exact declared equality. Disable that rule or switch to unrelated financially authoritative exact value: unresolved divergence route, not implicit last-write-wins nor one-member success from an atomic group. Require current authorization to disclose before/after alternatives.

## End-to-end schedule R101-T09-1

[Implementation schedule T09](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t09) · [Step 2](../../../crates/samueldb-transaction/src/closed_scope.contract.md#end-to-end-schedule-r101-t09-2) · [Step 3](../../../crates/samueldb-core/src/lifecycle.contract.md#end-to-end-schedule-r101-t09-3). Documentary acceptance only; not executed.

T09 · Step 1 of 3. In a separately qualified offline sync mode reconcile one pending local intent against a visible authoritative change. With no approved merge rule or complete prerequisites, produce typed conflict, keep the original pending identity for resolution and never apply last-write-wins implicitly. A positive authorized rule generates a new proposal rather than mutating the old outcome.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In R101-T09 stage a known pending offline identity against a separately observed authoritative edit, both pinned to the fixture. No approved merge rule must yield an explicit conflict with untouched pending effect and no synthetic terminal receipt. Compare the scope-qualified output with the same fixture's configured-rule branch, which returns a proposal without rewriting the old outcome.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume a qualified comparable historical/current cut and real rule from the authorized reconciliation owner. Match exact affected scope before forming a private conditional proposal, then route accepted candidates to the owning decision boundary. Missing rule or comparable evidence returns explicit conflict/pending; default last-write-wins or a claim of terminal resolution is not an available fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Comparable cuts and an authorized conflict rule may yield an inert conditional proposal; missing comparability, rule or matching scope leaves explicit conflict/pending without applying an inferred winner. Cancellation drops unpublished proposal state but retains pending intent. Rebind against newly verified cuts and current policy, or obtain the owning decision for an already submitted proposal before retrying.

## Master clause reconciliation R117 M14-053

[Pinned master clause M14-053](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L765-L765) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-053). Reviewed-partial; design only, runtime NotRun.

Treat merge under an explicitly selected offline profile as proposal, not proof that an authoritative write occurred. Missing current permission, incomparable historical schema, unresolved original outcome or no approved merge rule retains pending state without silently choosing last write. A later qualified reconciliation uses the exact same original scope.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later OFF1 conflict eligibility requires actual approved merge semantics and comparable scoped history, not last-writer-wins by default. Prove approved proposal and unapproved refusal without deleting provisional rows. If authority or mapping cannot be independently reviewed, leave conflict resolution pending; receipt semantics never arise from a proposed merge alone.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use the existing catalog/CDC evidence for comparable history and security for qualified conflict scope; transaction owns authoritative application. Do not add a model-provider or query-planner edge to invent a merge, inspect inaccessible versions or convert a private proposal into a receipt. Missing policy or comparable cut leaves conflict pending and releases only attempt-owned proposal state.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Use one OFF1 conflicting fact at pinned historical and current cuts and an independently admitted resolution rule that returns a private proposal. Remove the policy proof while preserving timestamps and values; state remains explicitly pending without last-writer-wins or retirement. Retain comparison inputs, owner policy reference, proposal/terminal distinction and no-publication observation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L43: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-556C349EF477FFAFD386-9E73E878F3 | 14 | requirement_group |
| REQ-556C349EF477FFAFD386-53D0C7ED15 | 19 | requirement_group |
| TEST-556C349EF477FFAFD386-2B1D6194EB | 24 | evidence_group |
| TEST-556C349EF477FFAFD386-34388968DE | 63 | evidence_group |
| TEST-556C349EF477FFAFD386-F61641013B | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R088; L44: ClassifyOfflineIntent accepts pinned base, current authoritative row and exact reviewed intent. Admit only the configured compatible merge class; if a declared grow-only set union applies, use canonical element identity and preserve all existing members, never arbitrary field-level last-write-wins. Fixture overlapping accepted sets yields union, while divergent financial values remain an explicit conflict; no partial acceptance from one matching member in an atomic group. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Apply approved grow-only set union only to explicitly declared compatible nonfinancial fields; otherwise detect divergence and route to explicit scoped resolution.; existing IDs REQ-556C349EF477FFAFD386-9E73E878F3, REQ-556C349EF477FFAFD386-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R130; L98: Use the existing catalog/CDC evidence for comparable history and security for qualified conflict scope; transaction owns authoritative application. Do not add a model-provider or query-planner edge to invent a merge, inspect inaccessible versions or convert a private proposal into a receipt. Missing policy or comparable cut leaves conflict pending and releases only attempt-owned proposal state.; existing IDs TEST-556C349EF477FFAFD386-F61641013B | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R116; L80: Comparable cuts and an authorized conflict rule may yield an inert conditional proposal; missing comparability, rule or matching scope leaves explicit conflict/pending without applying an inferred winner. Cancellation drops unpublished proposal state but retains pending intent. Rebind against newly verified cuts and current policy, or obtain the owning decision for an already submitted proposal before retrying. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R134; L104: Use one OFF1 conflicting fact at pinned historical and current cuts and an independently admitted resolution rule that returns a private proposal. Remove the policy proof while preserving timestamps and values; state remains explicitly pending without last-writer-wins or retirement. Retain comparison inputs, owner policy reference, proposal/terminal distinction and no-publication observation.; existing IDs TEST-556C349EF477FFAFD386-F61641013B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-556C349EF477FFAFD386-9E73E878F3, REQ-556C349EF477FFAFD386-53D0C7ED15 and existing verification identifiers TEST-556C349EF477FFAFD386-F61641013B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified base/current typed value and scoped offline operation to application, typed conflict or refusal.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [reconciliation.contract.md](reconciliation.contract.md) · [offline.contract.md](offline.contract.md).

### Normative behaviour and paired acceptance

**REQ-556C349EF477FFAFD386-R154-01.** Conflict handling MUST not silently merge incompatible financial or uniqueness mutations.

**TEST-556C349EF477FFAFD386-R154-01 (NotRun; verifies REQ-556C349EF477FFAFD386-R154-01).** NotRun — Two offline edits to same account amount from base 14 arrive with current version 15; typed conflict, no automatic sum.

**REQ-556C349EF477FFAFD386-R154-02.** Qualified set union MUST apply only to admitted grow-only nonfinancial profile.

**TEST-556C349EF477FFAFD386-R154-02 (NotRun; verifies REQ-556C349EF477FFAFD386-R154-02).** NotRun — A set-add b replays twice, then deletion of a requested; one b and deletion refused.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

For first qualified grow-only set profile ensure target object still exists with exact field identity, approved nonfinancial semantics and compatible comparator; union only additions, dedupe exact elements and preserve original operation resolution. Deletes, changed field semantics and non-set intents route to review/refusal rather than LWW.

Readiness: targeted design refinement only. Exact scoped compatible-field proof, conflict record schema and OFF1 qualification remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-556C349EF477FFAFD386-R193-01.** Conflict resolver MUST not use approved set union to recreate removed object or changed field.

**TEST-556C349EF477FFAFD386-R193-01 (NotRun; verifies REQ-556C349EF477FFAFD386-R193-01).** Set-add tag b on object X staged, then X deleted and same display name recreated under new ObjectID; refuse/hold original, no addition to replacement.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact scoped compatible-field proof, conflict record schema and OFF1 qualification remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compute exact sorted union cardinality and nth by forward merge, consume equal labels once; eligible nonfinancial existing field/add-only/comparator/base proof. Return no list, use no allocation.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-556C349EF477FFAFD386-R195-01.** Set model MUST preserve sorted exact uniqueness and prohibit resurrection or financial merge.

**TEST-556C349EF477FFAFD386-R195-01 (NotRun; verifies REQ-556C349EF477FFAFD386-R195-01).** OF0-03 [A,C]∪[B,C] yields [A,B,C] as ordinal observations, deleted/recreated target denied.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/conflict.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-556C349EF477FFAFD386-R196-01.** Preserve exact approved role crates/samueldb-sync/src/conflict.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-556C349EF477FFAFD386-R196-01 (NotRun; verifies REQ-556C349EF477FFAFD386-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/conflict.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-556C349EF477FFAFD386-R235-01.** Nonfinancial grow-only add-only exact original proof and same live stable field shape; checked sorted union count/nth with duplicate labels once, no mutable output list. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-556C349EF477FFAFD386-R235-01 (NotRun in design; verifies REQ-556C349EF477FFAFD386-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
