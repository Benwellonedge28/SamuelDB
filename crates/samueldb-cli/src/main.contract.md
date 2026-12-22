---
document_id: "SDB-DOC-DA19B0AF2EB523FC77D1"
title: "Rust contract: crates/samueldb-cli/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cli/src/main.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/main.contract.md"
implementation_path: "crates/samueldb-cli/src/main.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DA19B0AF2EB523FC77D1-813FFB0E44","REQ-DA19B0AF2EB523FC77D1-6D2BA34116","REQ-DA19B0AF2EB523FC77D1-R154-01","REQ-DA19B0AF2EB523FC77D1-R154-02"]
test_ids: ["TEST-DA19B0AF2EB523FC77D1-A2E94225D0","TEST-DA19B0AF2EB523FC77D1-054E306228","TEST-DA19B0AF2EB523FC77D1-FCECD3959D","TEST-DA19B0AF2EB523FC77D1-R154-01","TEST-DA19B0AF2EB523FC77D1-R154-02"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "7b17d8bdf919bedc28882a0bf3096ed600d46c72b718d0c1c07e8597bb3c6883"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1eb540c74abf99cfa35588d97bf01a8ab432a969e1a5ebdbf94a6b1b22a60188"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DA19B0AF2EB523FC77D1-813FFB0E44","REQ-DA19B0AF2EB523FC77D1-6D2BA34116"],"dependency":["TEST-DA19B0AF2EB523FC77D1-FCECD3959D"],"verification":["TEST-DA19B0AF2EB523FC77D1-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-DA19B0AF2EB523FC77D1-R154-01","test":"TEST-DA19B0AF2EB523FC77D1-R154-01","status":"NotRun"},{"requirement":"REQ-DA19B0AF2EB523FC77D1-R154-02","test":"TEST-DA19B0AF2EB523FC77D1-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-cli/src/main.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/main.rs` · **Owner:** [cli authority](../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../docs/implementation/features/F20.md), [F26](../../../docs/implementation/features/F26.md), [F55](../../../docs/implementation/features/F55.md), [F58](../../../docs/implementation/features/F58.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved configuration, provider registry and authority evidence → composed ready façade/entry point

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or not ready until recovery qualifies; no business decisions in launcher

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupted readiness never accepts writes early
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Validate format and sink before dispatch, and reserve request identity before calling authority. A flush failure after known commit is a delivery failure: keep terminal evidence available through scoped lookup and do not suggest resubmission as a fresh operation.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M28-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m28-002).

Test public CLI admission with a literal option value beginning with a dash and a separately declared input delimiter; an ambiguous invocation must refuse, not switch operation mode. Exact-value display is separate from shell lexing and may not become a storage edit path.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**RunFiniteCommand(parsed input, checked output profile, sink, qualified owner factory) → process result.** Validate formatting envelope before obtaining execution scope, then dispatch once and close runtime leases on every outcome. A supported command with exactly one final envelope succeeds when flushed; an unsupported output request never opens a writer, and failed post-commit flush cannot undo the commit.

## Paired interface R089 · O04

[Integration rule O04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o04) · [Counterpart](../../../crates/samueldb-cli/src/output.contract.md).

**O04 producer → CLI Output (crates/samueldb-cli/src/output.rs).** Validate compatible projection before owner dispatch, then pass exact checked owner disposition and selected output budget; do not translate failures twice. Fixture: unsupported profile reaches no owner; known commit reaches renderer even if stdout later fails. Runtime leases are released independently of the emission status.

## Implementation acceptance R097-OPS-03

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D03.** Call one authorized finite command with output fault after exact owner commit and before flush; execution count remains one and published owner receipt stays original. Retry the same invocation identity through authorized resolution, not new write. Invalid output profile failure before dispatch gives count zero and does not allocate a writer.

## End-to-end schedule R098-O05-1

[Implementation schedule O05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o05) · [Step 2](../../../crates/samueldb-cli/src/output.contract.md#end-to-end-schedule-r098-o05-2) · [Step 3](../../../crates/samueldb-error/src/error.contract.md#end-to-end-schedule-r098-o05-3). Documentary acceptance only; not executed.

**O05 · Admit one command.** Validate finite output mode and current scope before owner dispatch and retain original operation identity. The fixture owner produces one committed disposition; rejected output profile performs zero writes. Do not reopen owner call to repair local rendering.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Finite dispatch sign-off.** Collect actual owner-entry count and qualified output sink status separately. An unsupported output profile must prevent all dispatch; a short write after a confirmed owner commit must leave count one and cannot trigger a rerun. Compare expected exact scope/operation against owner record, not exit status alone, and verify command resources retire.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Resolve approved EffectiveProfile and registered command/output formats before borrowing the matching CLI/client owner path. Keep invocation lease through admitted work then project checked result through output owner; receipt retention belongs elsewhere. Unsupported output mode blocks mutation admission, and failed flush after dispatch cannot re-execute the command or change the owner's effect.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Reject invalid output profile/scope before the owner factory is called and release established parse buffers. After actual dispatch, lost terminal delivery cannot silently become pre-dispatch failure; clean up runtime/waiter and preserve original resolution key where authorized. Reprinting known result is distinct from resubmitting request; uncertain result enters scoped lookup first.

## Master clause reconciliation R118 M28-002

[Pinned master clause M28-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1223-L1223) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m28-002). Reviewed-partial; design only, runtime NotRun.

