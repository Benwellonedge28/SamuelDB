---
document_id: "SDB-DOC-82FCD9C7B36843B4ADA2"
title: "Rust contract: crates/samueldb-security/src/key_management.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/key_management.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/key_management.contract.md"
implementation_path: "crates/samueldb-security/src/key_management.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-82FCD9C7B36843B4ADA2-813FFB0E44","REQ-82FCD9C7B36843B4ADA2-6D2BA34116","REQ-82FCD9C7B36843B4ADA2-R153-01","REQ-82FCD9C7B36843B4ADA2-R153-02","REQ-82FCD9C7B36843B4ADA2-R163-01","REQ-82FCD9C7B36843B4ADA2-R193-01","REQ-82FCD9C7B36843B4ADA2-R196-01","REQ-82FCD9C7B36843B4ADA2-R197-01","REQ-82FCD9C7B36843B4ADA2-R234-01"]
test_ids: ["TEST-82FCD9C7B36843B4ADA2-A2E94225D0","TEST-82FCD9C7B36843B4ADA2-DC70548C24","TEST-82FCD9C7B36843B4ADA2-C62C5C0C20","TEST-82FCD9C7B36843B4ADA2-R153-01","TEST-82FCD9C7B36843B4ADA2-R153-02","TEST-82FCD9C7B36843B4ADA2-R163-01","TEST-82FCD9C7B36843B4ADA2-R193-01","TEST-82FCD9C7B36843B4ADA2-R196-01","TEST-82FCD9C7B36843B4ADA2-R197-01","TEST-82FCD9C7B36843B4ADA2-R234-01"]
referenced_requirement_ids: ["F22"]
prior_document_sha256: "4d69ceb5d22c29bcd8beca59f3492d82939a4d4104ad50c7c0bbe8d2fd76644c"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e8ff51087748dfaabb1990a2895ec4f57ab07600a91ae3944305600329142f0e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-82FCD9C7B36843B4ADA2-813FFB0E44","REQ-82FCD9C7B36843B4ADA2-6D2BA34116"],"dependency":["TEST-82FCD9C7B36843B4ADA2-C62C5C0C20"],"verification":["TEST-82FCD9C7B36843B4ADA2-C62C5C0C20"]}}
paired_requirement_tests: [{"requirement":"REQ-82FCD9C7B36843B4ADA2-R153-01","test":"TEST-82FCD9C7B36843B4ADA2-R153-01","status":"NotRun"},{"requirement":"REQ-82FCD9C7B36843B4ADA2-R153-02","test":"TEST-82FCD9C7B36843B4ADA2-R153-02","status":"NotRun"},{"requirement":"REQ-82FCD9C7B36843B4ADA2-R163-01","test":"TEST-82FCD9C7B36843B4ADA2-R163-01","status":"NotRun"},{"requirement":"REQ-82FCD9C7B36843B4ADA2-R193-01","test":"TEST-82FCD9C7B36843B4ADA2-R193-01","status":"NotRun"},{"requirement":"REQ-82FCD9C7B36843B4ADA2-R196-01","test":"TEST-82FCD9C7B36843B4ADA2-R196-01","status":"NotRun"},{"requirement":"REQ-82FCD9C7B36843B4ADA2-R197-01","test":"TEST-82FCD9C7B36843B4ADA2-R197-01","status":"NotRun"},{"requirement":"REQ-82FCD9C7B36843B4ADA2-R234-01","test":"TEST-82FCD9C7B36843B4ADA2-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact custody reference, generation/lease lifecycle and provider outcome-resolution protocol."}
r196_review: {"disposition":"KEY0-METADATA scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["KEY0-METADATA: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-security/src/key_management.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/key_management.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped custodian descriptor, key generation ID, rotation ticket and recovery profile → opaque key use capability or rotation proof

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate key custody from storage handles; reserve non-reusable nonce scope across crash/restore, introduce successor generation with staged validation and policy gates, keep retiring keys readable only through approved retained lifecycle.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
KeyUnavailable; RotationConflict; CustodyDenied; NonceScopeUnavailable.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lose response after reservation; restart never issues same nonce under same key. Rotate and read pinned old bytes only with authorized old key; no raw key in evidence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Protected ephemeral scratch is a separate purpose (R064)

When qualified independently, scratch scope uses the established protected custody/format provider and short-lived attempt lease bound to tenant, exact opaque object/generation, record order and current policy. A fresh admitted object key cannot be reused as an outcome/store, transfer, backup or restore key; no portable/recoverable wrapper in this first ephemeral profile. Do not assign new crypto primitives or imply protected scratch follows from key service availability. Refuse before creating scratch if the exact provider or custody grant is missing; synthetic D1C mode 2 and volatile G1-V have no such disk-backed protected path. A memory-only qualified operator still obeys any paging/dump containment policy. Revoke handles before cleanup and report unresolved physical bytes rather than claiming cryptographic/physical erasure.

## Restart-safe rewrap runs (R072)

Derive each scoped custody intent from original run/item identity and exact prior wrapper context plus target KeyRef and expected generation. Resolve unknown external work with the original provider token; without terminal evidence do not create a different intent or advance the cursor. No plaintext key material in journal, logs or API.

## Derived export custody and destination proof (R078)

Check immutable provider/key version and authorized key-processing locations, including qualified intermediaries. An unknown external unwrap path is UnsupportedCustody, not permission to fall back to source key or route ciphertext elsewhere.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BorrowKeyUse(custodian, immutable key reference, requested purpose, admitted scope/grant) → opaque owned loan or refusal.** Resolve the immutable key reference and confirm allowed purpose before yielding a lease, never expose key material in diagnostics. A retired alias redirected to another key cannot resolve an older exact descriptor; release the loan without modifying custody on expiry.

## Paired interface R091 · K07

[Integration rule K07](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k07) · [Counterpart](../../../crates/samueldb-security/src/key_registry.contract.md).

**K07 consumer ← Key Registry (crates/samueldb-security/src/key_registry.rs).** Verify ExactKeyBinding against exact requested scope and approved use before opening opaque lease; key bytes never leave this boundary. A stale or redirected binding refuses before any use, releases staging, and cannot activate protected writable P1R1.

## Paired interface R093 · U08

[Integration rule U08](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u08) · [Counterpart](../../../crates/samueldb-security/src/encryption.contract.md).

**U08 producer → Protected Envelope Verification (crates/samueldb-security/src/encryption.rs).** Lend opaque exact immutable key/purpose/scope evidence to the existing qualified verifier only. An authorized backup verification lease cannot open a write path. Unknown custody state returns no loan; all verification finish paths return the loan without exposing key material.

## Implementation acceptance R095-OPS-24

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B24.** Existing qualified read-only verification requests immutable key reference K1 under custody scope and purpose P; approved request receives one opaque loan. Alias move to K2 or changed purpose P2 does not rewrite K1 into available authority. No key material or plaintext disclosure on refusal, no writable protected promotion, and no outstanding loan after success or cleanup.

## End-to-end schedule R100-O07-2

[Implementation schedule O07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o07) · [Step 1](../../../crates/samueldb-security/src/key_registry.contract.md#end-to-end-schedule-r100-o07-1) · [Step 3](../../../crates/samueldb-security/src/encryption.contract.md#end-to-end-schedule-r100-o07-3). Documentary acceptance only; not executed.

**O07 · Lend exact use.** Verify current custody, immutable key identity and allowed purpose before loan; matching read-only verification may borrow one opaque capability. Changed purpose or custody refuses before loan, with no raw key exposure. Close temporary borrow evidence exactly once.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Scoped key loan sign-off.** For separately qualified existing read-only verification, bind exact key reference, purpose and custody scope, then independently observe opaque loan use and release counters. A redirected alias, wrong purpose or unauthorized holder obtains zero loan and no key or plaintext output. Current read loan does not qualify any protected writer path.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Resolve immutable reference and exact custody scope from the key owner, then borrow bounded KeyCustodian capability for authorized profile and purpose. Deliver opaque loan only to qualified verifier/protection operation, not caller-visible bytes. Wrong purpose, unresolved reference or unavailable key evidence refuses before processing; no alias fallback, ad hoc suite or protected writable upgrade.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unknown immutable key or wrong purpose/custody refuses before key loan; resolve authorized exact reference rather than following mutable alias. If verified loan expires during qualified read operation, close it and private staging without any plaintext release under stale scope. Further attempt requires current authorized loan and same verified context, not default key or unsafe fallback.

## Master clause reconciliation R119 M20-013

[Pinned master clause M20-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1067-L1067) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m20-013). Reviewed-partial; design only, runtime NotRun.

Authorize immutable key reference, custodian, purpose, actor scope and lifecycle state independently from knowledge of encryption profile. A caller holding a readable descriptor cannot obtain unrestricted key-use access or raw bytes. An approved read-only loan cannot be extended to custody transfer, rotation, or writable protected profile; keep purpose bound through disposal and completion.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Custodian use is for separately qualified protected/retained evidence profiles, not G1-V or synthetic D1C by default. Require exact scoped immutable key reference, owner custody and read-purpose refusal evidence before lending opaque use. Missing proof blocks operation and all protected writable promotion; no raw key, implicit alias generation or insecure fallback.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Security can rely on qualified platform custody boundary plus scoped core/types/resource evidence. Prohibit storage, backup or WAL-direct control and native FFI workaround to recover key material. No approved exact custody loan means refusal before protected processing, not alternate key alias, plaintext fallback, archive disposition or writable P1R1 promotion.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Custody worksheet.** Provision inert synthetic immutable key references K1 and K2 under two explicit test scopes/purposes. Actual read-only verifier may borrow one allowed K1 loan; request K2 by K1's display alias or same K1 for alternate purpose and assert no successful borrow/use. Retain projected custody identity, operation mode and post-run generation/loan counts without storing key material or broadening qualified mode.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L79: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/key_management.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L81: Failure decisions R113 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R123 | Review section |
| Observability | L69: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-82FCD9C7B36843B4ADA2-813FFB0E44 | 12 | requirement_group |
| REQ-82FCD9C7B36843B4ADA2-6D2BA34116 | 17 | requirement_group |
| TEST-82FCD9C7B36843B4ADA2-A2E94225D0 | 22 | evidence_group |
| TEST-82FCD9C7B36843B4ADA2-DC70548C24 | 69 | evidence_group |
| TEST-82FCD9C7B36843B4ADA2-C62C5C0C20 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: **BorrowKeyUse(custodian, immutable key reference, requested purpose, admitted scope/grant) → opaque owned loan or refusal.** Resolve the immutable key reference and confirm allowed purpose before yielding a lease, never expose key material in diagnostics. A retired alias redirected to another key cannot resolve an older exact descriptor; release the loan without modifying custody on expiry. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate key custody from storage handles; reserve non-reusable nonce scope across crash/restore, introduce successor generation with staged validation and policy gates, keep retiring keys readable only through approved retained lifecycle.; existing IDs REQ-82FCD9C7B36843B4ADA2-813FFB0E44, REQ-82FCD9C7B36843B4ADA2-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R127; L104: **Dependency/authority guard:** Security can rely on qualified platform custody boundary plus scoped core/types/resource evidence. Prohibit storage, backup or WAL-direct control and native FFI workaround to recover key material. No approved exact custody loan means refusal before protected processing, not alternate key alias, plaintext fallback, archive disposition or writable P1R1 promotion.; existing IDs TEST-82FCD9C7B36843B4ADA2-C62C5C0C20 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R113; L86: **Failure decisions:** Unknown immutable key or wrong purpose/custody refuses before key loan; resolve authorized exact reference rather than following mutable alias. If verified loan expires during qualified read operation, close it and private staging without any plaintext release under stale scope. Further attempt requires current authorized loan and same verified context, not default key or unsafe fallback. | Review applicability and completeness |
| Acceptance evidence | L106–112, Implementation evidence packet R132; L110: **Custody worksheet.** Provision inert synthetic immutable key references K1 and K2 under two explicit test scopes/purposes. Actual read-only verifier may borrow one allowed K1 loan; request K2 by K1's display alias or same K1 for alternate purpose and assert no successful borrow/use. Retain projected custody identity, operation mode and post-run generation/loan counts without storing key material or broadening qualified mode.; existing IDs TEST-82FCD9C7B36843B4ADA2-C62C5C0C20 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-82FCD9C7B36843B4ADA2-813FFB0E44, REQ-82FCD9C7B36843B4ADA2-6D2BA34116 and existing verification identifiers TEST-82FCD9C7B36843B4ADA2-C62C5C0C20 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

BorrowKeyUse resolves immutable key descriptor and approved purpose/scope through current custodian state; returns opaque loan or refusal.

Controlling and related design paths: [key_registry.contract.md](key_registry.contract.md) · [encryption.contract.md](encryption.contract.md).

### Normative behaviour and paired acceptance

**REQ-82FCD9C7B36843B4ADA2-R153-01.** Reserved nonce scope MUST remain non-reusable after interrupted reservation response and restart.

**TEST-82FCD9C7B36843B4ADA2-R153-01 (NotRun; verifies REQ-82FCD9C7B36843B4ADA2-R153-01).** NotRun: Reserve nonce under key K, lose reply and restart before caller sees it; assert any subsequently issued nonce for K cannot repeat reserved value.

**REQ-82FCD9C7B36843B4ADA2-R153-02.** A key loan MUST use immutable exact generation and purpose, not current display alias.

**TEST-82FCD9C7B36843B4ADA2-R153-02 (NotRun; verifies REQ-82FCD9C7B36843B4ADA2-R153-02).** NotRun: Retire alias bound to K1 and repoint alias to K2; request existing envelope K1 with alias only and assert no substitution or lease.

### Applicability and remaining decisions

Opaque key loans do not disclose secret bytes; key registry owns lifecycle facts.

**Open before D4:** Nonce persistence, custody implementation and rotation recovery qualification remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Existing P1R1 profile only. This clarifies operational custody, not algorithms, protected-format codes, dependencies, authority selection, strong-ID interoperability or activation.

Controlling design references: [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-82FCD9C7B36843B4ADA2-R163-01.** Key management MUST preserve original intent, immutable version and scoped operation reference across a lost reply; status resolution MUST NOT renew an expired loan or enable a second provider operation. Cleanup may drain only the original owned lease.

**TEST-82FCD9C7B36843B4ADA2-R163-01 (NotRun; verifies REQ-82FCD9C7B36843B4ADA2-R163-01).** NotRun: Lose the response from an injected custody operation, then expire its loan and change the display alias. Resolve the original outcome by opaque reference only; no renewed loan, new request or release.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Maintain opaque operation-scoped custody reference to immutable key generation and admitted purpose; later alias lookup is metadata only. Separate requested provider outcome resolution from renewal of access: resolution may identify original observation but cannot extend expired authority or re-run provider action.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [encryption.contract.md](encryption.contract.md) · [key_registry.contract.md](key_registry.contract.md).

**REQ-82FCD9C7B36843B4ADA2-R193-01.** Lost reply must preserve original custody identity independently of current aliases.

**TEST-82FCD9C7B36843B4ADA2-R193-01 (NotRun; verifies REQ-82FCD9C7B36843B4ADA2-R193-01).** Alias changes from generation A to B while original scoped A operation pending; expire original loan then resolve by its original reference only; no B invocation or renewed loan.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact custody reference, generation/lease lifecycle and provider outcome-resolution protocol..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exact KEY0 original intent and observed receipt resolver. First match original operation+KeyRef+purpose+object+opaque context+authority generation/write epoch; changed content same ID ⇒ Conflict. Prior Pending/Unavailable stays unresolved, Known exact with independent current disclosure fact returns local already-observed receipt ref; no renewed use. Missing prior may return PrepareIntent only under exact current grant/eligible state (ReadOnly prohibits Wrap; quarantined or retired unknown no preparation). No alias lookup, real key, provider invocation, retry, crypto or wrapper.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [key_registry.contract.md](key_registry.contract.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-82FCD9C7B36843B4ADA2-R196-01.** KEY0 key management MUST resolve original intent before any fresh-use proposal and distinguish historical known receipt from renewed custody authority.

**TEST-82FCD9C7B36843B4ADA2-R196-01 (NotRun; verifies REQ-82FCD9C7B36843B4ADA2-R196-01).** KEY0-M: Pending old K under new alias remains ResolveOriginal; same op different purpose conflicts; Known exact/current disclosure returns observed receipt ref only; Missing plus ActiveWrite and matching current grant ⇒ prepare plan; ReadOnly Wrap refuses.

**Design handoff disposition:** KEY0-METADATA scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/key_management.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): KEY0-METADATA. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-82FCD9C7B36843B4ADA2-R197-01.** Preserve exact approved role crates/samueldb-security/src/key_management.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-82FCD9C7B36843B4ADA2-R197-01 (NotRun; verifies REQ-82FCD9C7B36843B4ADA2-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/key_management.contract.md membership and scope KEY0-METADATA with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Original key-intent metadata resolver

**REQ-82FCD9C7B36843B4ADA2-R234-01.** Match exact original intent tuple across pending/known lookup; changed operation content conflict; unavailable unresolved, pending resolve original, known scoped reference only with separate current Disclosure fact. True missing requires exact eligible current metadata and separate Use fact, ReadOnly prohibits Wrap. No key provider, material, retries or real cryptographic action.

**TEST-82FCD9C7B36843B4ADA2-R234-01 (NotRun; verifies REQ-82FCD9C7B36843B4ADA2-R234-01).** Pending exact retains original, changed purpose conflicts, known receipt requires distinct disclosure not use; active exact missing prepare, ReadOnly Wrap refuses; raw plan constructor compile-negative.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
