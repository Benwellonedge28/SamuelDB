---
document_id: "SDB-DOC-8AC07EEF422619F54C1F"
title: "Rust contract: crates/samueldb-config/src/loader.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-config/src/loader.rs"
contract_level: 4
design_path: "crates/samueldb-config/src/loader.contract.md"
implementation_path: "crates/samueldb-config/src/loader.rs"
parent_contract: "docs/implementation/crates/config.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8AC07EEF422619F54C1F-813FFB0E44","REQ-8AC07EEF422619F54C1F-6D2BA34116","REQ-8AC07EEF422619F54C1F-R153-01","REQ-8AC07EEF422619F54C1F-R153-02","REQ-8AC07EEF422619F54C1F-R193-01","REQ-8AC07EEF422619F54C1F-R195-01","REQ-8AC07EEF422619F54C1F-R196-01"]
test_ids: ["TEST-8AC07EEF422619F54C1F-A2E94225D0","TEST-8AC07EEF422619F54C1F-4F0E64211D","TEST-8AC07EEF422619F54C1F-765BC025D7","TEST-8AC07EEF422619F54C1F-R153-01","TEST-8AC07EEF422619F54C1F-R153-02","TEST-8AC07EEF422619F54C1F-R193-01","TEST-8AC07EEF422619F54C1F-R195-01","TEST-8AC07EEF422619F54C1F-R196-01"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "d0c130022940f10592739c42b7f8b889b0d639bc930ee750b5e13847a56d88a7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "80b2279867c12c46cd140ad9d86acb6c2b2e2a7c2570e151926d378dbc70d9c4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8AC07EEF422619F54C1F-813FFB0E44","REQ-8AC07EEF422619F54C1F-6D2BA34116"],"dependency":["TEST-8AC07EEF422619F54C1F-765BC025D7"],"verification":["TEST-8AC07EEF422619F54C1F-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-8AC07EEF422619F54C1F-R153-01","test":"TEST-8AC07EEF422619F54C1F-R153-01","status":"NotRun"},{"requirement":"REQ-8AC07EEF422619F54C1F-R153-02","test":"TEST-8AC07EEF422619F54C1F-R153-02","status":"NotRun"},{"requirement":"REQ-8AC07EEF422619F54C1F-R193-01","test":"TEST-8AC07EEF422619F54C1F-R193-01","status":"NotRun"},{"requirement":"REQ-8AC07EEF422619F54C1F-R195-01","test":"TEST-8AC07EEF422619F54C1F-R195-01","status":"NotRun"},{"requirement":"REQ-8AC07EEF422619F54C1F-R196-01","test":"TEST-8AC07EEF422619F54C1F-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Qualified read capability, input encoding, containment and byte-budget representation."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["CFG1-FIXTURE-TRANSITION: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-config/src/loader.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-config/src/loader.rs` · **Owner:** [config authority](../../../docs/implementation/crates/config.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized root and typed path/resource request → bounded safe handle

This file operates inside the config boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate exact path and ownership, check symlink/directory assumptions by supported safe provider

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidPath or Unsupported if capability cannot enforce no escape/authority

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Outside-root or replaced path refuses without touching unrelated files
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Effective configuration and governed telemetry (R080)

Authorize the bounded open/read as one admitted provider operation. If its safe qualified path handling cannot prove containment, refuse; never check a string prefix and reopen. Replacing a path after admission cannot substitute new contents halfway through parsing.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ReadConfig(approved root handle, relative locator, byte/work limits) → inert bytes plus source evidence.** Reject unqualified path guarantees and read bounded content from the checked handle before parse; no parse on partial input. One unchanged ordinary file qualifies; a replaced or escaped root fails without falling back to an ambient path.

## Paired interface R090 · D02

[Integration rule D02](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d02) · [Counterpart](../../../crates/samueldb-config/src/config.contract.md).

**D02 producer → Effective Config (crates/samueldb-config/src/config.rs).** Read from exact authorized root handle and collect bounded inert bytes and source identity before handing off. Changed source identity or short bounded read returns refusal and releases the handle; no ambient search path.

## Implementation acceptance R094-OPS-02

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CFG-A02.** At fixture read budget 16 bytes, approved regular input of exact length 16 may produce one inert read result; length 17 refuses using at most the configured bounded-read detection allowance, not a second unbounded read. A textual path inside the root cannot substitute for checked handle ownership. Loader records zero publish/open-for-write calls and zero outstanding read leases after both paths.

## End-to-end schedule R100-O01-2

[Implementation schedule O01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o01) · [Step 1](../../../crates/samueldb-config/src/defaults.contract.md#end-to-end-schedule-r100-o01-1) · [Step 3](../../../crates/samueldb-config/src/lib.contract.md#end-to-end-schedule-r100-o01-3). Documentary acceptance only; not executed.

**O01 · Read.** From one authorized root, read approved exact byte-budget input and preserve observed source identity. Replace source identity between attempt and descriptor verification in the negative run: no accepted override and no second open via ambient path. Dispose read handle and staging on mismatch.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Loader signoff.** Record actual admitted root/handle identity and measured byte/resource ceiling at safe provider boundary; hash/proof may only represent governed approved input. Change source identity between scope check and read in isolated fixture and assert no accepted configuration, provider shows no ambient fallback and handle count returns to baseline. Do not attest host safety from string path checks alone.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Start from separately admitted root/source identity and checked resource grant supplied by the owner, then use supported bounded provider read guarantees to produce inert origin-identified bytes. Pass bytes to config parse/validation, never directly activate an EffectiveProfile. Unprovable path identity or read size blocks use, without reopening through ambient paths or unsafe platform workarounds.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unqualified path or changed source identity before checked read returns no inert trusted input, closes encountered handles and attempts no ambient alternative. Byte-budget exhaustion after partial read also refuses candidate creation and releases buffers. Retry only with stable authorized root/source and renewed bounded allowance; no prefix parse should publish configuration or consume an active generation.

## Master clause reconciliation R121 M20-015

[Pinned master clause M20-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1069-L1069) · [Reconciliation register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m20-015). Reviewed-partial; design only, runtime NotRun.

Secret configuration entries shall resolve as opaque approved references or separately handled private values, not public configuration text. Root and byte-source authorization do not authorize export of credential locator, its raw bytes or exception detail. Refuse unresolved required secret references before profile activation; retain source evidence in bounded governed form and never use ambient fallback credentials.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V typed profile supply does not imply arbitrary filesystem config loader or platform provider support. For admitted loader mode require qualified safe handle/source guarantees, bounded byte controls and replacement/escape refusal from real owner. Otherwise accept only explicit separately admitted typed input or refuse; never substitute unsafe path checks, ambient file access or external credentials.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Config consumes approved source handle/constraints through current allowed boundaries, not a direct platform or unsafe FFI import to escape root/host checks. It returns inert bounded input with source identity, not live profile authority. Missing qualified read/ownership guarantee refuses and does not fall back to ambient path discovery or credentials.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Bounded read worksheet.** Establish an approved test root and file whose bytes exactly fit fixture read allowance. Independently log actual handle owner/identity and read quota; a second fixture swaps identity between source claim and open or exceeds cap by one. Require invalid source/body refusal, no ambient alternate read and zero leaked leases. Filename checks alone are not proof of Safe Rust provider path guarantees.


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
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8AC07EEF422619F54C1F-813FFB0E44 | 12 | requirement_group |
| REQ-8AC07EEF422619F54C1F-6D2BA34116 | 17 | requirement_group |
| TEST-8AC07EEF422619F54C1F-A2E94225D0 | 22 | evidence_group |
| TEST-8AC07EEF422619F54C1F-4F0E64211D | 55 | evidence_group |
| TEST-8AC07EEF422619F54C1F-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/config.md](../../../docs/implementation/crates/config.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: **ReadConfig(approved root handle, relative locator, byte/work limits) → inert bytes plus source evidence.** Reject unqualified path guarantees and read bounded content from the checked handle before parse; no parse on partial input. One unchanged ordinary file qualifies; a replaced or escaped root fails without falling back to an ambient path. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate exact path and ownership, check symlink/directory assumptions by supported safe provider; existing IDs REQ-8AC07EEF422619F54C1F-813FFB0E44, REQ-8AC07EEF422619F54C1F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: **Dependency/authority guard:** Config consumes approved source handle/constraints through current allowed boundaries, not a direct platform or unsafe FFI import to escape root/host checks. It returns inert bounded input with source identity, not live profile authority. Missing qualified read/ownership guarantee refuses and does not fall back to ambient path discovery or credentials.; existing IDs TEST-8AC07EEF422619F54C1F-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** Unqualified path or changed source identity before checked read returns no inert trusted input, closes encountered handles and attempts no ambient alternative. Byte-budget exhaustion after partial read also refuses candidate creation and releases buffers. Retry only with stable authorized root/source and renewed bounded allowance; no prefix parse should publish configuration or consume an active generation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: **Bounded read worksheet.** Establish an approved test root and file whose bytes exactly fit fixture read allowance. Independently log actual handle owner/identity and read quota; a second fixture swaps identity between source claim and open or exceeds cap by one. Require invalid source/body refusal, no ambient alternate read and zero leaked leases. Filename checks alone are not proof of Safe Rust provider path guarantees.; existing IDs TEST-8AC07EEF422619F54C1F-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8AC07EEF422619F54C1F-813FFB0E44, REQ-8AC07EEF422619F54C1F-6D2BA34116 and existing verification identifiers TEST-8AC07EEF422619F54C1F-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved root/relative locator and work/byte bounds -> inert read candidate plus source evidence, via supplied qualified capability.

Controlling and related design paths: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [validation.contract.md](validation.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md).

### Normative behaviour and paired acceptance

**REQ-8AC07EEF422619F54C1F-R153-01.** Loader MUST refuse an unqualified containment guarantee before accessing candidate bytes even when the input name appears ordinary.

**TEST-8AC07EEF422619F54C1F-R153-01 (NotRun; verifies REQ-8AC07EEF422619F54C1F-R153-01).** NotRun: Use approved-looking relative config name with no qualified race-free root binding; verify source-read count zero.

**REQ-8AC07EEF422619F54C1F-R153-02.** Loader MUST preserve bounded read failure distinctly from valid empty input, returning no configuration candidate on truncation.

**TEST-8AC07EEF422619F54C1F-R153-02 (NotRun; verifies REQ-8AC07EEF422619F54C1F-R153-02).** NotRun: Read a candidate one byte beyond its grant; require resource refusal and no parser activation for the partial bytes.

### Applicability and remaining decisions

Loading is read-only input acquisition, not validation, publication or broader filesystem authority.

**Open before D4:** Actual qualified read capability interface and containment evidence remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Admit the input capability and read budget before beginning a candidate read. Advance read state only by observed bytes; a partial input is never treated as an empty valid document. Keep accepted input private until complete EOF, then hand the exact admitted bytes to validation; cancellation releases staged read resources.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-8AC07EEF422619F54C1F-R193-01.** Only an admitted complete input may produce a candidate for validation.

**TEST-8AC07EEF422619F54C1F-R193-01 (NotRun; verifies REQ-8AC07EEF422619F54C1F-R193-01).** Read prefix of valid configuration, then receive I/O failure before EOF; validation callback count zero; compare actual empty complete input, which reaches candidate parsing under its own semantics.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Qualified read capability, input encoding, containment and byte-budget representation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CFG1-FIXTURE-TRANSITION selected local contract

Own exact bounded synthetic text decoder described in Doc config: complete borrowed bytes must prefit supplied byte budget, zero-to-two canonical LF lines selecting two known keys; strict decimal u64 digits only and checked multiply/add, no sign/leading zeros except zero. Scan bytes once after extent admission, normalize into fixed optional slots; reject unknown, duplicate, >2 lines, malformed and overflow without any override output; distinguish complete empty valid from interrupted empty. Terminal state fixture label, never actual EOF/security proof. Output fixed deployment override map only to existing CFG0.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [reload.contract.md](reload.contract.md) · [lib.contract.md](lib.contract.md) · [config.contract.md](config.contract.md) · [defaults.contract.md](defaults.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-8AC07EEF422619F54C1F-R195-01.** Decoder MUST preserve exact explicit u64 and distinguish complete empty versus interrupted source.

**TEST-8AC07EEF422619F54C1F-R195-01 (NotRun; verifies REQ-8AC07EEF422619F54C1F-R195-01).** Complete "data-memory-bytes = 0
active-operation-memory-bytes = 0
" parses both Some(0); empty complete both None; empty interrupted refuses; 18446744073709551616 overflow; duplicate key and invalid "00" rejected, one-short byte allowance refuses before read.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-config/src/loader.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CFG1-FIXTURE-TRANSITION. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8AC07EEF422619F54C1F-R196-01.** Preserve exact approved role crates/samueldb-config/src/loader.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8AC07EEF422619F54C1F-R196-01 (NotRun; verifies REQ-8AC07EEF422619F54C1F-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-config/src/loader.contract.md membership and scope CFG1-FIXTURE-TRANSITION with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 — Strict complete fixture byte decoder

**REQ-8AC07EEF422619F54C1F-R233-CFG-01.** Reject noncomplete synthetic terminal first, verify u64 extent before reading bytes; single forward line consumption and fixed prefixes for exact canonical decimal LF records only. No heap or file reads. Invalid digit or leading zero precedes numerical overflow; duplicate recognized key before interpreting its literal, excess lines refuse; fixed two-slot entries returned only after exact input completion. Source terminal is not actual EOF proof. Scope remains the previously approved CFG0-BUDGET-INSPECT and/or CFG1-FIXTURE-TRANSITION exact local candidate only. No actual repository Cargo activation or deployment qualification.

**TEST-8AC07EEF422619F54C1F-R233-CFG-01 (NotRun in design; verifies REQ-8AC07EEF422619F54C1F-R233-CFG-01).** Complete empty and zeros, maximum u64, overflow and malformed decimal, duplicate, unknown, too many lines, interrupted and read error, one-short byte allowance. Standalone isolated exact source and feature build evidence recorded separately from this design.
