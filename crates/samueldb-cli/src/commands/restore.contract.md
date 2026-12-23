---
document_id: "SDB-DOC-8233BBF1CF4B2F3668D1"
title: "Rust contract: crates/samueldb-cli/src/commands/restore.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/restore.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/restore.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/restore.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8233BBF1CF4B2F3668D1-813FFB0E44","REQ-8233BBF1CF4B2F3668D1-6D2BA34116","REQ-8233BBF1CF4B2F3668D1-R154-01","REQ-8233BBF1CF4B2F3668D1-R154-02","REQ-8233BBF1CF4B2F3668D1-R165-01","REQ-8233BBF1CF4B2F3668D1-R193-01","REQ-8233BBF1CF4B2F3668D1-R195-01","REQ-8233BBF1CF4B2F3668D1-R196-01","REQ-8233BBF1CF4B2F3668D1-R196-02","REQ-8233BBF1CF4B2F3668D1-R235-01"]
test_ids: ["TEST-8233BBF1CF4B2F3668D1-A2E94225D0","TEST-8233BBF1CF4B2F3668D1-4F0E64211D","TEST-8233BBF1CF4B2F3668D1-66BC268FF8","TEST-8233BBF1CF4B2F3668D1-R154-01","TEST-8233BBF1CF4B2F3668D1-R154-02","TEST-8233BBF1CF4B2F3668D1-R165-01","TEST-8233BBF1CF4B2F3668D1-R193-01","TEST-8233BBF1CF4B2F3668D1-R195-01","TEST-8233BBF1CF4B2F3668D1-R196-01","TEST-8233BBF1CF4B2F3668D1-R196-02","TEST-8233BBF1CF4B2F3668D1-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58"]
prior_document_sha256: "0d3e08cf92067ec4104934a8c5ddcc8c9e9a3fed59c2482d14cc2261dd7d7df4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8ceb536064074eb3948bb325262294cd05e82ea67b41dd4bcdb4a90891c1776f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8233BBF1CF4B2F3668D1-813FFB0E44","REQ-8233BBF1CF4B2F3668D1-6D2BA34116"],"dependency":["TEST-8233BBF1CF4B2F3668D1-66BC268FF8"],"verification":["TEST-8233BBF1CF4B2F3668D1-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-8233BBF1CF4B2F3668D1-R154-01","test":"TEST-8233BBF1CF4B2F3668D1-R154-01","status":"NotRun"},{"requirement":"REQ-8233BBF1CF4B2F3668D1-R154-02","test":"TEST-8233BBF1CF4B2F3668D1-R154-02","status":"NotRun"},{"requirement":"REQ-8233BBF1CF4B2F3668D1-R165-01","test":"TEST-8233BBF1CF4B2F3668D1-R165-01","status":"NotRun"},{"requirement":"REQ-8233BBF1CF4B2F3668D1-R193-01","test":"TEST-8233BBF1CF4B2F3668D1-R193-01","status":"NotRun"},{"requirement":"REQ-8233BBF1CF4B2F3668D1-R195-01","test":"TEST-8233BBF1CF4B2F3668D1-R195-01","status":"NotRun"},{"requirement":"REQ-8233BBF1CF4B2F3668D1-R196-01","test":"TEST-8233BBF1CF4B2F3668D1-R196-01","status":"NotRun"},{"requirement":"REQ-8233BBF1CF4B2F3668D1-R196-02","test":"TEST-8233BBF1CF4B2F3668D1-R196-02","status":"NotRun"},{"requirement":"REQ-8233BBF1CF4B2F3668D1-R235-01","test":"TEST-8233BBF1CF4B2F3668D1-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Qualified stage/promotion owner adapter and exact invocation/receipt schema."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/restore.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/restore.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized manifest/frontier, isolated target path/profile and cutover approval → verified dry-run or staged restore and promotion receipt

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Inspect without source writes, verify protected chain and keys, restore in new writer incarnation, show result/cutoff and require separate promote with scope/fence; no raw disk rewrite or external replay.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
RestoreChainGap; KeyUnavailable; PromotionDenied; AuthorityUncertain.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Remove required segment and request preview: typed gap, source unchanged; qualified staged restore stays nonauthoritative until separately authorized promotion.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Apply binds verified staging incarnation, cutoff and expected destination generation. A dry run grants no writer authority. If the destination changes after verification, refuse without overwriting it; preserve private staging per retention policy.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**RequestPromotion(verified isolated stage identity, requested cutoff, current writer fence, approval) → authority result.** Confirm equal target/cut binding and complete staging proof before publication request. Promote stage once when owner confirms; changed expected fence refuses without partially replacing the live root. After decision-loss resolve by original stage and operation identity.

## Paired interface R091 · K01

[Integration rule K01](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k01) · [Counterpart](../../../../crates/samueldb-cli/src/commands/backup.contract.md).

**K01 consumer ← CLI Backup (crates/samueldb-cli/src/commands/backup.rs).** Match BackupCoverage to exact requested archive and cut, then require fresh destination scope and isolated staging; dry-run adds no promotion grant. Fixture: older valid cut evidence for a newer request refuses before target mutation and releases inspection handles.

## Implementation acceptance R095-OPS-05

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B05.** Verified stage A at cutoff 70 has exact promotion approval and destination writer fence E. Matching qualified owner may publish one result. Substitute stage B with same cutoff or advance destination to E+1 before promotion; both refuse with zero active writer replacements. Close staging only under owner cleanup and keep unknown decision separately resolvable.

## End-to-end schedule R099-O04-2

[Implementation schedule O04](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o04) · [Step 1](../../../../crates/samueldb-cli/src/commands/backup.contract.md#end-to-end-schedule-r099-o04-1) · [Step 3](../../../../apps/samueldb-admin/src/main.contract.md#end-to-end-schedule-r099-o04-3). Documentary acceptance only; not executed.

**O04 · Stage and compare.** Restore only approved exact C into isolated staging when recognized descriptor, target evidence and permissions agree; dry run never becomes a writer grant. After successful staging change live target generation: promotion must refuse and release temporary refs without replacing live root.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Restore signoff.** In a separately qualified restore fixture collect isolated staging identity/cut and actual target writer generation from owners. After verification change target generation before promote; assert zero publication and unchanged live root while isolated stage remains under cleanup policy. Dry-run status must not be counted as writer admission or actual promotion evidence.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Accept exact archived cut and isolated RestoreVerification from the backup authority, not CLI inspection text. Require current target scope and generation plus separately approved promotion before asking the owner to publish. Report owner cutoff and actual disposition only through scoped CLI output; missing chain, key, cutoff or approval blocks promotion without overwriting live root.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** A missing required archive segment or custody proof before staging gives unsupported/incomplete recovery and no destination mutation; retry only with repaired qualified evidence. A changed live writer fence after verified stage blocks promotion and leaves live root unchanged, with stage retained or cleaned by its owner. Uncertain post-submit outcome must resolve the exact original promotion before another attempt.

## Master clause reconciliation R117 M25-010

[Pinned master clause M25-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1170-L1170) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m25-010). Reviewed-partial; design only, runtime NotRun.

Bind verified isolated stage and cutoff to its target incarnation and fresh separate promotion authority. Restoring bytes to staging never proves normal writer readiness; require owning recovery/custody verification and qualified boundary publication. If destination changes before promotion, owner refusal must leave the current target intact and preserve staged data only under existing owner cleanup rules.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Backup/restore staging and promotion are excluded from direct G1-V; qualify only the named durable archive/cut, custody and destination control. Require actual RestoreVerification plus changed-target/fence refusal observed at owner, not inspection or a signature alone. Disable promotion absent any proof, with no writable P1R1 adoption or substitution of earlier cutoff.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Existing CLI→backup/migration/core edges may request isolated staged restore and checked promotion; no direct storage-native/WAL/recovery internals edge for writer activation. RestoreVerification does not grant live writer ownership. Missing owner promotion or exact qualified cut leaves stage private and no writer replacement.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**CLI restore-promotion worksheet.** Use separately qualified D1C/B1 fixture at verified isolate cut C, target expected generation E and explicit promotion approval. Compare actual owner result against independent stage identity and target snapshot. In negative control change live target generation after stage; assert zero promoted roots, no path substitution and owner-governed stage cleanup. Retain separately dry-run report and real promotion evidence; no protected P1R1 writer in scope.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8233BBF1CF4B2F3668D1-813FFB0E44 | 12 | requirement_group |
| REQ-8233BBF1CF4B2F3668D1-6D2BA34116 | 17 | requirement_group |
| TEST-8233BBF1CF4B2F3668D1-A2E94225D0 | 22 | evidence_group |
| TEST-8233BBF1CF4B2F3668D1-4F0E64211D | 55 | evidence_group |
| TEST-8233BBF1CF4B2F3668D1-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: **RequestPromotion(verified isolated stage identity, requested cutoff, current writer fence, approval) → authority result.** Confirm equal target/cut binding and complete staging proof before publication request. Promote stage once when owner confirms; changed expected fence refuses without partially replacing the live root. After decision-loss resolve by original stage and operation identity. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Inspect without source writes, verify protected chain and keys, restore in new writer incarnation, show result/cutoff and require separate promote with scope/fence; no raw disk rewrite or external replay.; existing IDs REQ-8233BBF1CF4B2F3668D1-813FFB0E44, REQ-8233BBF1CF4B2F3668D1-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: **Dependency guard:** Existing CLI→backup/migration/core edges may request isolated staged restore and checked promotion; no direct storage-native/WAL/recovery internals edge for writer activation. RestoreVerification does not grant live writer ownership. Missing owner promotion or exact qualified cut leaves stage private and no writer replacement.; existing IDs TEST-8233BBF1CF4B2F3668D1-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R112; L72: **Failure decisions:** A missing required archive segment or custody proof before staging gives unsupported/incomplete recovery and no destination mutation; retry only with repaired qualified evidence. A changed live writer fence after verified stage blocks promotion and leaves live root unchanged, with stage retained or cleaned by its owner. Uncertain post-submit outcome must resolve the exact original promotion before another attempt. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: **CLI restore-promotion worksheet.** Use separately qualified D1C/B1 fixture at verified isolate cut C, target expected generation E and explicit promotion approval. Compare actual owner result against independent stage identity and target snapshot. In negative control change live target generation after stage; assert zero promoted roots, no path substitution and owner-governed stage cleanup. Retain separately dry-run report and real promotion evidence; no protected P1R1 writer in scope.; existing IDs TEST-8233BBF1CF4B2F3668D1-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8233BBF1CF4B2F3668D1-813FFB0E44, REQ-8233BBF1CF4B2F3668D1-6D2BA34116 and existing verification identifiers TEST-8233BBF1CF4B2F3668D1-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CLI isolated restore preview, staging and separately approved promotion receipt.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-8233BBF1CF4B2F3668D1-R154-01.** MUST keep restore-chain inspection read-only and refuse missing required segments before staging or touching source

**TEST-8233BBF1CF4B2F3668D1-R154-01 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R154-01).** NotRun: remove required archive segment and compare source digest before/after preview; assert RestoreChainGap

