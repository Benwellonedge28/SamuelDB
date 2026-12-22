---
document_id: "SDB-DOC-1E0C0EC046FCFDC10664"
title: "Rust contract: crates/samueldb-extension-api/src/version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-extension-api/src/version.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/version.contract.md"
implementation_path: "crates/samueldb-extension-api/src/version.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1E0C0EC046FCFDC10664-813FFB0E44","REQ-1E0C0EC046FCFDC10664-6D2BA34116","REQ-1E0C0EC046FCFDC10664-R153-01","REQ-1E0C0EC046FCFDC10664-R153-02"]
test_ids: ["TEST-1E0C0EC046FCFDC10664-A2E94225D0","TEST-1E0C0EC046FCFDC10664-CC6A21A591","TEST-1E0C0EC046FCFDC10664-B42D054B72","TEST-1E0C0EC046FCFDC10664-R153-01","TEST-1E0C0EC046FCFDC10664-R153-02"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "1d9ba817a09e97fca530e141def7291ca69d10f9a274112122ac2a2989298f26"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "effbc0ff894d8bfd8c7640b5a563b6f183affb8bc358de7c0d77dd8bd0d8ae9a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1E0C0EC046FCFDC10664-813FFB0E44","REQ-1E0C0EC046FCFDC10664-6D2BA34116"],"dependency":["TEST-1E0C0EC046FCFDC10664-B42D054B72"],"verification":["TEST-1E0C0EC046FCFDC10664-B42D054B72"]}}
paired_requirement_tests: [{"requirement":"REQ-1E0C0EC046FCFDC10664-R153-01","test":"TEST-1E0C0EC046FCFDC10664-R153-01","status":"NotRun"},{"requirement":"REQ-1E0C0EC046FCFDC10664-R153-02","test":"TEST-1E0C0EC046FCFDC10664-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-extension-api/src/version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/version.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate mandatory and optional flags, verify scope/epochs before admitting operation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown required flag refuses before state mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Hard extension revocation with persistent dependents (R073)

A concrete artifact/interface/codec digest and activation generation are part of dependency identity. Replacement does not change previously recorded identity or silently repair an old object. Publication of a fresh successor is separate from migrating any consumer.

## Extension identity and pure execution (R081)

Negotiate an exact compatible interface-and-codec tuple with explicit critical feature checks. An understood interface version and independently understood codec version are insufficient if the pair has no qualification. Unknown optional flags remain inert; unknown critical ones refuse before any activation.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M29-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-003), [M29-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-004), [M29-013](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-013).

Permit an index, backing-store or model provider to claim only one explicitly qualified interface tuple and named capability obligations per binding. A same-name specialized model descriptor never enables codec or ordering support absent evidence; use separately admitted opaque transport or refuse.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M29-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m29-001), [M51-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m51-007).

Record producer version and qualified consumer-version range per extension contract surface. A still-readable artifact cannot satisfy an execution upgrade that removed its required imports; refuse new invocations while preserving compatible inspection if separately granted.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ExplainVersionCompatibility(requested exact tuple, registered evidence, supported disclosure fields) → inert compatibility reason or unsupported.** Collect the interface, codec and effect-generation tuple before comparing candidate; avoid independently widening any one axis. A matching version with a mismatched required effect profile refuses. Explanation has no activation capability; release registry snapshot on every return.

## Paired interface R092 · U08

[Integration rule U08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u08) · [Counterpart](../../../crates/samueldb-extension-api/src/compatibility.contract.md).

**U08 producer → Extension Compatibility (crates/samueldb-extension-api/src/compatibility.rs).** Provide exact supported contract tuple evidence with distinct interface, codec and effect revisions. An unsupported tuple has no executable interpretation even when each display revision is known independently. Dispose unselected candidate views without registration or loading.

## Implementation acceptance R097-OPS-13

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D13.** Verify two approved tuples with same interface name but different codec and effects revisions. Only the exact registered tuple satisfies compatibility evidence; known interface and known codec from opposite rows cannot be combined. Neither successful nor refused selection starts a sandbox or changes active binding.

## End-to-end schedule R100-O08-1

[Implementation schedule O08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o08) · [Step 2](../../../crates/samueldb-extension-api/src/compatibility.contract.md#end-to-end-schedule-r100-o08-2) · [Step 3](../../../crates/samueldb-extension-api/src/portable_function.contract.md#end-to-end-schedule-r100-o08-3). Documentary acceptance only; not executed.

**O08 · Select exact portable contract.** Match optional program's registered interface/canonical codec/effect tuple under separately qualified profile. A same-name interpreter offering another codec tuple refuses rather than autodetecting midpoint. Successful offer is inert and end of phase releases view refs.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Extension tuple sign-off.** Compare actual recorded offered contract tuples to independent fixture table. A known interface paired with a codec from another registered tuple must fall outside matching evidence even if printable version names are equal. Verify no activation, no invocation on incompatible and timely release of registry snapshot view.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Consume exact interface/codec/effect tuple evidence from qualified registry and existing extension description before comparing approved model versions. Deliver inert match to compatibility/lifecycle, not guest capability. Unsupported combinations or unknown critical effects block use even when each component is known separately; no auto-upgrade or fallback execution.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Fieldwise-known components but unsupported whole interface/codec/effect tuple cannot activate or invoke; drop selection view. Selected inert offer losing qualification before binding is not ready execution evidence. Retry only under an exact separately requalified tuple; do not substitute a newer codec, coerce values or activate by manifest declaration.

## Master clause reconciliation R117 M51-007

[Pinned master clause M51-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3011-L3011) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m51-007). Reviewed-partial; design only, runtime NotRun.