Implement the CLI entry point as a scoped adapter: parse and expose only locally registered commands and selected qualified profiles, then invoke the controlling API. Unavailable authority or unknown mandatory options must not become implicit privileged opens. Public output preserves refusal and unresolved status separately from successful completion.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Finite CLI dispatch is an adapter qualification independent of G1-V native route. Exact profile/command/output mapping and no-dispatch control on unsupported output are mandatory for that adapter, with local sink failure separate from authority outcome. Keep unsupported invocation routes disabled; requalify whenever exit/format/owner-binding semantics change.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** CLI entry composes admitted config and existing command/owner routes; no direct server/session, platform or storage-native edge to activate unsupported profiles. Validate declared output mode before dispatch. With no supported route refuse; failed output after owner decision does not trigger a second operation or re-open using another profile.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Reject unsupported route/output mode before owner dispatch; instrument actual operator/owner acquisition separately from local process result. A direct native G1-V fixture can proceed without running CLI at all. Record exact compiled adapter/entry target, invoked mode and zero factory use on refusals; a passing native library test cannot qualify CLI commands, auth, backup or admin mutation.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-015

**Cli input bound.**

- **Input and exact expected result:** Under SDK-O1 exact tagged input profile, independently parse Integer 9007199254740993 without passing JSON/native numbers through binary64; only defined lexical input paths are eligible. A selected CLI output mode cannot alter semantic digest for the same admitted operation.
- **Scope, failure and reviewer evidence:** A token exceeding the configured bound by one character, ambiguous JSON fields or unsupported carrier must block dispatch, not truncate or round. Record ingress allowance, typed parser result and zero owner calls before any output authorization.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DA19B0AF2EB523FC77D1-813FFB0E44 | 12 | requirement_group |
| REQ-DA19B0AF2EB523FC77D1-6D2BA34116 | 17 | requirement_group |
| TEST-DA19B0AF2EB523FC77D1-A2E94225D0 | 22 | evidence_group |
| TEST-DA19B0AF2EB523FC77D1-054E306228 | 61 | evidence_group |
| TEST-DA19B0AF2EB523FC77D1-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **RunFiniteCommand(parsed input, checked output profile, sink, qualified owner factory) → process result.** Validate formatting envelope before obtaining execution scope, then dispatch once and close runtime leases on every outcome. A supported command with exactly one final envelope succeeds when flushed; an unsupported output request never opens a writer, and failed post-commit flush cannot undo the commit. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities; existing IDs REQ-DA19B0AF2EB523FC77D1-813FFB0E44, REQ-DA19B0AF2EB523FC77D1-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: **Dependency guard:** CLI entry composes admitted config and existing command/owner routes; no direct server/session, platform or storage-native edge to activate unsupported profiles. Validate declared output mode before dispatch. With no supported route refuse; failed output after owner decision does not trigger a second operation or re-open using another profile.; existing IDs TEST-DA19B0AF2EB523FC77D1-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: **Failure decisions:** Reject invalid output profile/scope before the owner factory is called and release established parse buffers. After actual dispatch, lost terminal delivery cannot silently become pre-dispatch failure; clean up runtime/waiter and preserve original resolution key where authorized. Reprinting known result is distinct from resubmitting request; uncertain result enters scoped lookup first. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R131; L102: **First-build evidence:** Reject unsupported route/output mode before owner dispatch; instrument actual operator/owner acquisition separately from local process result. A direct native G1-V fixture can proceed without running CLI at all. Record exact compiled adapter/entry target, invoked mode and zero factory use on refusals; a passing native library test cannot qualify CLI commands, auth, backup or admin mutation.; existing IDs TEST-DA19B0AF2EB523FC77D1-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DA19B0AF2EB523FC77D1-813FFB0E44, REQ-DA19B0AF2EB523FC77D1-6D2BA34116 and existing verification identifiers TEST-DA19B0AF2EB523FC77D1-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CLI entry point validates configuration and readiness before invoking commands.

Controlling and related design paths: [cli.md](../../../docs/implementation/crates/cli.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md).

### Normative behaviour and paired acceptance

**REQ-DA19B0AF2EB523FC77D1-R154-01.** MUST bind target configuration before any qualified operation and fail readiness without activating fallback service

**TEST-DA19B0AF2EB523FC77D1-R154-01 (NotRun; verifies REQ-DA19B0AF2EB523FC77D1-R154-01).** NotRun: start CLI with invalid provider selection and otherwise valid write command; assert no engine calls

**REQ-DA19B0AF2EB523FC77D1-R154-02.** MUST route lifecycle/command errors to typed disposition while preserving durable outcomes already confirmed by authority

**TEST-DA19B0AF2EB523FC77D1-R154-02 (NotRun; verifies REQ-DA19B0AF2EB523FC77D1-R154-02).** NotRun: inject terminal output failure after committed CLI operation and assert no rollback request submitted

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
