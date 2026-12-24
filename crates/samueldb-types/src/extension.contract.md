---
document_id: "SDB-DOC-39568B70B0C509450C27"
title: "Rust contract: crates/samueldb-types/src/extension.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/extension.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/extension.contract.md"
implementation_path: "crates/samueldb-types/src/extension.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-39568B70B0C509450C27-813FFB0E44","REQ-39568B70B0C509450C27-6D2BA34116","REQ-39568B70B0C509450C27-R148-01","REQ-39568B70B0C509450C27-R148-02","REQ-39568B70B0C509450C27-R193-01","REQ-39568B70B0C509450C27-R196-01","REQ-39568B70B0C509450C27-R197-01","REQ-39568B70B0C509450C27-R235-01"]
test_ids: ["TEST-39568B70B0C509450C27-A2E94225D0","TEST-39568B70B0C509450C27-E3C1872F0A","TEST-39568B70B0C509450C27-D7459C4D65","TEST-39568B70B0C509450C27-R148-01","TEST-39568B70B0C509450C27-R148-02","TEST-39568B70B0C509450C27-R193-01","TEST-39568B70B0C509450C27-R196-01","TEST-39568B70B0C509450C27-R197-01","TEST-39568B70B0C509450C27-R235-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "2ca1f3a9e7a1b3b17fcc69132eee0d07ce87a7ad9b4090ac3224bcd0402e4726"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9762afad6cbc9ab5d79dfb4ce6ea9502dcf3a70543167f98f15d32435fd5e728"
paired_requirement_tests: [{"requirement":"REQ-39568B70B0C509450C27-R148-01","test":"TEST-39568B70B0C509450C27-R148-01","status":"NotRun"},{"requirement":"REQ-39568B70B0C509450C27-R148-02","test":"TEST-39568B70B0C509450C27-R148-02","status":"NotRun"},{"requirement":"REQ-39568B70B0C509450C27-R193-01","test":"TEST-39568B70B0C509450C27-R193-01","status":"NotRun"},{"requirement":"REQ-39568B70B0C509450C27-R196-01","test":"TEST-39568B70B0C509450C27-R196-01","status":"NotRun"},{"requirement":"REQ-39568B70B0C509450C27-R197-01","test":"TEST-39568B70B0C509450C27-R197-01","status":"NotRun"},{"requirement":"REQ-39568B70B0C509450C27-R235-01","test":"TEST-39568B70B0C509450C27-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve exact extension/opaque descriptor registry, semantics/version policy and extension-owner admission integration."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["EXT-OPAQUE1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-types/src/extension.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/extension.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized signed manifest and bounded typed input → validated result or activation proposal

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check deterministic imports, Safe Rust host/runtime profile, charge resources and validate output before use

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported/Denied on missing safe runtime or unapproved capability

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Plugin attempting unauthorized effect denied with no mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Hard extension revocation with persistent dependents (R073)

An ordinary committed canonical value that can be independently decoded is not erased when a producer is revoked. An extension-backed value that requires the revoked decoder may retain opaque bytes only if its separately authorized profile permits it; no typed reads or effects are inferred from bytes.

## Typed values, shape and ownership (R081)

Separate opaque carrier from validated semantic extension value: the former retains registered TypeID, exact version and original payload only where admitted, and cannot invoke type operations or enter an ordered key. Semantic construction consumes exact qualified descriptor, validated output and current permission. Fixture: valid 0A bytes with registered but unavailable edition can be forwarded unchanged by an authorized opaque carrier, but comparison or an attempted write requiring semantic validation refuses; a hard revoke is not overridden by a prior cached validation.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-027](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-027), [M08-042](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-042), [M08-046](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-046), [M08-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-047), [M08-049](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-049), [M08-053](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-053).

Require an authorized immutable manifest linking exact TypeID/version, codec directions, canonical validation and approved effects to provider evidence. Decode of a registered unavailable type can yield only a qualified opaque carrier; unregistered content never supplies executable semantics. Fixture descriptor and digest prove bytes may be retained, yet semantic serializer/comparator remains unavailable after qualification revocation.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitRegisteredExtensionValue takes a canonical envelope, authorized use class, registry descriptor and exact provider evidence. Before invoking any provider validate identity/version and authorization; opaque forwarding preserves original bytes only through qualified carriage and never invokes type semantics. If semantic use is admitted, reserve work and recheck current generation/revocation at release. Fixture hard-revoked comparator cannot be used via an old validated payload, even where retaining its opaque bytes remains permitted; ordinary retirement is separate and preserves only already-pinned uses where current policy explicitly permits.

## Paired interface R089 · N05

[Integration rule N05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n05) · [Counterpart](../../../crates/samueldb-encoding/src/interchange.contract.md).

N05 → crates/samueldb-encoding/src/interchange.contract.md. BindExtensionUse(registryView,pinnedTypeEdition,scope,mode) issues a mode-scoped qualification only after current policy check; opaque carriage is distinct from validated semantic use. A hard revocation orders against release and denies semantic use despite a cached descriptor; ordinary retirement remains governed by already-pinned permitted uses.

## Implementation acceptance R095-MODEL-11

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Use an exact registered TypeID/version opaque fixture with bytes 00 FF and qualified authorized forwarding. Return original opaque bytes and preserve edition, with instrumented provider callback count zero. The same payload cannot become ordered key, validated operator result or semantic acceptance merely by valid framing; revoked semantic owner or missing credential refuses before effects and releases only temporary resources.

## End-to-end schedule R101-N03-2

[Implementation schedule N03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n03) · [Step 1](../../../crates/samueldb-types/src/type_id.contract.md#end-to-end-schedule-r101-n03-1) · [Step 3](../../../crates/samueldb-encoding/src/lib.contract.md#end-to-end-schedule-r101-n03-3). Documentary acceptance only; not executed.

N03 role 2/3 · With same scoped T/v2, bind authorized opaque carriage of bytes [A5,00] while semantic execution absent or separately hard-revoked. Verify current policy at stage and preserve exact original typed reference; opaque permission never calls comparator or decoder to infer semantics. If opaque policy also revokes before admission, no pending carrier is released.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R101-N03 observe approved opaque-only T/v2 carrier of exact [A5,00] with provider callback count zero and issuer/scope/edition intact. Revoke semantic eligibility before comparator dispatch and verify opaque value cannot satisfy a typed ordering request; separately revoke carrier permission before release and verify no bytes delivered. Matching digest without authorization evidence or cached semantic approval after hard revoke is a blocker.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require registered exact TypeID/version, immutable manifest and verified trust/effect scope from existing registry/security ownership delivered through the eligible caller. Separate opaque carriage from semantic work before opening qualified capability; return only allowed validated value or inert carrier. No extension runtime installation here, and missing provider qualification or hard revocation forbids semantic use despite parseable bytes or historical pins.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Ordinary retirement only preserves already-pinned uses where current policy explicitly permits; hard revocation defeats even pinned semantic calls before release. An independently authorized opaque carrier can remain eligible without executing semantics. Drop pending semantic output and honor real worker cleanup before refund, and do not retry under stale grant or presume deleting private reference erases retained governed artifact.

## Master clause reconciliation R118 M08-053

[Pinned master clause M08-053](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L352-L352) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m08-053). Reviewed-partial; design only, runtime NotRun.

Separate absence of a registered type identity from unavailability of a provider for a registered type. Neither permits semantic execution; only a registered type can use the CV1 0A opaque carriage where explicitly qualified and metadata is preserved, while unregistered bytes may merely remain opaque Bytes under their own unrelated contract. A signature or syntactically plausible manifest is not activation; check registry binding and current revocation before any provider callback.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later registered extension execution/semantic validation: immutable manifest trust/effect scope, exact edition and current registry authorization are independent of qualified opaque retention. Hard revoke or unavailable approved provider keeps semantic route closed, with no validation by signature or cached execution grant. Exit only after pinned scope/effect and staged activation/refusal controls under [16 extensions foreign interfaces](../../../docs/implementation/16-extensions-foreign-interfaces.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing registry/core context for exact type identity and scoped activation evidence. Types enforces current authorized semantic-versus-opaque role at the value boundary, not loader, sandbox or security policy ownership. Do not call external runtime or route through a new direct extension/security dependency. Unsupported provider or revoked evidence withholds semantic result even if qualified opaque carriage remains allowed.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-OPAQUE-TYPE: authorized registered T/v2 carrier payload 00 80 FF preserves bytes and edition with semantic operation disabled. Independent oracle compares exact hex output and no provider callbacks. Request typed ordered-key construction or revoke carrier scope before response: neither opaque authority nor semantic eligibility can be inferred from the valid envelope; assert withheld output for revoked case and no callback on both denied branches.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-EXT-004 · Opaque registered extension payload](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-004)
- [TYPE-EXT-010 · Extension revocation state](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-010)
- [TYPE-EXT-020 · IPv4AddressValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-020)
- [TYPE-EXT-021 · IPv6AddressValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-021)
- [TYPE-EXT-022 · NetworkPrefixValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-022)
- [TYPE-EXT-023 · LinkLayerAddressValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-023)
- [TYPE-EXT-024 · ResourceIdentifierValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-024)
- [TYPE-EXT-025 · LocaleIdentifierValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-025)
- [TYPE-EXT-026 · ContentDigestValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-026)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R112 | Review section |
| Serialization | L39: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-39568B70B0C509450C27-813FFB0E44 | 12 | requirement_group |
| REQ-39568B70B0C509450C27-6D2BA34116 | 17 | requirement_group |
| TEST-39568B70B0C509450C27-A2E94225D0 | 22 | evidence_group |
| TEST-39568B70B0C509450C27-E3C1872F0A | 65 | evidence_group |
| TEST-39568B70B0C509450C27-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume exact registered TypeId/edition, caller-supplied scoped registration/revocation and carrier-versus-semantic eligibility, plus bounded payload; return qualified opaque preservation, validated type result, or typed refusal. Types does not load/execute extension code.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [type_id.contract.md](type_id.contract.md) · [type_version.contract.md](type_version.contract.md) · [registry.md](../../../docs/implementation/crates/registry.md).

### Normative behaviour and paired verification

**REQ-39568B70B0C509450C27-R148-01.** MUST separate opaque carrier permission from semantic admission; valid bytes or signed manifest alone cannot grant comparison, ordered keys or execution. Preserve exact authorized opaque bytes and edition when allowed; do not call runtime to establish identity.

**TEST-39568B70B0C509450C27-R148-01 (NotRun; verifies REQ-39568B70B0C509450C27-R148-01).** Under qualified opaque-only T/v4 and bytes 00 F0 01, transfer carrier unchanged. Request ordered use or validator without semantic proof: refuse, no runtime callback. Verify exact bytes and edition not retagged.

**REQ-39568B70B0C509450C27-R148-02.** MUST reject unavailable, revoked or scope-mismatched semantic authority before output, and never reconstruct approved semantic evidence or transfer a partially validated payload from stale grants.

**TEST-39568B70B0C509450C27-R148-02 (NotRun; verifies REQ-39568B70B0C509450C27-R148-02).** Capture scope A grant, revoke it before semantic handoff, and present same payload under B with identical display name. Both refuse typed output; independently count zero publication and cleanup of staged carrier. A still-authorized opaque export is a separately checked operation.

### Applicability and open decisions

Optional extension and opaque-carrier profiles do not become G1-V capabilities. Runtime execution, policy and signatures belong to registry/extension/security owners; encoding owns external format.

**Open before D4:** Exact extension profile activation, opaque format registry, and current revocation/security/runtime conformance remain unqualified.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

A logical extension value binds approved descriptor identity/version and exact payload interpretation, separate from the registry-issued live authorization or plugin execution context. On receipt, distinguish qualified semantic value, separately permitted opaque carrier, and unsupported/inadmissible interpretation. Unknown mandatory descriptor fields refuse semantic use; opaque carrier retains source bytes without execution or semantic equality. No direct host callback or signature verification delegated to Types.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-39568B70B0C509450C27-R193-01.** Types MUST retain extension capability class and descriptor version; opaque preservation cannot be returned as a semantically equal admitted typed value.

**TEST-39568B70B0C509450C27-R193-01 (NotRun; verifies REQ-39568B70B0C509450C27-R193-01).** An opaque carrier with bytes 01 02 under unknown descriptor X can be returned only within separately authorized opaque transfer. Semantic comparison to admitted descriptor Y with identical bytes refuses; later registry approval for X cannot retroactively qualify earlier comparison.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve exact extension/opaque descriptor registry, semantics/version policy and extension-owner admission integration..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

EXT-OPAQUE1 proposes selector types-ext-opaque1. Private registered opaque extension carrier. Input complete owner-supplied exact Registry fixture TypeID/edition/profile binding with current scope/tenant/purpose and explicit opaque-carriage permission; admitted payload complete byte span and provenance. Registered type can preserve uninterpreted bytes with semantic provider disabled; unregistered type is not a typed extension (separately admitted Bytes only). Validate registration, scope and current permission before inspection; stage exact complete fallible measured byte copy with original binding/lineage. Output OpaqueCarrier borrowed bytes/binding under same current authorized scope or explicitly charged copy. Byte equality tests transfer parity only, no semantic compare/order/key, execution, provider callback, public Value variant or CV1 opaque tag. R193 unknown descriptor text cannot override registered opaque type prerequisite. Preserve exact bytes as positive operation, not refusal-only; live registry/signature/semantic execution remains separate.

Independent default-off Types local cell selects g1-v baseline nine roles lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value plus exact named one leaf. No DOC1-TYPED or collection-local1 selector co-selection, no public Value variant. Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; inherited 46 roles, Types10=56 exact source roles. Native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external/target additions. Independently admitted immutable local synthetic fixture source/registration via Core/Registry; no live registry or public format. Existing original Resource grant via Core reexport, checked measured fallible backing and charged owned copy; scope/profile/stop/current grant before inspection, final complete local transfer recheck. Keep source unchanged, cleanup before refund, unresolved custody retained. No unsafe or mathematical cap; runtime and actual graph NotRun.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md).

**REQ-39568B70B0C509450C27-R196-01.** EXT-OPAQUE1 MUST preserve exact registered opaque payload and edition under independently authorized carriage without semantic inference.

**TEST-39568B70B0C509450C27-R196-01 (NotRun; verifies REQ-39568B70B0C509450C27-R196-01).** ET01 registered T/v4 allowed opaque bytes 00 F0 01 transfer unchanged and copy exact under new charge. Unknown type refused as extension, revoke before transfer withholds result; no callback. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-types/src/extension.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): EXT-OPAQUE1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-39568B70B0C509450C27-R197-01.** Preserve exact approved role crates/samueldb-types/src/extension.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-39568B70B0C509450C27-R197-01 (NotRun; verifies REQ-39568B70B0C509450C27-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-types/src/extension.contract.md membership and scope EXT-OPAQUE1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Implement private registered opaque carrier with original exact caller-admitted registration, permission, source provenance and separately charged CheckedBytes. Verify matching nonzero TypeID/edition/profile/scope/tenant/purpose and explicit opaque carriage before copying, recheck checkpoint before complete transfer; access and charged copy require exact matching original registration. No semantic provider, key compare, live registry, public type or codec. Isolated ET01 verifies 00 F0 01 exact transfer/copy, unregistered identity refusal and late revocation with no retained output. Scratch-only fixture evidence separate.

REQ-39568B70B0C509450C27-R235-01 / TEST-39568B70B0C509450C27-R235-01 — runtime observation remains separate from this contract.
