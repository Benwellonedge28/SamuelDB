---
document_id: "SDB-DOC-DC99DD93A7428B97AC65"
title: "Rust contract: crates/samueldb-cli/src/commands/status.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/status.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/status.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/status.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DC99DD93A7428B97AC65-813FFB0E44","REQ-DC99DD93A7428B97AC65-6D2BA34116","REQ-DC99DD93A7428B97AC65-R154-01","REQ-DC99DD93A7428B97AC65-R154-02","REQ-DC99DD93A7428B97AC65-R165-01","REQ-DC99DD93A7428B97AC65-R193-01","REQ-DC99DD93A7428B97AC65-R195-01","REQ-DC99DD93A7428B97AC65-R196-01","REQ-DC99DD93A7428B97AC65-R196-02","REQ-DC99DD93A7428B97AC65-R235-01"]
test_ids: ["TEST-DC99DD93A7428B97AC65-A2E94225D0","TEST-DC99DD93A7428B97AC65-A7E75369AE","TEST-DC99DD93A7428B97AC65-C887F60636","TEST-DC99DD93A7428B97AC65-R154-01","TEST-DC99DD93A7428B97AC65-R154-02","TEST-DC99DD93A7428B97AC65-R165-01","TEST-DC99DD93A7428B97AC65-R193-01","TEST-DC99DD93A7428B97AC65-R195-01","TEST-DC99DD93A7428B97AC65-R196-01","TEST-DC99DD93A7428B97AC65-R196-02","TEST-DC99DD93A7428B97AC65-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "e8f2d44c06fbf2057fde94adafb4ea6359fa49650e92fa6dd4fdd69c3f9a42e3"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "df4a3e761dbfacd159f949c42f8a27ad499a593d54cc735c8cc25cd414a66ac6"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DC99DD93A7428B97AC65-813FFB0E44","REQ-DC99DD93A7428B97AC65-6D2BA34116"],"dependency":["TEST-DC99DD93A7428B97AC65-C887F60636"],"verification":["TEST-DC99DD93A7428B97AC65-C887F60636"]}}
paired_requirement_tests: [{"requirement":"REQ-DC99DD93A7428B97AC65-R154-01","test":"TEST-DC99DD93A7428B97AC65-R154-01","status":"NotRun"},{"requirement":"REQ-DC99DD93A7428B97AC65-R154-02","test":"TEST-DC99DD93A7428B97AC65-R154-02","status":"NotRun"},{"requirement":"REQ-DC99DD93A7428B97AC65-R165-01","test":"TEST-DC99DD93A7428B97AC65-R165-01","status":"NotRun"},{"requirement":"REQ-DC99DD93A7428B97AC65-R193-01","test":"TEST-DC99DD93A7428B97AC65-R193-01","status":"NotRun"},{"requirement":"REQ-DC99DD93A7428B97AC65-R195-01","test":"TEST-DC99DD93A7428B97AC65-R195-01","status":"NotRun"},{"requirement":"REQ-DC99DD93A7428B97AC65-R196-01","test":"TEST-DC99DD93A7428B97AC65-R196-01","status":"NotRun"},{"requirement":"REQ-DC99DD93A7428B97AC65-R196-02","test":"TEST-DC99DD93A7428B97AC65-R196-02","status":"NotRun"},{"requirement":"REQ-DC99DD93A7428B97AC65-R235-01","test":"TEST-DC99DD93A7428B97AC65-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact status projection schemas and authorized observation interfaces."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/status.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/status.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Phase, cause, scope and known decision → safe structured error/outcome code

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve known abort vs commit vs unknown, category and advice; redact untrusted payload

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Do not map unsupported/denied/unknown to success

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Transport loss after decision carries Resolve advice not safe fresh replay
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Project authority evidence separately from local delivery. Timeout with verified abort and timeout without receipt differ; preserve unresolved identity and resolution advice for the latter. Client cancellation cannot prove rollback.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-010](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-010).

Show audit projection only from authorized scoped authority evidence. Local command logs and successful exit cannot prove immutable source audit inclusion. If scope changes between receipt resolution and display, redact governed fields or refuse output rather than displaying a cached report.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**MapExit(command disposition, finite output delivery) → existing versioned exit class.** Keep local output failure separate from authoritative disposition. A flushed authorized committed envelope is success; broken output after a commit uses the registered local failure class and preserves lookup evidence, not a claim that retry is safe.

## Paired interface R092 · U01

[Integration rule U01](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u01) · [Counterpart](../../../../crates/samueldb-cli/src/commands/query.contract.md).

**U01 consumer ← CLI Query (crates/samueldb-cli/src/commands/query.rs).** Verify QueryCompletion class and finite output completion before using existing exit registry; do not derive abort or transaction rollback from sink status. An owner terminal result plus short write gives the local output failure class; local waiter exit releases its resources without altering owner evidence.

## Paired interface R093 · U10

[Integration rule U10](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u10) · [Counterpart](../../../../crates/samueldb-security/src/audit.contract.md).

**U10 consumer ← Security Audit (crates/samueldb-security/src/audit.rs).** Render status only from currently authorized projected audit/decision evidence. A matching visible correlation does not resolve missing writer evidence; expired disclosure cannot return older raw details. Close inspection permit on one terminal projection or refusal.

## Implementation acceptance R094-OPS-06

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CLI-A03.** Resolve a previously admitted operation twice: first with verified owner abort, second fixture with no actual decision evidence and only closed channel. Assert known rejection versus unknown/lookup eligibility if authorized under existing exit map; the two cases may not share definitive cancel class. No fresh mutation, identity or extra receipt is generated by mapping.

## End-to-end schedule R098-O04-3

[Implementation schedule O04](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o04) · [Step 1](../../../../crates/samueldb-client/src/transaction.contract.md#end-to-end-schedule-r098-o04-1) · [Step 2](../../../../crates/samueldb-server/src/request.contract.md#end-to-end-schedule-r098-o04-2). Documentary acceptance only; not executed.

**O04 · Report.** Before exact owner lookup record unknown for the interrupted response; later authorized K,D receipt changes user-visible disposition according to existing profile map. An unauthorized caller receives no hidden receipt, and a wrong digest cannot be used for a fresh write. Close lookup and output leases without changing owner receipt retention.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Disposition projection sign-off.** Capture authorized exact K,D owner lookup and independently decode the emitted finite status envelope. Before verified lookup, response loss is unknown; after authorized receipt it may show that exact disposition. Wrong digest/unauthorized lookup must disclose no original receipt or trigger a new operation. Track lookup/presentation releases outside the owner receipt.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Use existing client/core routed disposition and exact original scoped lookup identity; no direct decision-store import. Bind visible status to authorized evidence before mapping through TypedExit. Separate finite sink failure from verified authority decision. Missing, conflicting or stale receipt evidence leaves unresolved or nondisclosing refusal, never a synthetic abort or permission to replay.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Lost response with no authoritative decision stays unresolved, not canceled or failed effect; authorized exact tuple lookup may recover result. Wrong digest/scope must return governed refusal without hidden receipt detail or re-execution. Output failure after that lookup releases presentation resources, changes no owner disposition and permits only another allowed read of the same evidence.

## Master clause reconciliation R120 M53-022

[Pinned master clause M53-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3063-L3063) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m53-022). Reviewed-partial; design only, runtime NotRun.

Expose scoped transaction facts without interpreting financial/business correctness: confirmed database commit can support application reconciliation but is not evidence the posting met accounting rules. Unresolved decisions remain unresolved until authorized original owner lookup. Never synthesize successful business confirmation from CLI delivery status or infer bookkeeping completion from a read-only projection.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Finite status projection independently requires registered output/outcome categories and authorized owner evidence appropriate to each profile. G1-V can describe its local result but cannot qualify durable restart lookup. If remote owner resolution is unproved, preserve unresolved or refusal and do not synthesize terminal disposition or advise fresh write after loss.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** CLI receives authorized original-operation disposition through client/core projections; do not directly import transaction or WAL receipt storage to resolve or fabricate status. Preserve typed owner evidence and nondisclosing scope. If proof absent, report unknown/refusal and authorized lookup advice, not output success or fresh retry regardless of transport symptoms.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Opaque outcome worksheet.** For separately qualified SDK-O1 route and compatible durable owner, record exact original identity in authorized operation resolution, interrupt transport delivery and compare before-lookup unknown with independent owner receipt discovered through valid lookup. Wrong digest and wrong scope controls reveal no unrelated receipt and issue zero writes. Keep owner evidence and CLI exit/projection witnesses distinct.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-017

**Cli outcome identity.**

- **Input and exact expected result:** For original qualified SDK-O1 typed write with coefficient 123450 scale 4, resolve same independently verified canonical operation identity when scoped receipt is eligible. A changed required projection or wrong semantic digest is not the exact original effect.
- **Scope, failure and reviewer evidence:** Wrong scope/expired retained evidence yields permitted unavailable/unknown or refusal, not rounding to derive a lookup key or dispatching retry. Keep independent owner receipt and projected CLI record separate; release lookup resources after output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L117: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DC99DD93A7428B97AC65-813FFB0E44 | 12 | requirement_group |
| REQ-DC99DD93A7428B97AC65-6D2BA34116 | 17 | requirement_group |
| TEST-DC99DD93A7428B97AC65-A2E94225D0 | 22 | evidence_group |
| TEST-DC99DD93A7428B97AC65-A7E75369AE | 67 | evidence_group |
| TEST-DC99DD93A7428B97AC65-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: **MapExit(command disposition, finite output delivery) → existing versioned exit class.** Keep local output failure separate from authoritative disposition. A flushed authorized committed envelope is success; broken output after a commit uses the registered local failure class and preserves lookup evidence, not a claim that retry is safe. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Preserve known abort vs commit vs unknown, category and advice; redact untrusted payload; existing IDs REQ-DC99DD93A7428B97AC65-813FFB0E44, REQ-DC99DD93A7428B97AC65-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R128; L102: **Dependency guard:** CLI receives authorized original-operation disposition through client/core projections; do not directly import transaction or WAL receipt storage to resolve or fabricate status. Preserve typed owner evidence and nondisclosing scope. If proof absent, report unknown/refusal and authorized lookup advice, not output success or fresh retry regardless of transport symptoms.; existing IDs TEST-DC99DD93A7428B97AC65-C887F60636 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: **Failure decisions:** Lost response with no authoritative decision stays unresolved, not canceled or failed effect; authorized exact tuple lookup may recover result. Wrong digest/scope must return governed refusal without hidden receipt detail or re-execution. Output failure after that lookup releases presentation resources, changes no owner disposition and permits only another allowed read of the same evidence. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R132; L108: **Opaque outcome worksheet.** For separately qualified SDK-O1 route and compatible durable owner, record exact original identity in authorized operation resolution, interrupt transport delivery and compare before-lookup unknown with independent owner receipt discovered through valid lookup. Wrong digest and wrong scope controls reveal no unrelated receipt and issue zero writes. Keep owner evidence and CLI exit/projection witnesses distinct.; existing IDs TEST-DC99DD93A7428B97AC65-C887F60636 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DC99DD93A7428B97AC65-813FFB0E44, REQ-DC99DD93A7428B97AC65-6D2BA34116 and existing verification identifiers TEST-DC99DD93A7428B97AC65-C887F60636 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Safe outcome and retry-advice projection from known decision evidence.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-DC99DD93A7428B97AC65-R154-01.** MUST distinguish success, definitive abort and unknown independently from transport status or syntactically successful response

**TEST-DC99DD93A7428B97AC65-R154-01 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R154-01).** NotRun: project a disconnected request with unresolved commit and assert Resolve advice, not success or fresh replay