Preserve explicitly qualified prior extension interface/codec/effect bindings for existing durable dependencies, distinguishing read compatibility from execution and new activation. Intentional break requires a separately approved transition and baseline disposition; never reinterpret old program IDs through same-name latest versions. If retained dependency cannot execute lawfully, refuse new invocation rather than treat readable metadata as executable compatibility.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional extension compatibility is tied to exact interface/codec/effect tuple alongside qualified runtime; cannot qualify from G1-V or wire reachability. Missing tuple evidence disables that combination and leaves existing scopes unchanged, not mixing approved components. Requalify independently after semantic/runtime version changes; tuple matching alone never activates.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Compare exact interface/codec/effect revision with registry and typed owner evidence, not direct encoding/plugin loader/backend imports to probe candidate semantics. Matching version tuple is inert compatibility only. Unsupported critical version or missing whole tuple refuses without installation, runtime fallback or permission inheritance.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Contract tuple worksheet.** Independent fixture table grants exact qualified pairs I1/C1 and I2/C2 with bound effect metadata. Valid I2/C2 can describe compatible inert candidate, but I2/C1 or changed mandatory effect is unsupported. Record registry revision and zero provider load, proving whole-tuple matching rather than activating from metadata.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/version.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L39: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-extension-api/src/version.rs | Review section |
| Observability | L71: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1E0C0EC046FCFDC10664-813FFB0E44 | 12 | requirement_group |
| REQ-1E0C0EC046FCFDC10664-6D2BA34116 | 17 | requirement_group |
| TEST-1E0C0EC046FCFDC10664-A2E94225D0 | 22 | evidence_group |
| TEST-1E0C0EC046FCFDC10664-CC6A21A591 | 71 | evidence_group |
| TEST-1E0C0EC046FCFDC10664-B42D054B72 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R088; L52: **ExplainVersionCompatibility(requested exact tuple, registered evidence, supported disclosure fields) → inert compatibility reason or unsupported.** Collect the interface, codec and effect-generation tuple before comparing candidate; avoid independently widening any one axis. A matching version with a mismatched required effect profile refuses. Explanation has no activation capability; release registry snapshot on every return. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate mandatory and optional flags, verify scope/epochs before admitting operation; existing IDs REQ-1E0C0EC046FCFDC10664-813FFB0E44, REQ-1E0C0EC046FCFDC10664-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R129; L106: **Dependency/authority guard:** Compare exact interface/codec/effect revision with registry and typed owner evidence, not direct encoding/plugin loader/backend imports to probe candidate semantics. Matching version tuple is inert compatibility only. Unsupported critical version or missing whole tuple refuses without installation, runtime fallback or permission inheritance.; existing IDs TEST-1E0C0EC046FCFDC10664-B42D054B72 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R115; L88: **Failure decisions:** Fieldwise-known components but unsupported whole interface/codec/effect tuple cannot activate or invoke; drop selection view. Selected inert offer losing qualification before binding is not ready execution evidence. Retry only under an exact separately requalified tuple; do not substitute a newer codec, coerce values or activate by manifest declaration. | Review applicability and completeness |
| Acceptance evidence | L108–114, Implementation evidence packet R134; L112: **Contract tuple worksheet.** Independent fixture table grants exact qualified pairs I1/C1 and I2/C2 with bound effect metadata. Valid I2/C2 can describe compatible inert candidate, but I2/C1 or changed mandatory effect is unsupported. Record registry revision and zero provider load, proving whole-tuple matching rather than activating from metadata.; existing IDs TEST-1E0C0EC046FCFDC10664-B42D054B72 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1E0C0EC046FCFDC10664-813FFB0E44, REQ-1E0C0EC046FCFDC10664-6D2BA34116 and existing verification identifiers TEST-1E0C0EC046FCFDC10664-B42D054B72 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ExplainVersionCompatibility consumes requested interface/codec/effect tuple and scoped evidence; returns inert support reason.

Controlling and related design paths: [compatibility.contract.md](compatibility.contract.md) · [manifest.contract.md](manifest.contract.md).

### Normative behaviour and paired acceptance

**REQ-1E0C0EC046FCFDC10664-R153-01.** Negotiation MUST compare the complete supported tuple, not independent display revision sets.

**TEST-1E0C0EC046FCFDC10664-R153-01 (NotRun; verifies REQ-1E0C0EC046FCFDC10664-R153-01).** NotRun: Register (I1,C1,E1) and (I2,C2,E2); request (I1,C2,E1) and assert no executable interpretation.

**REQ-1E0C0EC046FCFDC10664-R153-02.** Unknown mandatory capability MUST NOT silently downgrade to an optional or older feature.

**TEST-1E0C0EC046FCFDC10664-R153-02 (NotRun; verifies REQ-1E0C0EC046FCFDC10664-R153-02).** NotRun: Request supported codec with unrecognized required effect flag, assert Unsupported before mutation and no fallback to reduced effect.

### Applicability and remaining decisions

Version description is evidence, not activation or compatibility proof.

**Open before D4:** Actual exact tuple registry and evolution rules remain to be qualified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
