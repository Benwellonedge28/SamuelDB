---
document_id: "SDB-DOC-C755CDAD906B91E06E84"
title: "Rust contract: crates/samueldb-security/src/encryption.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-security/src/encryption.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/encryption.contract.md"
implementation_path: "crates/samueldb-security/src/encryption.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C755CDAD906B91E06E84-9E73E878F3","REQ-C755CDAD906B91E06E84-53D0C7ED15","REQ-C755CDAD906B91E06E84-R153-01","REQ-C755CDAD906B91E06E84-R153-02","REQ-C755CDAD906B91E06E84-R163-01"]
test_ids: ["TEST-C755CDAD906B91E06E84-2B1D6194EB","TEST-C755CDAD906B91E06E84-722E1AEF94","TEST-C755CDAD906B91E06E84-5B1699CA48","TEST-C755CDAD906B91E06E84-R153-01","TEST-C755CDAD906B91E06E84-R153-02","TEST-C755CDAD906B91E06E84-R163-01"]
referenced_requirement_ids: ["F21","F22","F23","F70","P042"]
prior_document_sha256: "6bb78acb358cd105b69c8cdde51bbf6ab0e6d8cc64ebca2748d97cf4627d8c34"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2ed765571e012d75970773cdacf998be65fc9cd65ac7e3156c4684848a5e5a4f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C755CDAD906B91E06E84-9E73E878F3","REQ-C755CDAD906B91E06E84-53D0C7ED15"],"dependency":["TEST-C755CDAD906B91E06E84-5B1699CA48"],"verification":["TEST-C755CDAD906B91E06E84-5B1699CA48"]}}
paired_requirement_tests: [{"requirement":"REQ-C755CDAD906B91E06E84-R153-01","test":"TEST-C755CDAD906B91E06E84-R153-01","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R153-02","test":"TEST-C755CDAD906B91E06E84-R153-02","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R163-01","test":"TEST-C755CDAD906B91E06E84-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-security/src/encryption.rs

**Revision 045 P042:** [Candidate refinement](../../../docs/implementation/280-p042-key-compromise-recovery.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/encryption.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved versioned crypto profile, scoped key handle, canonical AAD and payload → authenticated protected envelope or verified plaintext

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use only separately reviewed, compliant Safe Rust dependencies; bind tenant/object/version/algorithm to AAD, verify AEAD before interpreting protected payload and forbid plaintext or downgrade on key/auth failure.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidEnvelope; IntegrityFailure; KeyUnavailable; UnsupportedCryptoProfile.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Copy ciphertext from tenant A into tenant B context; authentication fails before logical decode, with bounded/redacted error and no plaintext release.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived export custody and destination proof (R078)

New independently encrypted derived artifact needs fresh qualified object/DEK/framing identity. Routine rewrap can retain ciphertext only for the same already authorized immutable artifact; no reuse for changed content. Failed stage remains private.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**VerifyEnvelope(qualified immutable protection profile, scoped key capability, exact expected context, bounded existing envelope) → private verified value or refusal.** Check context and profile before acquiring admission resources, and withhold plaintext until the existing owner verifies authenticity; release private staging on all exit paths. A valid object from another custody scope does not authorize decryption. This read/verify seam adds no suite, nonce policy or writable P1R1 authority.

## Paired interface R093 · U08

[Integration rule U08](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u08) · [Counterpart](../../../crates/samueldb-security/src/key_management.contract.md).

**U08 consumer ← Key Management (crates/samueldb-security/src/key_management.rs).** Match loan to existing envelope profile and exact context before the qualified authentication step, and admit private plaintext only when verified. Substituting a read-only loan from a different location/purpose or invalid envelope refuses with no output and returns lease/scratch. No cryptographic scheme or writable P1R1 activation is defined.

## Implementation acceptance R096-OPS-20

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C20.** Under a separately qualified existing read-only protection profile, verifier accepts exact envelope with admitted immutable key reference and correct contextual binding. Alter expected scope or artifact identity; verifier emits zero plaintext and drops scratch plus opaque key loan. No new cryptographic construction or protected writer is introduced; unsupported profile refuses pre-verification.

## End-to-end schedule R100-O07-3

[Implementation schedule O07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o07) · [Step 1](../../../crates/samueldb-security/src/key_registry.contract.md#end-to-end-schedule-r100-o07-1) · [Step 2](../../../crates/samueldb-security/src/key_management.contract.md#end-to-end-schedule-r100-o07-2). Documentary acceptance only; not executed.

**O07 · Verify existing envelope.** In already qualified read-only protection profile, exact context and admitted loan allow existing verifier to authenticate immutable envelope before private plaintext use. Mismatched context releases no plaintext and retires scratch and loan. No protected P1R1 writer or cryptographic scheme added.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Protected read sign-off.** Under independently qualified existing read-only protection profile correlate exact envelope identity, approved custody lease and verified context to verifier output. Mismatched expected scope authenticates no plaintext; independent consumer capture must see no output and returned key/scratch loans. This evidence attests only read verification, not writable P1R1 promotion or a new suite.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Under separately qualified existing protection profile use KeyCustodian's scoped purpose-bound immutable loan and exact authenticated envelope context; verify the full required protection evidence before releasing any private plaintext to the allowed caller. Missing authorized custody, unsupported medium or failed authentication refuses without raw bytes, new suite selection or enabling protected P1R1 write.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** In existing qualified read profile, absent custody authorization or unsupported context refuses before processing; return unused scoped loan and do not substitute another key. Invalid authentication after bounded processing exposes no plaintext and clears private scratch/loan. Retry only with independently authorized exact artifact/key context, never plaintext fallback, new scheme, or protected writable promotion.

## Master clause reconciliation R118 M20-011

[Pinned master clause M20-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1065-L1065) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m20-011). Reviewed-partial; design only, runtime NotRun.

Protected reads shall authenticate existing ciphertext against the exact approved context and immutable key/custody reference before releasing private typed plaintext. A copied envelope with unchanged ciphertext but mismatched object/scope/generation does not qualify. Unsupported storage media and unqualified provider remain disabled; a verifier-only path neither adds algorithm support nor authorizes protected P1R1 write.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Existing qualified protected read verification is separate from G1-V, D1C synthetic and any writable P1R1 promotion. Necessarily capture qualified provider/custody, expected context and verified mismatched-input no-disclosure controls. Without proof, do not expose protected read or writable upgrade; no plaintext, native, alternate key or ad hoc suite fallback.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Qualified existing protection uses approved platform/custody seam plus exact key/purpose and scoped typed context, never direct storage-native, WAL or backup implementation control. Accept only bounded authenticated envelope evidence and release private plaintext under current scope. Missing custody/profile proof refuses with no unsafe FFI, plaintext/native fallback or protected writer promotion.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Record unrun protection profile explicitly. A G1-V read fixture must not request key loan or invoke protected decoding/memory persistence to answer local typed data. Independently instrument custody/decoder owners and require zero events for rejected protected read/write request in this mode. Do not test a fake decrypt path as qualification: later qualified read needs separate existing authenticated context and custody evidence; P1R1 write remains disabled.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L25: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/encryption.rs | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R112 | Review section |
| Serialization | L25: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R122 | Review section |
| Observability | L57: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C755CDAD906B91E06E84-9E73E878F3 | 14 | requirement_group |
| REQ-C755CDAD906B91E06E84-53D0C7ED15 | 19 | requirement_group |
| TEST-C755CDAD906B91E06E84-2B1D6194EB | 24 | evidence_group |
| TEST-C755CDAD906B91E06E84-722E1AEF94 | 57 | evidence_group |
| TEST-C755CDAD906B91E06E84-5B1699CA48 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R086; L38: **VerifyEnvelope(qualified immutable protection profile, scoped key capability, exact expected context, bounded existing envelope) → private verified value or refusal.** Check context and profile before acquiring admission resources, and withhold plaintext until the existing owner verifies authenticity; release private staging on all exit paths. A valid object from another custody scope does not authorize decryption. This read/verify seam adds no suite, nonce policy or writable P1R1 authority. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Use only separately reviewed, compliant Safe Rust dependencies; bind tenant/object/version/algorithm to AAD, verify AEAD before interpreting protected payload and forbid plaintext or downgrade on key/auth failure.; existing IDs REQ-C755CDAD906B91E06E84-9E73E878F3, REQ-C755CDAD906B91E06E84-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R130; L92: **Dependency/authority guard:** Qualified existing protection uses approved platform/custody seam plus exact key/purpose and scoped typed context, never direct storage-native, WAL or backup implementation control. Accept only bounded authenticated envelope evidence and release private plaintext under current scope. Missing custody/profile proof refuses with no unsafe FFI, plaintext/native fallback or protected writer promotion.; existing IDs TEST-C755CDAD906B91E06E84-5B1699CA48 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R112; L74: **Failure decisions:** In existing qualified read profile, absent custody authorization or unsupported context refuses before processing; return unused scoped loan and do not substitute another key. Invalid authentication after bounded processing exposes no plaintext and clears private scratch/loan. Retry only with independently authorized exact artifact/key context, never plaintext fallback, new scheme, or protected writable promotion. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R131; L98: **First-build evidence:** Record unrun protection profile explicitly. A G1-V read fixture must not request key loan or invoke protected decoding/memory persistence to answer local typed data. Independently instrument custody/decoder owners and require zero events for rejected protected read/write request in this mode. Do not test a fake decrypt path as qualification: later qualified read needs separate existing authenticated context and custody evidence; P1R1 write remains disabled.; existing IDs TEST-C755CDAD906B91E06E84-5B1699CA48 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C755CDAD906B91E06E84-9E73E878F3, REQ-C755CDAD906B91E06E84-53D0C7ED15 and existing verification identifiers TEST-C755CDAD906B91E06E84-5B1699CA48 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

VerifyEnvelope consumes qualified protection profile, scoped opaque key loan, exact expected context and bounded envelope; yields private verified plaintext or refusal.

Controlling and related design paths: [key_management.contract.md](key_management.contract.md) · [key_registry.contract.md](key_registry.contract.md).

### Normative behaviour and paired acceptance

**REQ-C755CDAD906B91E06E84-R153-01.** Envelope authentication MUST bind exact context before exposing private plaintext.

**TEST-C755CDAD906B91E06E84-R153-01 (NotRun; verifies REQ-C755CDAD906B91E06E84-R153-01).** NotRun: Use an otherwise authentic envelope from custody A with expected custody B; assert no plaintext and return scratch/loan.

**REQ-C755CDAD906B91E06E84-R153-02.** A key capability qualified only for verification MUST NOT enable protected writes.

**TEST-C755CDAD906B91E06E84-R153-02 (NotRun; verifies REQ-C755CDAD906B91E06E84-R153-02).** NotRun: Present backup verification loan to write request; assert refusal and no ciphertext or storage mutation.

### Applicability and remaining decisions

No cryptographic scheme is selected by this clarification; qualified protection profile controls actual encoding and algorithm.

**Open before D4:** Scheme qualification, provider proof and end-to-end authentication tests remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Existing P1R1 profile only. This clarifies operational custody, not algorithms, protected-format codes, dependencies, authority selection, strong-ID interoperability or activation.

Controlling design references: [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-C755CDAD906B91E06E84-R163-01.** The envelope adapter MUST keep provider output private and charged while its owning immutable purpose-scoped loan is unresolved, and MUST allow release only when the exact admitted loan and current release authorization remain valid. A stale loan permits cleanup only, not retry or ordinary access.

**TEST-C755CDAD906B91E06E84-R163-01 (NotRun; verifies REQ-C755CDAD906B91E06E84-R163-01).** NotRun: Use a synthetic qualified-provider double that returns a successful result after release authorisation is revoked; require no visible data, exact-once cleanup after the final owned borrow and no retry under any alias.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