**REQ-DC99DD93A7428B97AC65-R154-02.** MUST redact unauthorized details before emitting status and never use token possession as proof of receipt visibility

**TEST-DC99DD93A7428B97AC65-R154-02 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R154-02).** NotRun: provide private operation ID in denied response and assert code remains nondisclosing with identifier absent

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Status projection distinguishes compile/graph eligibility, actual owner liveness, qualified Ready, historical original-key disposition, artifact published, and inspection verified. Archive target read-only is never ordinary writer-ready. A lost result is unknown and lookup remains current-authorized original identity only; do not infer absent receipt or no previous effect.

Controlling design references: [75-d1c-implementation-gates.md](../../../../docs/implementation/75-d1c-implementation-gates.md) · [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

**REQ-DC99DD93A7428B97AC65-R165-01.** MUST present separate owner result classes without collapsing pending lookup or read-only inspection into Ready.

**TEST-DC99DD93A7428B97AC65-R165-01 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R165-01).** Proposed NotRun: aggregate inert status records for blocked durable build, qualified read-only inspection and unknown original outcome; each keeps distinct status and no generic Ready.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Status consumes separately scoped observations from each owner. Distinguish evidence absence, stale observation and observed owner state; no missing field is interpreted as false or zero. Receipt lookup is explicitly authorized to the target and operation, independently of the displayed readiness.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [backup.contract.md](backup.contract.md) · [restore.contract.md](restore.contract.md).