**REQ-8233BBF1CF4B2F3668D1-R154-02.** MUST require separately bound promotion authorization and expected fence for a staged restore rather than infer from staging receipt

**TEST-8233BBF1CF4B2F3668D1-R154-02 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R154-02).** NotRun: stage successful restore then change expected writer fence before promotion; assert no target cutover

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. The R154 generic separately approved promotion clause does not apply to archive-id1, where exact read-only inspection is the only target result. Request must preserve named explicit selector, expected archive identity and returned allocation/last physical record from backup owner. No nearest cutoff, writer approval route, fresh StoreID import or later-history disclosure.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [Cargo.toml.contract.md](../../../../Cargo.toml.contract.md).

**REQ-8233BBF1CF4B2F3668D1-R165-01.** MUST reject promotion as unsupported for archive-id1 and preserve exact inspected selector.

**TEST-8233BBF1CF4B2F3668D1-R165-01 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R165-01).** Proposed NotRun: synthetic AllocationThrough result has F/E same as prior commit but later H; presentation shows distinct read-only cutoff, no terminal receipt or promotion.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Treat inspect, stage and promote as distinct command modes with distinct required owner evidence. A promotion request cannot use a stage descriptor alone: the operation identity, target binding, approval and current expected scope must be matched to the owner profile; read-only archive-id1 forbids promotion regardless of supplied fields.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [backup.contract.md](backup.contract.md) · [status.contract.md](status.contract.md).

