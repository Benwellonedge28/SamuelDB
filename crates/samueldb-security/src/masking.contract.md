---
document_id: "SDB-DOC-69295411FD625D5F6D09"
title: "Rust contract: crates/samueldb-security/src/masking.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/masking.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/masking.contract.md"
implementation_path: "crates/samueldb-security/src/masking.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-69295411FD625D5F6D09-C6867AC191","REQ-69295411FD625D5F6D09-7DB322AFFE","REQ-69295411FD625D5F6D09-R153-01","REQ-69295411FD625D5F6D09-R153-02","REQ-69295411FD625D5F6D09-R193-01","REQ-69295411FD625D5F6D09-R195-01","REQ-69295411FD625D5F6D09-R196-01","REQ-69295411FD625D5F6D09-R234-01"]
test_ids: ["TEST-69295411FD625D5F6D09-1190F25CA0","TEST-69295411FD625D5F6D09-E3C1872F0A","TEST-69295411FD625D5F6D09-26A923AB66","TEST-69295411FD625D5F6D09-R153-01","TEST-69295411FD625D5F6D09-R153-02","TEST-69295411FD625D5F6D09-R193-01","TEST-69295411FD625D5F6D09-R195-01","TEST-69295411FD625D5F6D09-R196-01","TEST-69295411FD625D5F6D09-R234-01"]
referenced_requirement_ids: ["F21","F22","F23","F70","P044","P099"]
prior_document_sha256: "295c8bab51c69594202960e606646187c4688724d5fe8c893accc6168ad73678"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2fc31609c4b60da334619c21ccb5597485688cbe38f0100b0ff6c8e9104b72d3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-69295411FD625D5F6D09-C6867AC191","REQ-69295411FD625D5F6D09-7DB322AFFE"],"dependency":["TEST-69295411FD625D5F6D09-26A923AB66"],"verification":["TEST-69295411FD625D5F6D09-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-69295411FD625D5F6D09-R153-01","test":"TEST-69295411FD625D5F6D09-R153-01","status":"NotRun"},{"requirement":"REQ-69295411FD625D5F6D09-R153-02","test":"TEST-69295411FD625D5F6D09-R153-02","status":"NotRun"},{"requirement":"REQ-69295411FD625D5F6D09-R193-01","test":"TEST-69295411FD625D5F6D09-R193-01","status":"NotRun"},{"requirement":"REQ-69295411FD625D5F6D09-R195-01","test":"TEST-69295411FD625D5F6D09-R195-01","status":"NotRun"},{"requirement":"REQ-69295411FD625D5F6D09-R196-01","test":"TEST-69295411FD625D5F6D09-R196-01","status":"NotRun"},{"requirement":"REQ-69295411FD625D5F6D09-R234-01","test":"TEST-69295411FD625D5F6D09-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact mask registry, output shape/type representation and cross-sink publication policy."}
r195_review: {"disposition":"SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["SEC0-FACT-PROJECTION: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-security/src/masking.rs

**Revision 045 P044:** [Candidate refinement](../../../docs/implementation/282-p044-compound-masking.md). Existing authority remains controlling.

**AUTH1 overlay:** [Policy input and decisions](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [Query obligations](../../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [Revocation gate](../../../docs/implementation/174-auth1-live-revocation-and-publication.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/masking.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized typed row fields and policy projection mask → redacted or transformed result with output profile

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply versioned type-aware mask before public output, errors and explain; preserve explicit missing/null distinction where policy allows; do not let joins/aggregate metadata recover denied values.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
MaskUnsupported; ScopeDenied; OutputPolicyStale.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Place a hidden value in one path of query and explain; both reveal no raw bytes, protected row count or disclosed value via error.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Attribute provenance and reclassification (R079)

Masking decisions retain fact frontier as private scoped evidence. Changed fact before publication discards buffered result; no detailed hidden classification or affected-row explanation through mask refusal.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M20-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-010), [M20-021](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-021).

Authorize independent field actions for projection, comparison and derived output as declared. A visibly constant mask cannot confer authority to order by the hidden source; denial must precede evaluating the sort. Masked projection cannot serve as full input for writing original rows, and privacy denial does not synthesize NULL.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ApplyOutputMask(typed row, pinned field descriptors, current ordered projection, budget) → disclosed typed shape or refusal.** Reject unsupported required coercion before output allocation and distinguish omitted fields from typed null. Removing access to a field between staging and release yields the qualified omission/refusal, never a stale value or a fabricated numeric zero.

## Paired interface R090 · D09

[Integration rule D09](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d09) · [Counterpart](../../../crates/samueldb-governance/src/evidence_scope.contract.md).

**D09 producer → Governance Evidence Scope (crates/samueldb-governance/src/evidence_scope.rs).** Produce an inert typed projection bound to exact field policy and subject/object metadata after masking and byte accounting. Removed field creates no hidden token or inferred value. Dispose unprojected bytes before handing the candidate to a distinct evidence audience check.

## Implementation acceptance R096-OPS-21

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C21.** Data contains one permitted exact decimal and one hidden optional field. Output preserves the decimal scale and approved omission rather than replacing hidden field with zero/Null. Revoke required field grant before publication: render no stale result and release private staging; already committed database effects remain unchanged.

## End-to-end schedule R100-O06-3

[Implementation schedule O06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o06) · [Step 1](../../../crates/samueldb-governance/src/classification.contract.md#end-to-end-schedule-r100-o06-1) · [Step 2](../../../crates/samueldb-security/src/classification.contract.md#end-to-end-schedule-r100-o06-2). Documentary acceptance only; not executed.

**O06 · Publish authorized representation.** Preserve typed exact visible decimal and governed omission for denied fields under the verified current output plan. Revoke a required field before release: no stale bytes or counts. Drop staging and keep prior owner decision independent of output failure.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Mask/publication sign-off.** Compare actual permitted bytes against oracle preserving typed decimal scale and approved omissions. Revoke required field grant after staging and observe neither stale data nor count leakage at sink. Measure independent private buffer cleanup and unchanged owner disposition; suppressing projected data does not alter original stored values.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Take authorized typed row and exact field policy projection, verify representability and disclosure scope before allocating outbound values, then send masked typed result only through live publication gate. Hidden/absent fields must not be synthesized as null or zero. Unsupported required projection or obsolete authorization refuses instead of using stale candidate bytes or rounded data.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Required field cannot be represented under selected projection, so refuse before publishing or reposition using supported explicit profile; do not mask as an invented zero/null. If scope revokes after forming private candidate, discard staged bytes and release quota. Retry only after current grant supports exact field/output rendition and without revising the owner decision.

## Master clause reconciliation R118 M20-010

[Pinned master clause M20-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1064-L1064) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m20-010). Reviewed-partial; design only, runtime NotRun.

Field-level authorization shall distinguish permission to return a field from permissions to use it in a predicate, ordering, aggregate or derived value as required by the qualified projection. Removing a field only at renderer does not qualify earlier hidden-value use. If the admitted profile cannot prove safe output membership and order under these separate restrictions, refuse rather than masking after leaking the effect.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** A protected/hosted projection requires independent AUTH1 field/row obligation and live release evidence; volatile G1-V exact local value support is not approval for governed remote masking. Show required typed exactness, absence/null distinction and revoked-field negative control. Otherwise refuse protected projected result rather than leak via count/order, strip a required qualifier or approximate.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Security uses typed field disclosure and supplied owner result under core/types/resource/error, not query/model/storage/CLI implementation imports to read hidden rows or implement user formatting. Project only approved visible values under current fence. Unsupported qualifier or stale field permission blocks output, not raw/rounded fallback; masking cannot alter stored values or owner decision.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Field projection worksheet.** Approved scope sees exact typed decimal field and permitted omission of separate denied attribute; compare byte-visible projection with independently expected field map and preserved qualifier when required. Tighten field grant before publication then confirm zero stale output or derived hidden count and buffer grant retired. This fixture witnesses only admitted masking/field projection, not generalized row inference or index coverage.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L5: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L45: literal candidate | Review context |
| Determinism | L87: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/masking.rs | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-69295411FD625D5F6D09-C6867AC191 | 16 | requirement_group |
| REQ-69295411FD625D5F6D09-7DB322AFFE | 21 | requirement_group |
| TEST-69295411FD625D5F6D09-1190F25CA0 | 26 | evidence_group |
| TEST-69295411FD625D5F6D09-E3C1872F0A | 65 | evidence_group |
| TEST-69295411FD625D5F6D09-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: **ApplyOutputMask(typed row, pinned field descriptors, current ordered projection, budget) → disclosed typed shape or refusal.** Reject unsupported required coercion before output allocation and distinguish omitted fields from typed null. Removing access to a field between staging and release yields the qualified omission/refusal, never a stale value or a fabricated numeric zero. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Apply versioned type-aware mask before public output, errors and explain; preserve explicit missing/null distinction where policy allows; do not let joins/aggregate metadata recover denied values.; existing IDs REQ-69295411FD625D5F6D09-C6867AC191, REQ-69295411FD625D5F6D09-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: **Dependency/authority guard:** Security uses typed field disclosure and supplied owner result under core/types/resource/error, not query/model/storage/CLI implementation imports to read hidden rows or implement user formatting. Project only approved visible values under current fence. Unsupported qualifier or stale field permission blocks output, not raw/rounded fallback; masking cannot alter stored values or owner decision.; existing IDs TEST-69295411FD625D5F6D09-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R114; L82: **Failure decisions:** Required field cannot be represented under selected projection, so refuse before publishing or reposition using supported explicit profile; do not mask as an invented zero/null. If scope revokes after forming private candidate, discard staged bytes and release quota. Retry only after current grant supports exact field/output rendition and without revising the owner decision. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R132; L106: **Field projection worksheet.** Approved scope sees exact typed decimal field and permitted omission of separate denied attribute; compare byte-visible projection with independently expected field map and preserved qualifier when required. Tighten field grant before publication then confirm zero stale output or derived hidden count and buffer grant retired. This fixture witnesses only admitted masking/field projection, not generalized row inference or index coverage.; existing IDs TEST-69295411FD625D5F6D09-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-69295411FD625D5F6D09-C6867AC191, REQ-69295411FD625D5F6D09-7DB322AFFE and existing verification identifiers TEST-69295411FD625D5F6D09-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ApplyOutputMask consumes typed row, pinned field descriptors and current ordered projection; produces authorized typed shape or refuses.

Controlling and related design paths: [policy_fence.contract.md](policy_fence.contract.md) · [evidence_scope.contract.md](../../samueldb-governance/src/evidence_scope.contract.md).

### Normative behaviour and paired acceptance

**REQ-69295411FD625D5F6D09-R153-01.** Masking MUST preserve qualified distinctions between omitted field and explicitly null or numeric zero.

**TEST-69295411FD625D5F6D09-R153-01 (NotRun; verifies REQ-69295411FD625D5F6D09-R153-01).** NotRun: Input protected field secret=9, allowed field nullable=null and amount=0 under omission policy; assert secret absent, nullable null and amount zero unchanged.

**REQ-69295411FD625D5F6D09-R153-02.** Mask MUST precede output, diagnostics, explain and identifiable aggregate projections.

**TEST-69295411FD625D5F6D09-R153-02 (NotRun; verifies REQ-69295411FD625D5F6D09-R153-02).** NotRun: Run query with hidden field and explain/error path containing source value; assert no raw value, protected count or field-derived token is exposed.

### Applicability and remaining decisions

Mask does not approve a separate evidence audience or invent placeholder semantics.

**Open before D4:** Exact output schema and cross-sink leak tests remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Produce authorized typed projection from protected fields using versioned policy and explicitly allowed transformations. Omission removes field rather than emitting sentinel/null unless owner policy defines that representation; public errors and counts are derived from already authorized projection.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [classification.contract.md](classification.contract.md) · [redaction.contract.md](../../samueldb-observability/src/redaction.contract.md).

**REQ-69295411FD625D5F6D09-R193-01.** Masked output must not substitute missing with explicit null, zero or undisclosed cardinality.

**TEST-69295411FD625D5F6D09-R193-01 (NotRun; verifies REQ-69295411FD625D5F6D09-R193-01).** Two rows differ only in hidden field presence/count; omission policy yields equal allowed projection and permitted output metadata, with explicit nullable field and zero retained as typed.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact mask registry, output shape/type representation and cross-sink publication policy..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### SEC0-FACT-PROJECTION selected local contract

Own private fixed two-field projection with typed Absent/Null/Unsigned values, explicit mask, independent handling fact for protected field. If protected selected and current fact not CandidateEligible, reject whole projection before copying any values. Otherwise selected fields copied preserving explicit Absence/Null/Zero, unselected = Omitted (no raw inspection). No derived count, debug/error values, serialization or actual release. No authorization implied by fixture eligibility.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [173-auth1-row-field-and-plan-obligations.md](../../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [09-security-and-crypto-profile.md](../../../docs/implementation/09-security-and-crypto-profile.md) · [policy_expression.contract.md](policy_expression.contract.md) · [classification.contract.md](classification.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-69295411FD625D5F6D09-R195-01.** Projection MUST distinguish Omitted/Absent/Null/Zero and refuse incomplete selected protected scope without partial output.

**TEST-69295411FD625D5F6D09-R195-01 (NotRun; verifies REQ-69295411FD625D5F6D09-R195-01).** Public Null selected, protected Unsigned(0) unselected ⇒ (Null,Omitted); eligible protected selected ⇒ (Null,Unsigned(0)); absent selected ⇒ Absent. Stale or incomplete handling with both selected rejects entire projection, no partial public/secret output.

**Design handoff disposition:** SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-security/src/masking.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SEC0-FACT-PROJECTION. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-69295411FD625D5F6D09-R196-01.** Preserve exact approved role crates/samueldb-security/src/masking.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-69295411FD625D5F6D09-R196-01 (NotRun; verifies REQ-69295411FD625D5F6D09-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-security/src/masking.contract.md membership and scope SEC0-FACT-PROJECTION with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Bound protected two-field local projection

**REQ-69295411FD625D5F6D09-R234-01.** Require exact basis and CandidateEligible handling for selected protected field before copying either value. Unselected Omitted without inspecting raw field, selected Absent/Null/Unsigned including zero remain distinct. No data output authority or debug payload.

**TEST-69295411FD625D5F6D09-R234-01 (NotRun; verifies REQ-69295411FD625D5F6D09-R234-01).** 128 scope/label combinations and foreign basis refusal; no partial result on selected denied protected field.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