**REQ-DC99DD93A7428B97AC65-R193-01.** Status must preserve each observation's scope and validity rather than aggregate into one success bit.

**TEST-DC99DD93A7428B97AC65-R193-01 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R193-01).** Archived cut is verified read-only; receipt lookup denied and live readiness evidence absent. Output remains historical inspection with receipt details suppressed and no Ready assertion.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact status projection schemas and authorized observation interfaces..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator status, exact ordered mode enum list [Inspect, Resolve], capability category ScopedStatus, executable=false. For successful catalog parse of status describe return that descriptor; no external inputs beyond the already parsed group. No current owner readiness, operation identity or receipt state exposed. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [user.contract.md](user.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-DC99DD93A7428B97AC65-R195-01.** The status static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-DC99DD93A7428B97AC65-R195-01 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R195-01).** Fixture status describe returns [Inspect, Resolve] and ScopedStatus; executable=false; status apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/status.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DC99DD93A7428B97AC65-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/status.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-DC99DD93A7428B97AC65-R196-01 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/status.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing status group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-DC99DD93A7428B97AC65-R196-02.** CLI1 inherited commands/status role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-DC99DD93A7428B97AC65-R196-02 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R196-02).** CLI1-INHERIT-commands-status: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static status catalogue descriptor

**REQ-DC99DD93A7428B97AC65-R235-01.** Only the selected closed status group maps to ScopedStatus and exact ordered Inspect/Resolve mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-DC99DD93A7428B97AC65-R235-01 (NotRun; verifies REQ-DC99DD93A7428B97AC65-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including status, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