**REQ-8233BBF1CF4B2F3668D1-R193-01.** An inspection or stage outcome cannot be cast into promotion authorization.

**TEST-8233BBF1CF4B2F3668D1-R193-01 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R193-01).** Stage A at cut 42, supply matching stage ID with promotion approval intended for B; reject before writer access. Same A in archive-id1 also refuses promotion.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Qualified stage/promotion owner adapter and exact invocation/receipt schema..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator restore, exact ordered mode enum list [Inspect, Stage, Promote, Resolve], capability category RestoreWorkflow, executable=false. For successful catalog parse of restore describe return that descriptor; no external inputs beyond the already parsed group. Promotion separately qualified; descriptor does not make archive-id1 promotable. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-8233BBF1CF4B2F3668D1-R195-01.** The restore static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-8233BBF1CF4B2F3668D1-R195-01 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R195-01).** Fixture restore describe returns [Inspect, Stage, Promote, Resolve] and RestoreWorkflow; executable=false; restore apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/restore.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8233BBF1CF4B2F3668D1-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/restore.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8233BBF1CF4B2F3668D1-R196-01 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/restore.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing restore group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-8233BBF1CF4B2F3668D1-R196-02.** CLI1 inherited commands/restore role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-8233BBF1CF4B2F3668D1-R196-02 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R196-02).** CLI1-INHERIT-commands-restore: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static restore catalogue descriptor

**REQ-8233BBF1CF4B2F3668D1-R235-01.** Only the selected closed restore group maps to RestoreWorkflow and exact ordered Inspect/Stage/Promote/Resolve mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-8233BBF1CF4B2F3668D1-R235-01 (NotRun; verifies REQ-8233BBF1CF4B2F3668D1-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including restore, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
