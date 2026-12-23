---
document_id: "SDB-DOC-F9C0271C29E4060FB62A"
title: "Rust contract: crates/samueldb-platform/src/processor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/processor.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/processor.contract.md"
implementation_path: "crates/samueldb-platform/src/processor.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F9C0271C29E4060FB62A-813FFB0E44","REQ-F9C0271C29E4060FB62A-6D2BA34116","REQ-F9C0271C29E4060FB62A-R153-01","REQ-F9C0271C29E4060FB62A-R153-02","REQ-F9C0271C29E4060FB62A-R193-01","REQ-F9C0271C29E4060FB62A-R196-01","REQ-F9C0271C29E4060FB62A-R197-01"]
test_ids: ["TEST-F9C0271C29E4060FB62A-A2E94225D0","TEST-F9C0271C29E4060FB62A-55116AEEF9","TEST-F9C0271C29E4060FB62A-83E15902D6","TEST-F9C0271C29E4060FB62A-R153-01","TEST-F9C0271C29E4060FB62A-R153-02","TEST-F9C0271C29E4060FB62A-R193-01","TEST-F9C0271C29E4060FB62A-R196-01","TEST-F9C0271C29E4060FB62A-R197-01"]
referenced_requirement_ids: ["F01","F03","F20","F50","F79"]
prior_document_sha256: "66e385e5db819a300884a24bf19c36b6cc62c508b9501fdb596dd7150d7e674a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ec4979236cfaf1ec70cdb6235fc1b737656435ad5b10d3ed5d03c2a646d3804"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F9C0271C29E4060FB62A-813FFB0E44","REQ-F9C0271C29E4060FB62A-6D2BA34116"],"dependency":["TEST-F9C0271C29E4060FB62A-83E15902D6"],"verification":["TEST-F9C0271C29E4060FB62A-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-F9C0271C29E4060FB62A-R153-01","test":"TEST-F9C0271C29E4060FB62A-R153-01","status":"NotRun"},{"requirement":"REQ-F9C0271C29E4060FB62A-R153-02","test":"TEST-F9C0271C29E4060FB62A-R153-02","status":"NotRun"},{"requirement":"REQ-F9C0271C29E4060FB62A-R193-01","test":"TEST-F9C0271C29E4060FB62A-R193-01","status":"NotRun"},{"requirement":"REQ-F9C0271C29E4060FB62A-R196-01","test":"TEST-F9C0271C29E4060FB62A-R196-01","status":"NotRun"},{"requirement":"REQ-F9C0271C29E4060FB62A-R197-01","test":"TEST-F9C0271C29E4060FB62A-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact processor/kernel profile registry and safe parity evidence."}
r196_review: {"disposition":"PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["PLAT0-QUALIFIED-METADATA: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-platform/src/processor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/processor.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped operation semantics, target facts and independent kernel parity evidence → eligible processor path or typed refusal.

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate only qualified reference or alternate kernels within the approved target and admitted exactness. Processor discovery is not manifest activation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported/Denied on missing safe runtime or unapproved capability

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** An advertised alternate instruction without independent parity proof cannot be selected for the requested exact operation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Host integer width, endianness, lanes and FPU mode are facts, never defaults for a scientific descriptor. Admit exact represented bounds before native conversion; 2^53+1 cannot silently become 2^53.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SelectKernel receives required exact semantics, target fingerprint and per-operation parity evidence. Choose reference or optional kernel only where admitted and retest demand under its grant. A feature probe reporting supported instruction cannot replace parity, and optional kernel failure cannot emit a partially computed answer or silently round. Verify same scalar fixture yields equal result and typed refusal on the supported comparator paths.

## Paired interface R090 · F01

[Integration rule F01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f01) · [Counterpart](../../../crates/samueldb-platform/src/capabilities.contract.md).

F01 consumer of platform/src/capabilities: select only an independently eligible kernel for the pinned operation/equality profile and current target, before granting work. Unsupported optional kernel may be bypassed only where a separately approved reference path retains exact guarantees. CPU cache or instruction signatures are not extension manifest activation evidence. Verify same exact typed fixture succeeds on approved reference and refuses unproved alternate, with no partial numeric result.

## Implementation acceptance R097-ROOT-07

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D07. Named exact comparison of two huge signed magnitudes -10 and -2 under independently qualified native reference kernel gives Less independent of host byte order. Alternate kernel reports feature available but lacks exact ordering proof; refuse required alternate without staging output or silently choosing approximate. An explicitly admitted reference operation can succeed without any accelerator. Keep requested mode, used backend and fixture evidence separate.

## End-to-end schedule R101-T06-2

[Implementation schedule T06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t06) · [Step 1](../../../crates/samueldb-platform/src/provider.contract.md#end-to-end-schedule-r101-t06-1) · [Step 3](../../../crates/samueldb-platform/src/accelerator.contract.md#end-to-end-schedule-r101-t06-3). Documentary acceptance only; not executed.

T06 · Step 2 of 3. For an admitted finite integer dot product over [2,-1] and [3,4], compare the exact reference result 2 and expected flags before allowing an alternate processor path for this scoped case. Change adapter generation between preflight and selection; old parity evidence cannot transfer. Discovery alone proves neither performance nor equality.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: fixture independently compares exact reference kernel and optional alternate Safe Rust kernel at fixed target, numeric context and input ordering, including overflow and tie-sensitive values. Runtime path trace must show no alternate unqualified dispatch after dependent feature or parity evidence is removed. Device/CPU discoverability alone not permission; accepting different precision, selecting manifest or treating availability as authority is no-go.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Start from the reference-kernel owner's ordering and numeric-context contract and the alternate-kernel owner's target-specific parity dossier, together with qualified Safe Rust capability evidence. Expose only a gated processor dispatch role to execution after all agree. If dependent evidence is missing, retire the alternate; detected hardware alone cannot grant selection or allow a change in numeric semantics.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A qualified alternate with exact target-specific ordering and numeric parity can enter the chosen dispatch route. Device discovery without this proof or withdrawn required feature evidence disqualifies its use; no result may use weaker precision or disclose private execution data. Retire the rejected alternative's private state and choose another route only when independently qualified for the same exact semantics.

## Master clause reconciliation R119 M30-003

[Pinned master clause M30-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1265-L1265) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m30-003). Reviewed-partial; design only, runtime NotRun.

Discover actual target facts without effect, then separately qualify the exact operation and named Safe Rust kernel against the independent reference meaning and flags. CPU branding, ABI similarity or instruction support does not supply semantic parity or authorize approximation. When proof is missing, return scoped refusal or explicit reference-path advice, not an invisible automatic behavior change.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V can target its qualified reference CPU kernel only. Optional dispatch needs the processor owner's target-specific Safe Rust and independent exact numeric/ordering parity evidence, not instruction presence. Selecting a kernel after parity withdrawal blocks release of the alternate; leave it disabled and requalify the same target/context before admitting it, with reference qualification judged separately.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the allowed error/resource semantics to report observed processor capability and owned bounded operation support. Platform must not import numeric or query execution to redefine exact arithmetic, compare flags semantically or authorize arbitrary fast paths; qualified parity evidence enters from its actual owners. Unproved target eligibility omits the alternative.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H09: Provide identical exact-kernel fixture values to a qualified reference implementation and an optional processor port whose parity evidence covers a different target. The independent expected exact result can validate the reference; mismatched processor qualification cannot yield a trusted accelerated result. Save kernel version, target and proof tuple, not just equal output.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-018 · Primitive Explicit external byte-order view](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-018)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L99: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F9C0271C29E4060FB62A-813FFB0E44 | 12 | requirement_group |
| REQ-F9C0271C29E4060FB62A-6D2BA34116 | 17 | requirement_group |
| TEST-F9C0271C29E4060FB62A-A2E94225D0 | 22 | evidence_group |
| TEST-F9C0271C29E4060FB62A-55116AEEF9 | 55 | evidence_group |
| TEST-F9C0271C29E4060FB62A-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: SelectKernel receives required exact semantics, target fingerprint and per-operation parity evidence. Choose reference or optional kernel only where admitted and retest demand under its grant. A feature probe reporting supported instruction cannot replace parity, and optional kernel failure cannot emit a partially computed answer or silently round. Verify same scalar fixture yields equal result and typed refusal on the supported comparator paths. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate only qualified reference or alternate kernels within the approved target and admitted exactness. Processor discovery is not manifest activation.; existing IDs REQ-F9C0271C29E4060FB62A-813FFB0E44, REQ-F9C0271C29E4060FB62A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Use the allowed error/resource semantics to report observed processor capability and owned bounded operation support. Platform must not import numeric or query execution to redefine exact arithmetic, compare flags semantically or authorize arbitrary fast paths; qualified parity evidence enters from its actual owners. Unproved target eligibility omits the alternative.; existing IDs TEST-F9C0271C29E4060FB62A-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A qualified alternate with exact target-specific ordering and numeric parity can enter the chosen dispatch route. Device discovery without this proof or withdrawn required feature evidence disqualifies its use; no result may use weaker precision or disclose private execution data. Retire the rejected alternative's private state and choose another route only when independently qualified for the same exact semantics. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R134; L96: R134-H09: Provide identical exact-kernel fixture values to a qualified reference implementation and an optional processor port whose parity evidence covers a different target. The independent expected exact result can validate the reference; mismatched processor qualification cannot yield a trusted accelerated result. Save kernel version, target and proof tuple, not just equal output.; existing IDs TEST-F9C0271C29E4060FB62A-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F9C0271C29E4060FB62A-813FFB0E44, REQ-F9C0271C29E4060FB62A-6D2BA34116 and existing verification identifiers TEST-F9C0271C29E4060FB62A-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Required operation semantics and scoped target plus independent parity dossier -> eligible reference or alternative processor kernel route.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [accelerator.contract.md](accelerator.contract.md) · [capabilities.contract.md](capabilities.contract.md).

### Normative behaviour and paired acceptance

**REQ-F9C0271C29E4060FB62A-R153-01.** Processor selector MUST bind parity to exact operation and target fingerprint rather than generic instruction availability.

**TEST-F9C0271C29E4060FB62A-R153-01 (NotRun; verifies REQ-F9C0271C29E4060FB62A-R153-01).** NotRun: Offer parity witness for lower precision version on same host to an arbitrary precision operation; alternative selection denied.

**REQ-F9C0271C29E4060FB62A-R153-02.** Processor selector MUST preserve reference semantics and only use separately admitted reference path when optional kernel unavailable.

**TEST-F9C0271C29E4060FB62A-R153-02 (NotRun; verifies REQ-F9C0271C29E4060FB62A-R153-02).** NotRun: Disable qualified alternate kernel during selection and prohibit reference in caller policy; refuse rather than silently substitute.

### Applicability and remaining decisions

Processor routing is not numerical semantic authority, runtime profile activation or proof of operation execution.

**Open before D4:** Concrete kernel feature test suite and exact reference parity remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Select only a kernel whose exact operator semantics, numeric context and target fingerprint have independent parity evidence. CPU capability detection is informational; no unsafe or approximation fallback. Reference kernel selection, if available, requires explicit qualification and its own grant.

Controlling design references: [platform.md](../../../docs/implementation/crates/platform.md) · [accelerator.contract.md](accelerator.contract.md) · [version.contract.md](../../samueldb-extension-api/src/version.contract.md).

**REQ-F9C0271C29E4060FB62A-R193-01.** Generic instruction availability must not substitute for semantic qualification.

**TEST-F9C0271C29E4060FB62A-R193-01 (NotRun; verifies REQ-F9C0271C29E4060FB62A-R193-01).** Target reports supported instruction but parity evidence names different numeric context. Refuse that kernel before work; only separately qualified reference path can execute.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact processor/kernel profile registry and safe parity evidence..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Implement private qualified-path selector: exact full requested Context, explicit Reference/Accelerated kind, borrowed PathFact list precharge length under meter, scan all and require exactly one current qualified matching record. No candidate owns executable handle; ambiguous duplicate refused rather than first order; reference request separately and no hidden fallback.

Controlling design references: [platform.md](../../../docs/implementation/crates/platform.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [accelerator.contract.md](accelerator.contract.md) · [network.contract.md](network.contract.md) · [lib.contract.md](lib.contract.md) · [268-p010-precision-hardware-parity.md](../../../docs/implementation/268-p010-precision-hardware-parity.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

**REQ-F9C0271C29E4060FB62A-R196-01.** Processor selector MUST select only unique qualified exact-context path, without deriving qualification from instruction/device presence.

**TEST-F9C0271C29E4060FB62A-R196-01 (NotRun; verifies REQ-F9C0271C29E4060FB62A-R196-01).** PLAT0-P: same operator but changed numeric context refuses; one matching qualified/current ⇒ index; two matching ⇒ Ambiguous; request Accelerated cannot use qualified Reference.

**Design handoff disposition:** PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-platform/src/processor.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): PLAT0-QUALIFIED-METADATA. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [platform.md](../../../docs/implementation/crates/platform.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F9C0271C29E4060FB62A-R197-01.** Preserve exact approved role crates/samueldb-platform/src/processor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F9C0271C29E4060FB62A-R197-01 (NotRun; verifies REQ-F9C0271C29E4060FB62A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-platform/src/processor.contract.md membership and scope PLAT0-QUALIFIED-METADATA with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Selected isolated implementation candidate

PLAT0 processor uses exact scope/operator/version/domain/numeric context/resource profile plus build/device/driver/capability qualification identity. All caller-supplied paths are precharged and scanned; only one current qualified requested kind exact match yields an inert index. Changed context, duplicates, stale or reference-as-accelerated fallback refuse. Selected strict Clippy and one exact test passed; no actual processor or provider call.

Actual candidate evidence is recorded separately. All earlier approved roles and full production NotRun status are preserved. The scratch selector and build evidence remain separately recorded, not active workspace or runtime admission.
