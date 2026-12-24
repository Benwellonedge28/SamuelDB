---
document_id: "SDB-DOC-A598A5204F9F13A7005C"
title: "Rust contract: crates/samueldb-observability/src/health.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/src/health.rs"
contract_level: 4
design_path: "crates/samueldb-observability/src/health.contract.md"
implementation_path: "crates/samueldb-observability/src/health.rs"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A598A5204F9F13A7005C-9E73E878F3","REQ-A598A5204F9F13A7005C-53D0C7ED15","REQ-A598A5204F9F13A7005C-R154-01","REQ-A598A5204F9F13A7005C-R154-02","REQ-A598A5204F9F13A7005C-R165-01","REQ-A598A5204F9F13A7005C-R193-01","REQ-A598A5204F9F13A7005C-R195-01","REQ-A598A5204F9F13A7005C-R196-01"]
test_ids: ["TEST-A598A5204F9F13A7005C-2B1D6194EB","TEST-A598A5204F9F13A7005C-34388968DE","TEST-A598A5204F9F13A7005C-D4C24235AF","TEST-A598A5204F9F13A7005C-R154-01","TEST-A598A5204F9F13A7005C-R154-02","TEST-A598A5204F9F13A7005C-R165-01","TEST-A598A5204F9F13A7005C-R193-01","TEST-A598A5204F9F13A7005C-R195-01","TEST-A598A5204F9F13A7005C-R196-01"]
referenced_requirement_ids: ["F26","F52","F74","P069","P099"]
prior_document_sha256: "b00bb9c9f57856d78144d24f4700bfe42e621e26e6fa5da3c7adbfe034500134"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3cd82909353158e54a7dbdb5211838bd8f2379f29136a4faf06186488e2029ef"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A598A5204F9F13A7005C-9E73E878F3","REQ-A598A5204F9F13A7005C-53D0C7ED15"],"dependency":["TEST-A598A5204F9F13A7005C-D4C24235AF"],"verification":["TEST-A598A5204F9F13A7005C-D4C24235AF"]}}
paired_requirement_tests: [{"requirement":"REQ-A598A5204F9F13A7005C-R154-01","test":"TEST-A598A5204F9F13A7005C-R154-01","status":"NotRun"},{"requirement":"REQ-A598A5204F9F13A7005C-R154-02","test":"TEST-A598A5204F9F13A7005C-R154-02","status":"NotRun"},{"requirement":"REQ-A598A5204F9F13A7005C-R165-01","test":"TEST-A598A5204F9F13A7005C-R165-01","status":"NotRun"},{"requirement":"REQ-A598A5204F9F13A7005C-R193-01","test":"TEST-A598A5204F9F13A7005C-R193-01","status":"NotRun"},{"requirement":"REQ-A598A5204F9F13A7005C-R195-01","test":"TEST-A598A5204F9F13A7005C-R195-01","status":"NotRun"},{"requirement":"REQ-A598A5204F9F13A7005C-R196-01","test":"TEST-A598A5204F9F13A7005C-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact readiness and health signal schema, owner freshness interface."}
r195_review: {"disposition":"OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["OBS0-SCALAR: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-observability/src/health.rs

**Revision 045 P069:** [Candidate refinement](../../../docs/implementation/297-p069-admin-health-surface.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-observability/src/health.rs` · **Owner:** [observability authority](../../../docs/implementation/crates/observability.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F26](../../../docs/implementation/features/F26.md), [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated service, recovery frontier and dependencies → redacted health/readiness reason

This file operates inside the observability boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Differentiate process liveness from profile readiness; use actual recovery/authorization result

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
NotReady when any required evidence absent; no test-success spoof

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Recorded recovered frontier and usable policy only unlock readiness
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Portable archive and independently witnessed drills (R078)

Recovery-ready measurement requires verified exact source/cut, preserved receipts, current custody and tested requested mode. A listening port, cached GET, disabled feature or diagnostics-only endpoint cannot evidence read/write readiness. Report Draining separately from provider failure, with bounded mode and generation. Unknown final drain evidence is not clean stop.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M24-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m24-001).

Publish availability, readiness and unknown evidence as distinct dimensions anchored to the current startup generation. A last healthy sample from a superseded generation must not be emitted as readiness even when frame delivery is healthy.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ReadScopedHealth(live generation, owner status observations, projection policy) → current health view or unavailable.** Compare observation generations before deriving readiness. Current successful recovery and required readiness proofs yield ready; a mismatched predecessor observation cannot carry over into the new startup. Drop evidence handles after projection, regardless of publication.

## Paired interface R092 · U12

[Integration rule U12](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u12) · [Counterpart](../../../crates/samueldb-observability/src/lib.contract.md).

**U12 producer → Observability Library (crates/samueldb-observability/src/lib.rs).** Provide HealthObservation with explicit measured generation and independent availability, readiness and authority dimensions after scope projection. Stale predecessor cannot attest new readiness. Dispose temporary owner observations even when no public health view qualifies.

## Implementation acceptance R095-OPS-18

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B18.** Startup 21 has current ready proof; startup 22 has healthy transport but recovery incomplete. Report ready only for 21 when that generation is active. After rollover, carried sample from 21 cannot mark 22 ready even if timestamp is newer than another local observation; dispose stale sample and create no grants.

## End-to-end schedule R098-O02-3

[Implementation schedule O02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o02) · [Step 1](../../../apps/samueldb-server/src/main.contract.md#end-to-end-schedule-r098-o02-1) · [Step 2](../../../crates/samueldb-server/src/listener.contract.md#end-to-end-schedule-r098-o02-2). Documentary acceptance only; not executed.

**O02 · Observe.** Read current startup generation and observe readiness only from complete valid listener set and owner startup proof. Successful G may report ready once qualified; failed second bind leaves G not ready even if last ready report from G−1 exists. Release observation lease after result; zero application sessions derive from a stale health sample.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Readiness evidence sign-off.** Bind observed report to current startup generation, and collect actual admission state and owner readiness proof independently. Feed a healthy predecessor sample while new generation is awaiting recovery; verify not ready at public projection and zero ready admissions. Fresh timestamps and open transport alone cannot substitute for owner evidence.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Take observed startup generation and owner readiness facts, not open sockets or previous healthy sample; project minimal permitted view only after checking membership in current generation. Absent/mixed evidence stays not-ready or unavailable as defined, with no mutation of ServiceState or authorization of a request by health output.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Sample from prior startup generation or missing owner readiness proof remains unavailable/not ready under the admitted profile, even with live transport. Discard stale evidence and do not warm up a listener or modify admission. Refresh from current startup owner after validated lifecycle transition; a cached positive sample cannot activate or prove current operation health.

## Master clause reconciliation R117 M24-013

[Pinned master clause M24-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1151-L1151) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m24-013). Reviewed-partial; design only, runtime NotRun.

Report readiness for exact generation plus qualified service class, and evaluate liveness/reachability separately. A local G1-V useable engine does not qualify network readiness; an open socket after ready evidence expires gives reachable/not-ready. Consumers cannot use a printed status or recent sample as a scoped admission witness, and unknown recovery state is not automatically healthy.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Local owner readiness evidence may be required for G1-V lifecycle tests; hosted readiness endpoints need independently qualified hosted profile and actual current generation/admission evidence. Without it keep service unready/unavailable, not ready from cached health or bound socket. Requalify listeners/startup transition separately and never use health reports as authority grants.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Health consumes qualified measurements/readiness facts supplied by owners via core, with resource/error bounds; observability must not depend directly on server/recovery/storage to decide active lifecycle. Unknown current generation remains unready or unavailable. An observation or endpoint sample is neither an owner grant nor a trigger to publish readiness.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Generation readiness worksheet.** Explicit hosted test generation G has verified startup prerequisites; compare owner ready state and diagnostic publication. After G+1 starts but before owner recovery/bind proof, reuse G's healthy sample. Require no projected G+1 readiness/admission despite live transport. Retain scoped lifecycle and sampling facts, testing readiness separately from account/policy initialization.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L1: Rust contract: crates/samueldb-observability/src/health.rs | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A598A5204F9F13A7005C-9E73E878F3 | 14 | requirement_group |
| REQ-A598A5204F9F13A7005C-53D0C7ED15 | 19 | requirement_group |
| TEST-A598A5204F9F13A7005C-2B1D6194EB | 24 | evidence_group |
| TEST-A598A5204F9F13A7005C-34388968DE | 63 | evidence_group |
| TEST-A598A5204F9F13A7005C-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R087; L44: **ReadScopedHealth(live generation, owner status observations, projection policy) → current health view or unavailable.** Compare observation generations before deriving readiness. Current successful recovery and required readiness proofs yield ready; a mismatched predecessor observation cannot carry over into the new startup. Drop evidence handles after projection, regardless of publication. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Differentiate process liveness from profile readiness; use actual recovery/authorization result; existing IDs REQ-A598A5204F9F13A7005C-9E73E878F3, REQ-A598A5204F9F13A7005C-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R128; L98: **Dependency guard:** Health consumes qualified measurements/readiness facts supplied by owners via core, with resource/error bounds; observability must not depend directly on server/recovery/storage to decide active lifecycle. Unknown current generation remains unready or unavailable. An observation or endpoint sample is neither an owner grant nor a trigger to publish readiness.; existing IDs TEST-A598A5204F9F13A7005C-D4C24235AF | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R116; L80: **Failure decisions:** Sample from prior startup generation or missing owner readiness proof remains unavailable/not ready under the admitted profile, even with live transport. Discard stale evidence and do not warm up a listener or modify admission. Refresh from current startup owner after validated lifecycle transition; a cached positive sample cannot activate or prove current operation health. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R133; L104: **Generation readiness worksheet.** Explicit hosted test generation G has verified startup prerequisites; compare owner ready state and diagnostic publication. After G+1 starts but before owner recovery/bind proof, reuse G's healthy sample. Require no projected G+1 readiness/admission despite live transport. Retain scoped lifecycle and sampling facts, testing readiness separately from account/policy initialization.; existing IDs TEST-A598A5204F9F13A7005C-D4C24235AF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A598A5204F9F13A7005C-9E73E878F3, REQ-A598A5204F9F13A7005C-53D0C7ED15 and existing verification identifiers TEST-A598A5204F9F13A7005C-D4C24235AF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Current service lifecycle, recovered frontier and admission evidence → scoped readiness state. Design boundary, not a verified Rust API.

Controlling and related design paths: [observability.md](../../../docs/implementation/crates/observability.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [297-p069-admin-health-surface.md](../../../docs/implementation/297-p069-admin-health-surface.md) · [F26.md](../../../docs/implementation/features/F26.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired acceptance

**REQ-A598A5204F9F13A7005C-R154-01.** MUST distinguish liveness from profile readiness using actual owner facts

**TEST-A598A5204F9F13A7005C-R154-01 (NotRun; verifies REQ-A598A5204F9F13A7005C-R154-01).** Running process with recovery validation pending is live, not Ready; no write path opened. (NotRun).

**REQ-A598A5204F9F13A7005C-R154-02.** MUST reject stale recovery or policy generation despite previous readiness

**TEST-A598A5204F9F13A7005C-R154-02 (NotRun; verifies REQ-A598A5204F9F13A7005C-R154-02).** Recovered cut c19 with policy epoch 2 was Ready; current epoch3 unvalidated, report NotReady, no success based on prior probe. (NotRun).

### Applicability and remaining decisions

Owner readiness evidence may qualify G1-V; hosted probe independent. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Health records distinguish evidence class and exact selected build/profile, current provider/root and owner readiness; archive read-only qualification and protected structure do not imply ordinary writable service readiness. Missing graph/provider evidence remains Blocked/NotRun; health observer cannot grant fresh permissions or reconstruct allocation history.

Controlling design references: [75-d1c-implementation-gates.md](../../../docs/implementation/75-d1c-implementation-gates.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md).

**REQ-A598A5204F9F13A7005C-R165-01.** MUST treat current owner Ready as distinct from graph eligibility, structural verification or read-only inspection.

**TEST-A598A5204F9F13A7005C-R165-01 (NotRun; verifies REQ-A598A5204F9F13A7005C-R165-01).** Proposed NotRun: structurally complete archive with no independent allocation proof and healthy liveness; report no writable Ready.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Record current readiness evidence on exact target/configuration, recovery and authorization generations. Liveness may remain true while owner readiness becomes stale or read-only. Do not synthesize Ready by averaging health signals or substituting another target's prior probe.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [config.contract.md](../../samueldb-config/src/config.contract.md) · [reload.contract.md](../../samueldb-config/src/reload.contract.md).

**REQ-A598A5204F9F13A7005C-R193-01.** Current readiness must require matching generation, not cached healthy result.

**TEST-A598A5204F9F13A7005C-R193-01 (NotRun; verifies REQ-A598A5204F9F13A7005C-R193-01).** A is live and Ready at G; reload advances configuration while recovery qualification absent. Probe reports live/ready unresolved for new G; writer not admitted.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact readiness and health signal schema, owner freshness interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### OBS0-SCALAR selected local contract

Own health observation reducer on expected generation and observed generation plus independently supplied liveness Known<bool>, recovery, policy and readiness Known<bool>. Exact generation mismatch⇒ Stale; current explicit false recovery/policy/ready⇒ NotReady; unknown any required fact⇒ Unresolved; all true incl liveness ⇒ ObservedReady; liveness false⇒ NotReady. This is only synthetic observed state, not actual owner publication.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [298-p070-observability-redaction-and-counters.md](../../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [metrics.contract.md](metrics.contract.md) · [redaction.contract.md](redaction.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [logging.contract.md](logging.contract.md) · [tracing.contract.md](tracing.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-A598A5204F9F13A7005C-R195-01.** Liveness MUST NOT substitute for independent current recovery/policy/readiness.

**TEST-A598A5204F9F13A7005C-R195-01 (NotRun; verifies REQ-A598A5204F9F13A7005C-R195-01).** Expected G2 observed G1 all true ⇒ Stale; G2 live true recovery Unknown⇒Unresolved; G2 all true⇒ObservedReady not writer grant.

**Design handoff disposition:** OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-observability/src/health.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OBS0-SCALAR. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A598A5204F9F13A7005C-R196-01.** Preserve exact approved role crates/samueldb-observability/src/health.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A598A5204F9F13A7005C-R196-01 (NotRun; verifies REQ-A598A5204F9F13A7005C-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-observability/src/health.contract.md membership and scope OBS0-SCALAR with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev233 — isolated registered synthetic source roles

**REQ-A598A5204F9F13A7005C-R233-01.** Exact generation mismatch is Stale; explicit false facts dominate unknown, all independent true facts give ObservedReady only. No writer or open grant. Source selected only in independent scratch graph; ordinary workspace activation is held.

**TEST-A598A5204F9F13A7005C-R233-01 (NotRun in design; verifies REQ-A598A5204F9F13A7005C-R233-01).** Exercise matching selected local fixture and negative feature/custody controls; retain actual separate execution evidence. No hosted or production qualification.
