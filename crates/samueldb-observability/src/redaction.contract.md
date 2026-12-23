---
document_id: "SDB-DOC-4302FD7D93538A397CDE"
title: "Rust contract: crates/samueldb-observability/src/redaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/src/redaction.rs"
contract_level: 4
design_path: "crates/samueldb-observability/src/redaction.contract.md"
implementation_path: "crates/samueldb-observability/src/redaction.rs"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4302FD7D93538A397CDE-813FFB0E44","REQ-4302FD7D93538A397CDE-6D2BA34116","REQ-4302FD7D93538A397CDE-R152-01","REQ-4302FD7D93538A397CDE-R152-02","REQ-4302FD7D93538A397CDE-R193-01","REQ-4302FD7D93538A397CDE-R195-01","REQ-4302FD7D93538A397CDE-R196-01"]
test_ids: ["TEST-4302FD7D93538A397CDE-A2E94225D0","TEST-4302FD7D93538A397CDE-53324E2052","TEST-4302FD7D93538A397CDE-28E4535CA7","TEST-4302FD7D93538A397CDE-R152-01","TEST-4302FD7D93538A397CDE-R152-02","TEST-4302FD7D93538A397CDE-R193-01","TEST-4302FD7D93538A397CDE-R195-01","TEST-4302FD7D93538A397CDE-R196-01"]
referenced_requirement_ids: ["F26","F52","F74"]
prior_document_sha256: "b131d26c4a64dc054d9b94850077c8e45c90bcd4477ef2bd86402a398fdf0c6e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "630839c0e7bdb353bbbef4b6d9848a2023329c12e9227db52335e719ac9bec16"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4302FD7D93538A397CDE-813FFB0E44","REQ-4302FD7D93538A397CDE-6D2BA34116"],"dependency":["TEST-4302FD7D93538A397CDE-28E4535CA7"],"verification":["TEST-4302FD7D93538A397CDE-28E4535CA7"]}}
paired_requirement_tests: [{"requirement":"REQ-4302FD7D93538A397CDE-R152-01","test":"TEST-4302FD7D93538A397CDE-R152-01","status":"NotRun"},{"requirement":"REQ-4302FD7D93538A397CDE-R152-02","test":"TEST-4302FD7D93538A397CDE-R152-02","status":"NotRun"},{"requirement":"REQ-4302FD7D93538A397CDE-R193-01","test":"TEST-4302FD7D93538A397CDE-R193-01","status":"NotRun"},{"requirement":"REQ-4302FD7D93538A397CDE-R195-01","test":"TEST-4302FD7D93538A397CDE-R195-01","status":"NotRun"},{"requirement":"REQ-4302FD7D93538A397CDE-R196-01","test":"TEST-4302FD7D93538A397CDE-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact sink-specific allowlists, publication barrier and timing/error evidence needed."}
r195_review: {"disposition":"OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["OBS0-SCALAR: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-observability/src/redaction.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-observability/src/redaction.rs` · **Owner:** [observability authority](../../../docs/implementation/crates/observability.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F26](../../../docs/implementation/features/F26.md), [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource and governed epoch → decision/scope/exposure or transformation

This file operates inside the observability boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied, expired or unsupported; redact existence-sensitive metadata

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revocation blocks further batches and retained anonymous evidence doesn't leak private row
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Redacted signed evidence without private linkage (R077)

Outward redaction allowlist excludes low-entropy value-derived fields and equality metadata even when salted publicly. Audit proof fields and debug metadata follow the same projection policy. Do not expose counts or source coordinates unless separately approved for that audience.

## Effective configuration and governed telemetry (R080)

Apply field allowlists before public cardinality accounting, rendering or forwarding. On revocation before egress, drop or freshly reproject queued detail instead of grandfathering it. Hidden distinctions must not emerge as label values or counts.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ProjectEvidence(raw typed event, disclosure allowlist, policy generation, budget) → governed inert event or omission.** Resolve permitted fields before formatting/hashing, then account only for permitted projection. A prohibited value yields neither digest nor equality token; changing it cannot change the public event bytes. Recheck at external publication; denied queued samples stay private.

## Paired interface R089 · O07

[Integration rule O07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o07) · [Counterpart](../../../crates/samueldb-security/src/policy_fence.contract.md).

**O07 consumer ← Security Policy Fence (crates/samueldb-security/src/policy_fence.rs).** Prepare privately from typed allowlisted fields first, then request a live publication gate for the exact sanitized projection; creation of the private candidate does not itself publish. Forbidden field never enters staging or hash context. If legitimate queued detail becomes unauthorized before release, discard it without reporting hidden counts.

## Implementation acceptance R094-OPS-17

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OBS-A02.** Two identical public events differ only in prohibited secret value. Assert emitted bytes and allowed label cardinality are identical; no stable secret-derived token enters output. Revoke field visibility before release in a separate fixture: no stale enqueue is sent, and all private staging/sample reservations are returned.

## End-to-end schedule R100-O05-2

[Implementation schedule O05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o05) · [Step 1](../../../crates/samueldb-observability/src/tracing.contract.md#end-to-end-schedule-r100-o05-1) · [Step 3](../../../crates/samueldb-observability/src/diagnostics.contract.md#end-to-end-schedule-r100-o05-3). Documentary acceptance only; not executed.

**O05 · Project.** Strip unapproved attributes and identifiers before formatting or merging counters. Changing hidden low-entropy value leaves allowed output identical; revoke projection prior to release and emit nothing stale. Dispose raw evidence and reservation on both paths.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Redaction signoff.** Use a controlled pair differing only in a forbidden attribute and compare public bytes plus label cardinality from independent sink capture. Then withdraw live disclosure at queue-to-output boundary and confirm no stale payload nor hidden length clue, with raw staging budget retired. A dashboard visually omitting a field is not proof of nondisclosure.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Use owning crate's RedactionPolicy and supplied typed scoped observation; keep authorization proof with the originating owner rather than adding a new security dependency here. Filter and retire private fields before metric/sink exposure, then require live release context for governed export. Missing audience authorization drops projection, never logs raw detail as fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unknown field audience during projection must be omitted/refused per profile before creating external bytes, not encoded using a reversible placeholder. Scope revocation after private redaction but before sink release requires zero stale output and buffer refund. Only independently eligible fresh projection may retry; previous entitled computation creates no release grant.

## Master clause reconciliation R117 M24-016

[Pinned master clause M24-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1156-L1156) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m24-016). Reviewed-partial; design only, runtime NotRun.

Treat length, stable equality tokens, cardinality effects and source/correlation identifiers as disclosure as well as values. Apply approved projection before shaping labels, format retries or computing any display digest. Distinct forbidden inputs must not enter exported telemetry through omission size or publisher retry metadata; explicitly qualified public proof artifacts remain governed by their own contract.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Privacy-safe controls are required within any qualified evidence collection; service/export telemetry is still optional outside G1-V. Validate hidden-field invariance, live revocation and independent sink contents under exact audience before release. When unproved disable that output/sink rather than showing lengths, hashes or hidden counts as a substitute; requalify each new projection.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Observability uses core/resource/error for its projections and receives approved scoped evidence from owner, with no new security/transaction/catalog dependency to bypass policy or inspect raw values. Missing live disclosure evidence suppresses or drops output; exporter must not fetch unredacted records itself or mutate operation outcome.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Protected output worksheet.** Under qualified governed egress, vary one forbidden fixture field while preserving same allowed projection; independently compare emitted bytes and allowed label cardinality, which must not reveal variation. Revoke audience after preparation in separate branch and verify zero emitted bytes and privately held memory released. Retain projection definition/generation plus sink observations, never raw hidden inputs.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-018

**Obs typed redaction.**

- **Input and exact expected result:** Two synthetic events share approved coarse count but forbidden Integer differs between 9007199254740993 and 9007199254740992. Allowed projection must be indistinguishable for the events, including visible lengths/cardinality declared under profile, not preserve hidden digits.
- **Scope, failure and reviewer evidence:** Unknown audience or insufficient staging budget refuses/suppresses without approximating protected number or emitting derived fingerprint. Retain independent byte/cardinality comparison and zero stale bytes after revoke, not raw forbidden values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R113 | Review section |
| Serialization | L81: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L1: Rust contract: crates/samueldb-observability/src/redaction.rs | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4302FD7D93538A397CDE-813FFB0E44 | 12 | requirement_group |
| REQ-4302FD7D93538A397CDE-6D2BA34116 | 17 | requirement_group |
| TEST-4302FD7D93538A397CDE-A2E94225D0 | 22 | evidence_group |
| TEST-4302FD7D93538A397CDE-53324E2052 | 59 | evidence_group |
| TEST-4302FD7D93538A397CDE-28E4535CA7 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: **ProjectEvidence(raw typed event, disclosure allowlist, policy generation, budget) → governed inert event or omission.** Resolve permitted fields before formatting/hashing, then account only for permitted projection. A prohibited value yields neither digest nor equality token; changing it cannot change the public event bytes. Recheck at external publication; denied queued samples stay private. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-4302FD7D93538A397CDE-813FFB0E44, REQ-4302FD7D93538A397CDE-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R126; L94: **Dependency guard:** Observability uses core/resource/error for its projections and receives approved scoped evidence from owner, with no new security/transaction/catalog dependency to bypass policy or inspect raw values. Missing live disclosure evidence suppresses or drops output; exporter must not fetch unredacted records itself or mutate operation outcome.; existing IDs TEST-4302FD7D93538A397CDE-28E4535CA7 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R113; L76: **Failure decisions:** Unknown field audience during projection must be omitted/refused per profile before creating external bytes, not encoded using a reversible placeholder. Scope revocation after private redaction but before sink release requires zero stale output and buffer refund. Only independently eligible fresh projection may retry; previous entitled computation creates no release grant. | Review applicability and completeness |
| Acceptance evidence | L96–101, Implementation evidence packet R132; L100: **Protected output worksheet.** Under qualified governed egress, vary one forbidden fixture field while preserving same allowed projection; independently compare emitted bytes and allowed label cardinality, which must not reveal variation. Revoke audience after preparation in separate branch and verify zero emitted bytes and privately held memory released. Retain projection definition/generation plus sink observations, never raw hidden inputs.; existing IDs TEST-4302FD7D93538A397CDE-28E4535CA7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4302FD7D93538A397CDE-813FFB0E44, REQ-4302FD7D93538A397CDE-6D2BA34116 and existing verification identifiers TEST-4302FD7D93538A397CDE-28E4535CA7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Private telemetry candidate and live policy/fact evidence enter the existing redaction and release fence. Return only the approved audience projection or suppression; cardinality accounting and formatting consume that projection, not private fields.

Related controlling paths: [policy_fence.contract.md](../../samueldb-security/src/policy_fence.contract.md) · [metrics.contract.md](metrics.contract.md) · [logging.contract.md](logging.contract.md).


**REQ-4302FD7D93538A397CDE-R152-01.** Field removal MUST precede public cardinality accounting and label rendering, including emission paths used by debug and signed audit projections.

**TEST-4302FD7D93538A397CDE-R152-01 (NotRun; verifies REQ-4302FD7D93538A397CDE-R152-01).** NotRun: Provide two otherwise equal authorized events whose hidden short PIN values differ, reverse arrival order, and assert public field sets, label cardinality and grouping cannot distinguish the PIN values. Public salt or digest of the PIN is absent.

**REQ-4302FD7D93538A397CDE-R152-02.** A queued projection MUST NOT reach an audience after its relevant authorization is revoked; downstream metrics MUST NOT count the suppressed distinction.

**TEST-4302FD7D93538A397CDE-R152-02 (NotRun; verifies REQ-4302FD7D93538A397CDE-R152-02).** NotRun: Queue two eligible private events and revoke one release scope before the forwarding fence. Assert the suppressed event contributes no audience label/count and private reservation is returned; the other eligible event still produces its allowed projection.

**Applicability:** Observable redaction is meaningful before aggregation, serialization, logging and forwarding, not just for displayed text. The security policy issuer and authoritative audit owner continue to own their evidence; redaction creates no new permissions.

**Open before D4:** Exact sink-specific allowlists, projection transport representation and end-to-end timing/error side-channel validation remain unverified; no private telemetry release is authorized by the document.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Project sensitive inputs before constructing public record, label identities or cardinality summary. Retain only allowed projected data pending export; at final dispatch check recipient/scope generation, suppress stale projection and avoid fallback formatting original source.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [metrics.contract.md](metrics.contract.md) · [tracing.contract.md](tracing.contract.md).

**REQ-4302FD7D93538A397CDE-R193-01.** Revoked queued telemetry cannot reach sink or contribute public suppressed counts.

**TEST-4302FD7D93538A397CDE-R193-01 (NotRun; verifies REQ-4302FD7D93538A397CDE-R193-01).** Queue allowed event for A, revoke A before delivery, then request aggregate: no event or count from revoked queue is exposed, and cleanup frees its original ticket.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact sink-specific allowlists, publication barrier and timing/error evidence needed..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### OBS0-SCALAR selected local contract

Own fixed projection enum None|Summary and eligible-field test. Projection checked before any copying/summary: ineligible events excluded before counting; no private payload fields exist in request type, no identifiers enter output. None yields no data even if accepted validation; selected zero is Some([0,0,0]) not absent. This is synthetic-only and no operational recipient authorization.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [298-p070-observability-redaction-and-counters.md](../../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [metrics.contract.md](metrics.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [health.contract.md](health.contract.md) · [logging.contract.md](logging.contract.md) · [tracing.contract.md](tracing.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-4302FD7D93538A397CDE-R195-01.** Projection MUST preserve omission distinct from zero and make suppressed events unobservable.

**TEST-4302FD7D93538A397CDE-R195-01 (NotRun; verifies REQ-4302FD7D93538A397CDE-R195-01).** Compare fixture with zero eligible events and fixture with 100 extra excluded events under adequate work allowance; projected accepted counts identical, no suppressed-ID labels. None returns no fields.

**Design handoff disposition:** OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-observability/src/redaction.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OBS0-SCALAR. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4302FD7D93538A397CDE-R196-01.** Preserve exact approved role crates/samueldb-observability/src/redaction.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-4302FD7D93538A397CDE-R196-01 (NotRun; verifies REQ-4302FD7D93538A397CDE-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-observability/src/redaction.contract.md membership and scope OBS0-SCALAR with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev233 — isolated registered synthetic source roles

**REQ-4302FD7D93538A397CDE-R233-01.** Projection None returns omission only after all selected route validations, preserving zero as actual Some fact and excluding all identifiers. Source selected only in independent scratch graph; ordinary workspace activation is held.

**TEST-4302FD7D93538A397CDE-R233-01 (NotRun in design; verifies REQ-4302FD7D93538A397CDE-R233-01).** Exercise matching selected local fixture and negative feature/custody controls; retain actual separate execution evidence. No hosted or production qualification.
