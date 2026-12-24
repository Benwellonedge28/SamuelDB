---
document_id: "SDB-DOC-634E1D018547F20B82ED"
title: "Rust contract: crates/samueldb-observability/src/logging.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/src/logging.rs"
contract_level: 4
design_path: "crates/samueldb-observability/src/logging.contract.md"
implementation_path: "crates/samueldb-observability/src/logging.rs"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-634E1D018547F20B82ED-813FFB0E44","REQ-634E1D018547F20B82ED-6D2BA34116","REQ-634E1D018547F20B82ED-R154-01","REQ-634E1D018547F20B82ED-R154-02","REQ-634E1D018547F20B82ED-R193-01","REQ-634E1D018547F20B82ED-R195-01","REQ-634E1D018547F20B82ED-R196-01"]
test_ids: ["TEST-634E1D018547F20B82ED-A2E94225D0","TEST-634E1D018547F20B82ED-054E306228","TEST-634E1D018547F20B82ED-462CB555EF","TEST-634E1D018547F20B82ED-R154-01","TEST-634E1D018547F20B82ED-R154-02","TEST-634E1D018547F20B82ED-R193-01","TEST-634E1D018547F20B82ED-R195-01","TEST-634E1D018547F20B82ED-R196-01"]
referenced_requirement_ids: ["F26","F52","F74","P099"]
prior_document_sha256: "d2e38d2a7107a65cb571f7519c7db8bb1725a81110b1d2a2fda6cff71526c0f8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "97797f718f6f4a0c7b35ef7f67a8ecdb742d5ea66af5da55fadb01c335418059"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-634E1D018547F20B82ED-813FFB0E44","REQ-634E1D018547F20B82ED-6D2BA34116"],"dependency":["TEST-634E1D018547F20B82ED-462CB555EF"],"verification":["TEST-634E1D018547F20B82ED-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-634E1D018547F20B82ED-R154-01","test":"TEST-634E1D018547F20B82ED-R154-01","status":"NotRun"},{"requirement":"REQ-634E1D018547F20B82ED-R154-02","test":"TEST-634E1D018547F20B82ED-R154-02","status":"NotRun"},{"requirement":"REQ-634E1D018547F20B82ED-R193-01","test":"TEST-634E1D018547F20B82ED-R193-01","status":"NotRun"},{"requirement":"REQ-634E1D018547F20B82ED-R195-01","test":"TEST-634E1D018547F20B82ED-R195-01","status":"NotRun"},{"requirement":"REQ-634E1D018547F20B82ED-R196-01","test":"TEST-634E1D018547F20B82ED-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact record schema, bounded sink protocol and retry/admission policy."}
r195_review: {"disposition":"OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["OBS0-SCALAR: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-observability/src/logging.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-observability/src/logging.rs` · **Owner:** [observability authority](../../../docs/implementation/crates/observability.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F26](../../../docs/implementation/features/F26.md), [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped runtime/case evidence → bounded redacted diagnostic/typed output

This file operates inside the observability boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Suppress unauthorized details; no fabricated success

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Malformed or sensitive fixture cannot appear in emitted diagnostic; cap cardinality
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Emit bounded trial lifecycle evidence with attempt/owner generation and qualitative outcome. Never include source expressions, key values or scope-external sample identities. Failed telemetry does not waive safety or permit unsupported automatic action.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M24-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m24-002).

Represent structured events by allowlisted event ID, severity, bounded correlation and typed projected fields; filter at intake before serialization. Inject a string containing LF in an approved field: it remains one structured event and cannot alter severity or manufacture another event.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**EmitStructured(event kind, typed permitted fields, generation, bounded sink) → accepted local event or observational drop.** Sanitize and serialize approved fields before sink dispatch; if quota expires release the event without affecting request outcome. One permitted multiline value remains one structured record; forbidden credentials never enter the log buffer.

## Paired interface R091 · K11

[Integration rule K11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k11) · [Counterpart](../../../crates/samueldb-security/src/audit.contract.md).

**K11 producer → Security Audit (crates/samueldb-security/src/audit.rs).** A bounded structured correlation projection may reference an observation phase only. It carries no authorization or terminal decision and cannot mint audit receipts. Forbidden fields stay out of this projection and its buffers are dropped on sink rejection.

## Implementation acceptance R096-OPS-15

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C15.** In an approved structured log schema one permitted multiline field remains one record with unchanged level and event ID. Include a prohibited field and exhaust sink quota in variants: no prohibited bytes and no partially qualified remote export. Drop private staging and keep original user operation outcome unaffected.

## End-to-end schedule R101-O05-1

[Implementation schedule O05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o05) · [Step 2](../../../crates/samueldb-observability/src/metrics.contract.md#end-to-end-schedule-r101-o05-2) · [Step 3](../../../crates/samueldb-cli/src/commands/diagnostics.contract.md#end-to-end-schedule-r101-o05-3). Documentary acceptance only; not executed.

**O05 · Emit approved observation.** Emit one typed event carrying projected values only; forbidden field changes leave emitted evidence identical. A multi-line approved value remains one record. Retire staged log buffer when quota or sink rejects, without changing operation decision.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Structured-event sign-off.** Observe owner outcome and governed sink independently. One approved multiline value must encode as one event; paired hidden-field variants must emit identical permitted projection. When sink quota refuses, confirm reservation return without rewriting user result. A filtered dashboard is not the only oracle for sink contents.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Use registered event fields and typed projected context from source owners; remove private fields before formatting/reservation handoff to qualified sink. If sink/allowance is unavailable, drop observational event with no raw fallback or changes to operation result. A visible log message cannot substitute for the decision-owner receipt or audit authority.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unknown field exposure omits/refuses before serialization; quota/sink failure after projection may drop observational event according to profile and return staging memory. Do not output raw payload or manufacture audit/commit evidence after loss. Resume only with qualified audience/allowance; never rerun the source operation solely to recreate lost telemetry.

## Master clause reconciliation R118 M24-002

[Pinned master clause M24-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1140-L1140) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m24-002). Reviewed-partial; design only, runtime NotRun.

Treat structured log event type and qualified field schema as immutable within its emitted version, not values derived from caller text. A message-field newline can only be represented within the value, never create another event or switch severity. Unknown field provenance is rejected or omitted before the sink; logging an error cannot carry private source buffers or substitute for a durable audit record.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** A qualified profile needs safe failures and evidence, not automatically hosted structured logging. Scoped logging requires actual allowlist/egress controls plus denied fields, terminal-outcome separation and sink-failure accounting. If missing, disable unsafe log sinks/fields; requalify by schema version and policy audience without replacing owner's audit evidence.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Record bounded projected observations supplied by owners using allowed core/resource/error seams; not direct security/audit/transaction/credential internals to read denied fields or determine outcome. If approval, sink or bounded shape missing, suppress/drop per profile, with no leakage or effect rewrite.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Structured report worksheet.** Put permitted text including newline in one authorized typed event and independently verify one structured output entry with unchanged event class. Add prohibited attributes and induce sink quota refusal; no credential bytes or output bypass and quota cleanup. Record projected payload shape, sink receipt/none and independently unchanged authoritative operation state.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L1: Rust contract: crates/samueldb-observability/src/logging.rs | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-634E1D018547F20B82ED-813FFB0E44 | 12 | requirement_group |
| REQ-634E1D018547F20B82ED-6D2BA34116 | 17 | requirement_group |
| TEST-634E1D018547F20B82ED-A2E94225D0 | 22 | evidence_group |
| TEST-634E1D018547F20B82ED-054E306228 | 61 | evidence_group |
| TEST-634E1D018547F20B82ED-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **EmitStructured(event kind, typed permitted fields, generation, bounded sink) → accepted local event or observational drop.** Sanitize and serialize approved fields before sink dispatch; if quota expires release the event without affecting request outcome. One permitted multiline value remains one structured record; forbidden credentials never enter the log buffer. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts; existing IDs REQ-634E1D018547F20B82ED-813FFB0E44, REQ-634E1D018547F20B82ED-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: **Dependency/authority guard:** Record bounded projected observations supplied by owners using allowed core/resource/error seams; not direct security/audit/transaction/credential internals to read denied fields or determine outcome. If approval, sink or bounded shape missing, suppress/drop per profile, with no leakage or effect rewrite.; existing IDs TEST-634E1D018547F20B82ED-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: **Failure decisions:** Unknown field exposure omits/refuses before serialization; quota/sink failure after projection may drop observational event according to profile and return staging memory. Do not output raw payload or manufacture audit/commit evidence after loss. Resume only with qualified audience/allowance; never rerun the source operation solely to recreate lost telemetry. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Structured report worksheet.** Put permitted text including newline in one authorized typed event and independently verify one structured output entry with unchanged event class. Add prohibited attributes and induce sink quota refusal; no credential bytes or output bypass and quota cleanup. Record projected payload shape, sink receipt/none and independently unchanged authoritative operation state.; existing IDs TEST-634E1D018547F20B82ED-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-634E1D018547F20B82ED-813FFB0E44, REQ-634E1D018547F20B82ED-6D2BA34116 and existing verification identifiers TEST-634E1D018547F20B82ED-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Owner-projected structured event and approved sink → bounded redacted record. Design boundary, not a verified Rust API.

Controlling and related design paths: [observability.md](../../../docs/implementation/crates/observability.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F26.md](../../../docs/implementation/features/F26.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md).

### Normative behaviour and paired acceptance

**REQ-634E1D018547F20B82ED-R154-01.** MUST not leak hidden fields through fallback serialization or sink errors

**TEST-634E1D018547F20B82ED-R154-01 (NotRun; verifies REQ-634E1D018547F20B82ED-R154-01).** Event has allowed operation code and denied credential; sink fails; retry/error diagnostic must not expose credential in raw debug output. (NotRun).

**REQ-634E1D018547F20B82ED-R154-02.** MUST distinguish terminal owner decision from transport or request observation

**TEST-634E1D018547F20B82ED-R154-02 (NotRun; verifies REQ-634E1D018547F20B82ED-R154-02).** Append sent, reply lost; log event outcome Unknown, never success or retry as new transaction; count sink failure independently. (NotRun).

### Applicability and remaining decisions

Later scoped logging/egress. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Build a structured logging record from redacted authorized projection and independent observed terminal outcome. Sink retries may retry only the same allowed projected record while policy remains current, never repeat database action or use raw debug fallback; sink errors have their own observation.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [redaction.contract.md](redaction.contract.md) · [audit.contract.md](../../samueldb-security/src/audit.contract.md).

**REQ-634E1D018547F20B82ED-R193-01.** Logging retries cannot trigger owner effects or bypass redaction.

**TEST-634E1D018547F20B82ED-R193-01 (NotRun; verifies REQ-634E1D018547F20B82ED-R193-01).** Commit succeeds then log sink refuses; retry projected record after its grant revoked suppresses export; database receipt unchanged, no raw fallback or new commit.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact record schema, bounded sink protocol and retry/admission policy..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### OBS0-SCALAR selected local contract

Own immutable fixed LogFact {outcome, phase, delivery} derived from synthetic typed diagnostics; phase tags Admission|Running|Terminal and terminal state supplied by observer, not inferred. Permit terminal-known business disposition only if phase=Terminal, otherwise outcome Unknown separate from phase; contradictory supplied terminal fact in preterminal phase refuses as InvalidObservation. No message strings, timestamps, sink, retry or raw fallback.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [298-p070-observability-redaction-and-counters.md](../../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [metrics.contract.md](metrics.contract.md) · [redaction.contract.md](redaction.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [health.contract.md](health.contract.md) · [tracing.contract.md](tracing.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-634E1D018547F20B82ED-R195-01.** Log fact MUST not convert preterminal phase or local delivery into owner outcome.

**TEST-634E1D018547F20B82ED-R195-01 (NotRun; verifies REQ-634E1D018547F20B82ED-R195-01).** Phase Running with Committed outcome ⇒ InvalidObservation; Terminal Committed + Failed delivery returns both without rewriting owner state or replaying action.

**Design handoff disposition:** OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-observability/src/logging.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OBS0-SCALAR. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-634E1D018547F20B82ED-R196-01.** Preserve exact approved role crates/samueldb-observability/src/logging.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-634E1D018547F20B82ED-R196-01 (NotRun; verifies REQ-634E1D018547F20B82ED-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-observability/src/logging.contract.md membership and scope OBS0-SCALAR with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev233 — isolated registered synthetic source roles

**REQ-634E1D018547F20B82ED-R233-01.** Fixed LogFact validates known outcome only at Terminal phase; delivery failure never rewrites committed outcome. No sink, timestamps or raw fallback. Source selected only in independent scratch graph; ordinary workspace activation is held.

**TEST-634E1D018547F20B82ED-R233-01 (NotRun in design; verifies REQ-634E1D018547F20B82ED-R233-01).** Exercise matching selected local fixture and negative feature/custody controls; retain actual separate execution evidence. No hosted or production qualification.
