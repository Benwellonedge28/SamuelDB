---
document_id: "SDB-DOC-C755CDAD906B91E06E84"
title: "Rust contract: crates/samueldb-security/src/encryption.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 246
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
requirement_ids: ["REQ-C755CDAD906B91E06E84-9E73E878F3","REQ-C755CDAD906B91E06E84-53D0C7ED15","REQ-C755CDAD906B91E06E84-R153-01","REQ-C755CDAD906B91E06E84-R153-02","REQ-C755CDAD906B91E06E84-R163-01","REQ-C755CDAD906B91E06E84-R193-01","REQ-C755CDAD906B91E06E84-R196-01","REQ-C755CDAD906B91E06E84-R197-01","REQ-C755CDAD906B91E06E84-R198-01","REQ-C755CDAD906B91E06E84-R246-01"]
test_ids: ["TEST-C755CDAD906B91E06E84-2B1D6194EB","TEST-C755CDAD906B91E06E84-722E1AEF94","TEST-C755CDAD906B91E06E84-5B1699CA48","TEST-C755CDAD906B91E06E84-R153-01","TEST-C755CDAD906B91E06E84-R153-02","TEST-C755CDAD906B91E06E84-R163-01","TEST-C755CDAD906B91E06E84-R193-01","TEST-C755CDAD906B91E06E84-R196-01","TEST-C755CDAD906B91E06E84-R197-01","TEST-C755CDAD906B91E06E84-R198-01","TEST-C755CDAD906B91E06E84-R246-01"]
referenced_requirement_ids: ["F21","F22","F23","F70","P042"]
prior_document_sha256: "6bb78acb358cd105b69c8cdde51bbf6ab0e6d8cc64ebca2748d97cf4627d8c34"
source_revision: "Rev145"
coverage_status: "Owner-confirmed encryption hold; no scoped D4; runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3bc276ca412bdae4a2061bb45a76b1bbdaf34eca4894a06adc2195f308909921"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C755CDAD906B91E06E84-9E73E878F3","REQ-C755CDAD906B91E06E84-53D0C7ED15"],"dependency":["TEST-C755CDAD906B91E06E84-5B1699CA48"],"verification":["TEST-C755CDAD906B91E06E84-5B1699CA48"]}}
paired_requirement_tests: [{"requirement":"REQ-C755CDAD906B91E06E84-R153-01","test":"TEST-C755CDAD906B91E06E84-R153-01","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R153-02","test":"TEST-C755CDAD906B91E06E84-R153-02","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R163-01","test":"TEST-C755CDAD906B91E06E84-R163-01","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R193-01","test":"TEST-C755CDAD906B91E06E84-R193-01","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R196-01","test":"TEST-C755CDAD906B91E06E84-R196-01","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R197-01","test":"TEST-C755CDAD906B91E06E84-R197-01","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R198-01","test":"TEST-C755CDAD906B91E06E84-R198-01","status":"NotRun"},{"requirement":"REQ-C755CDAD906B91E06E84-R246-01","test":"TEST-C755CDAD906B91E06E84-R246-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact qualified protected profile/envelope encoding and provider custody/integrity interface."}
r196_review: {"disposition":"Held; design obligation refined; NotRun","remaining_gate":"Exact qualified Safe Rust cryptographic provider and selected target/dependency closure, immutable custody/loan interface, associated-data and envelope verification and actual conformance; must not substitute KEY0/SEC1 metadata."}
r197_review: {"disposition":"Owner-confirmed held under strict P-SAFE; substantive provider seam and screening documented; NotRun","remaining_gate":"Owner explicitly retained P-SAFE and held encryption. No compliant exact selected provider established. Identify and qualify actual provider/custody/clearing/nonce/freshness and exact dependency closure before any positive authenticated role qualification."}
r198_review: {"disposition":"Owner-approved HOLD; strict P-SAFE retained; no encryption D4 credit","remaining_gate":"No qualified compliant selected ChaCha20-Poly1305 provider and exact dependency/custody/clearing/freshness closure identified. Explicit owner hold; no waiver or external service authorized. NotRun."}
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


## Revision 193 — Remaining source-companion contract reconciliation

Envelope handling consumes admitted provider-scoped capability and exact immutable protected object/context reference. Track provider result as private staged data until current purpose-bound authorization and independent integrity disposition permit release. Provider denial or stale loan allows only cleanup of originally owned resources, never write promotion or provider substitution.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [key_management.contract.md](key_management.contract.md) · [key_registry.contract.md](key_registry.contract.md).

**REQ-C755CDAD906B91E06E84-R193-01.** Verification capability cannot be cast into an encryption/write or release capability.

**TEST-C755CDAD906B91E06E84-R193-01 (NotRun; verifies REQ-C755CDAD906B91E06E84-R193-01).** A verification-only capability receives provider result; request write or release under changed scope refuses before extra provider operations; original staging resources drain or stay unresolved with owner.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact qualified protected profile/envelope encoding and provider custody/integrity interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

### Remaining protected-envelope profile gate (do not infer from KEY0 or SEC1)
KEY0 rotation/custody intent records contain only opaque metadata, not key material, cryptographic provider proof, qualified wrapper or authenticated plaintext. SEC1 private transfer observation records only metadata and does not implement cryptography. Neither subset may instantiate the protected-envelope adapter, replace canonical associated-data or custody evidence, assign a new protection/format bit, choose provider/dependency, nor use existing profile proof under different key/instance/current authorization. The existing P1R1 design remains controlling for its designated formats; a complete Safe Rust provider and exact profile-specific conformance must be independently selected and qualified before claiming implementation-readiness for encryption.rs.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [key_registry.contract.md](key_registry.contract.md) · [key_management.contract.md](key_management.contract.md).

**REQ-C755CDAD906B91E06E84-R196-01.** Encryption MUST remain held until actual qualified exact provider/custody/envelope interface is selected; metadata proposals are not cryptographic evidence.

**TEST-C755CDAD906B91E06E84-R196-01 (NotRun; verifies REQ-C755CDAD906B91E06E84-R196-01).** ENC-HOLD: provide KEY0 valid rotation proposal and SEC1 metadata transfer; no encryption target or actual key capability is selected; no protected plaintext, bytes or provider calls. This is documentary negative scope only, not actual encryption acceptance.

**Design handoff disposition:** Held; design obligation refined; NotRun.

**Remaining gate:** Exact qualified Safe Rust cryptographic provider and selected target/dependency closure, immutable custody/loan interface, associated-data and envelope verification and actual conformance; must not substitute KEY0/SEC1 metadata..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

### P1R1 exact interoperability seam and provider screening (held)

P1R1 remains the controlling suite 1, RFC 8439 IETF ChaCha20-Poly1305 with 32-byte DEK, 12-byte nonce and exactly 16-byte appended authenticator. Neither XChaCha, 64-bit legacy nonce, shortened tag, different suite, plaintext fallback, alternate key/version or data re-encoding is allowed. Storage-native owns F1 structural parsing and immutable frame/header bytes; a separately qualified custody owner owns DEK, immutable provider reference, purpose-scoped loan and evidence of per-object generation, no-clone and one-attempt-per-ordinal protection; Security owns qualified suite admission/tag verification; Transaction controls protected root publication. KEY0-METADATA and SEC1-LOCAL-CUSTODY remain independent metadata-only cells, not grants or encryption adapters.

**Canonical parameter interface (documentary, not executable):** exact prevalidated 100-byte P1R1 header and 16-byte F1 stored frame prefix, verified immutable scope ID and root-bound wrapper/custody identity, ordinal u64 from F1 authority, already-qualified SHA-256 digest of those exact 100 bytes, purpose-specific loan and scoped resource admission. Header offsets 68..84 give scope ID; compare the selected scope, no guessed parsing. AAD is exactly 76 octets: bytes 0..11 ASCII SDB-F1-P1R1, byte 11 zero, 12..44 SHA-256(header), 44..60 exact scope ID, 60..76 exact frame prefix including stored length and original frame type/ordinal representation. Nonce is exactly 12 octets: first four zero, last eight ordinal big-endian. Only the owner-supplied validated ordinal, never arbitrary caller nonce, is used in P1R1. Existing frame length includes tag; validate >=16 before checked subtract, exact logical plaintext length = stored length−16. Checked add for seal output, convert physical extent/native slice size only after successful bounds and resource admission. Existing F1 kind dictates zero-length permission. Preserve 168 and controlling storage/recovery format; CRC screens corruption only, not authenticity. This seam does not assign field codes, header bytes or hashing dependency anew.

Seal request semantic boundary: borrowed private plaintext, exact typed frame context, immutable write loan and moved one-attempt ordinal consumption witness; checked scope/version/purpose/length/capacity/current authority before device call. Allocate/admit private result/working buffers with separately measured actual memory entitlements; no unqualified infallible clone, unchecked native conversion or hidden fallback. The one-shot ordinal consumption is effected by the actual protected writer before any provider seal, never by this documentation/fixture. Once provider invocation may have happened, treat ordinal as consumed even if failure/cancel/unknown response, prohibit re-sealing under that key/ordinal. Exact successfully sealed ciphertext||tag stays private until current owner checks; buffered retransmission only of identical already-sealed bytes through separately admitted exact-offset idempotent storage route. Unknown attempt/restart/fence loss/clone requires old writer read-only and new independently fresh DEK/object, no nonce reuse. Authentication result does not imply durable root CAS or receipt. Open request semantic boundary: complete ciphertext||tag, exact expected header/frame and root/cut/immutable wrapper context, current read/verify loan and independent release scope. Confirm structural integrity and exact extent, permitted frame kind and expected ordinal first; verify entire tag with qualified provider before any decoder reads plaintext. If a provider API may write unauthenticated intermediate plaintext, all such backing is privately retained and inaccessible until full success; failure, cancellation or stale authorization disposes it under qualified cleanup without whose completion resource custody remains held. No partial result, raw key, plaintext/log or status leak. Separate private verified result from current publication/decoding decision; successful authentication under one context does not confer authority/freshness in another, and provider error, wrong scope, missing/expired loan, unqualified suite or stale grant returns scoped refusal, never alternate key or plaintext route. Provider cleanup must demonstrably meet secret-lifetime/retention requirements; ordinary safe overwrite alone does not prove physical erasure or eliminate copies, compiler temporaries or zeroization elision. No algorithm, key export, provider trait implementation/ABI, runtime module or Cargo activation is selected.

**Read-only external provider-screening record, 22 Dec 2026.** Source archives inspected directly from published crates via static.crates.io, no dependency installation, compilation, execution or cryptographic implementation performed. SHA-256 identifiers below identify observed archive bytes; they are not security attestations or lock selections. Earlier P-SAFE disqualifying RustCrypto source findings in Doc52 remain controlling. Primary source [0.10.1 original manifest](https://docs.rs/crate/chacha20poly1305/0.10.1/source/Cargo.toml.orig) enables mandatory zeroize, including chacha20/zeroize; [0.11.0 original manifest](https://docs.rs/crate/chacha20poly1305/0.11.0/source/Cargo.toml.orig) marks zeroize optional, not a qualification of the remaining selected crypto graph or a reason to omit key wiping. [zeroize source](https://docs.rs/crate/zeroize/latest/source/src/lib.rs) uses unsafe volatile writes to protect cleanup from optimization. Disabling cleanup for real keys is not an acceptable way to satisfy memory-safety policy. Reviewed alternatives:

| Candidate and exact downloaded artifact SHA-256 | Observed project dependency / selected source blocker |
|---|---|
| [Orion 0.18.1](https://static.crates.io/crates/orion/orion-0.18.1.crate): ce166f9a98c32a49ccf0684ea3be1a99cdebc0694d96e487ee5df844591a3403 | Normal mandatory cmov ^0.5.4, fiat-crypto ^0.3.0 and subtle ^2.2.2; disabling defaults switches off optional safe_api/zeroize, but not cmov. Orion src/lib.rs line 66 forbids unsafe locally; this does not extend to transitive code. [Exact cmov 0.5.4](https://static.crates.io/crates/cmov/cmov-0.5.4.crate) SHA 0c9ea0ac24bc397ab3c98583a3c9ba74fa56b09a4449bbe172b9b1ddb016027a: src/backends.rs lines 8–9 selects x86 backend on x86_64; src/backends/x86.rs lines 15,32 contains unsafe blocks; src/lib.rs lines 279–280 and 325–326 unsafe and selected slice module unsafe pointer operations. Thus selected native closure incompatible. [Official project README](https://github.com/orion-rs/orion) also states no third-party security audit. |
| [Orion 0.17.12](https://static.crates.io/crates/orion/orion-0.17.12.crate): eb3278caf2be3bafa358c50c76170a4f3bb5f4f39e671909fb64ee558cde117e | [Published manifest](https://docs.rs/crate/orion/0.17.12/source/Cargo.toml), lines 152–154: unconditional zeroize ^1.1.0 (defaults off). No compliant qualified locked zeroization/dependency path demonstrated. Do not pin an old package merely to evade source review. |
| [tc_chacha_aead 0.1.0](https://static.crates.io/crates/tc_chacha_aead/tc_chacha_aead-0.1.0.crate): 526faae84a266127c4f5d4de15bc44116c3bc60d22f31a97aa2dce4e68ce1760 | Normal unconditional tc_zeroize ^0.1.0 even with defaults/optional rustcrypto off; [exact tc_zeroize 0.1.0](https://static.crates.io/crates/tc_zeroize/tc_zeroize-0.1.0.crate) SHA 9f496e361f9d75bd7cd0408dc585e9f334182314595ce27ea4852ab9c3858af1, src/primitives.rs line 15 and src/maybe_uninit.rs line 14 unsafe volatile writes. Other inspected normal package paths (tc_aead_cipher, tc_chacha, tc_poly1305, tc_macs, tc_block_cipher, tc_stream_cipher) also declare tc_zeroize. [Published AEAD API](https://docs.rs/tc_chacha_aead/0.1.0/tc_chacha_aead/) describes possible unauthenticated intermediate decryption output prior to final tag check; no such buffer may be released. P-SAFE disqualifies the closure regardless of that API's own safe source. |
| [cryptoxide 0.6.9](https://static.crates.io/crates/cryptoxide/cryptoxide-0.6.9.crate): b99e9b73249bffabb8d0bcec605d95beac862ef89dbe939402dd3bb112e87416 | No external normal/build packages declared, but crate itself fails P-SAFE: src/lib.rs lines 79–80 selects AEAD on chacha+poly1305, line 138 declares cryptoutil; src/cryptoutil.rs lines 35–46 and 56–64 instantiate an unsafe unchecked helper under chacha, lines 162–176 enable unsafe ptr::write_bytes under poly1305. Additional architecture-specific chacha unsafe paths exist. Disabling unrelated defaults cannot remove those selected helper paths. |
| [libcrux-chacha20poly1305 0.0.10](https://static.crates.io/crates/libcrux-chacha20poly1305/libcrux-chacha20poly1305-0.0.10.crate): 2ae27cbc4917bfd7759d7db19ea6dcf0279f195431942b59ff113aa34a2140a3 | Exact manifest dependencies libcrux-hacl-rs =0.0.6, libcrux-macros =0.0.4, libcrux-poly1305 =0.0.7 (expose-hacl), libcrux-secrets =0.0.7 and libcrux-traits =0.0.9. Exact [HACL archive](https://static.crates.io/crates/libcrux-hacl-rs/libcrux-hacl-rs-0.0.6.crate) SHA 27ce64ead37fc67c1039fdbcf1e8c97044e6a644cb3d1f79060b5c9ac8fdfe0a src/util/memzero0.rs line 6 unsafe; [secrets archive](https://static.crates.io/crates/libcrux-secrets/libcrux-secrets-0.0.7.crate) SHA 03c4ba47b3596f2771213ff162c792e9b93ddc0cdd178a2e407e00bb8ae4afcd src/int/classify_secret.rs lines 64,75,120,131,142,153 and other paths unsafe raw casts/dereferences; [traits archive](https://static.crates.io/crates/libcrux-traits/libcrux-traits-0.0.9.crate) SHA 8958bb5c3780eb7c3355aeeb051629b830e47bfefd36befed93c81b53366bbc4 src/aead/typed_owned.rs lines 157,181,187,211 unsafe transmute. Mandated normal dependency source contains prohibited operations; a formal verification label is not P-SAFE closure evidence. [Earlier advisory RUSTSEC-2026-0124](https://rustsec.org/advisories/RUSTSEC-2026-0124) should be reviewed when qualifying any version; screening this newer exact artifact is not a claim that advisory applies. |

**Disposition:** No inspected candidate has an independently qualified compliant full normal/dev/build/macro/generated-source dependency and actual target closure. No provider selected, no dependency or feature request, no live crypto or isolated cryptographic computation D4 promotion. Neither published audit, standard algorithm label nor a static source scan proves correctness/security in the deployment context. The permitted future alternative of a separately approved out-of-process, safe-wire service from P-SAFE is not an in-process FFI exemption, not selected here, and needs explicit owner decision plus complete authenticated protocol, custody, freshness, availability and deployment evidence. A possible independently reviewed sovereign local-service boundary would keep generated immutable DEKs and all key material entirely inside that separately administered service, with the engine holding only purpose-bounded opaque key references. One explicitly selected, authenticated and confidential local wire route would admit original immutable operation ID, exact custody/object/epoch/ordinal and already-qualified AAD/nonce binding; service binds request to current scope and one seal attempt, returns only protected ciphertext/tag or privately authorized verified plaintext to the original current scope. No shared raw keys, native IPC/FFI shim, fallback provider or remote data disclosure. Resolution of lost replies uses original intent, preserving consumed-ordinal and unknown-outcome rules, not another seal. The transport framing, process/authority isolation, credentials, secure memory handling, anti-clone, restart/receipt authority, Safe Rust engine-client closure and cryptographic provider qualification are all additional design gates; no wire/profile bytes, network route, repository path, contract claim or service selection is assigned here. Native in-process strict P-SAFE remains the current required path; owner must separately choose whether to consider this alternative. No home-rolled ChaCha20/Poly1305, fake entropy, weakened wiping, altered AEAD, hidden unsafe or credential handoff. Retain actual provider implementation/readiness held until independently vetted artifact/selected closure, target-specific side-channel and memory cleanup, randomness/anti-clone lifecycle, current key loan and authoritative framing interface can be approved.

**Qualification acceptance (all NotRun):** once an admissible provider/graph is independently selected, use public known-answer inputs from RFC 8439 §2.8.2 (256-bit key, nonce/AAD and plaintext specified there, expected exact ciphertext and 16-byte tag), both seal and open, then P1R1 complete exact 100-byte header+prefix fixture through actual storage and suite adapter. Keep public vectors separate from live randomness/custody. Negative controls changed header digest/scope/prefix/nonce/tag/ciphertext, wrong loan/epoch, truncation, extent mismatch and provider unavailable yield zero decoder/public plaintext; provider returns success after revoke still no release; unknown seal consumes original ordinal and prohibits retry; measured cleanup/retained charge checked. Verify exact provider graph, all target-specific unsafe/FFI/native/link/generated paths, upstream provenance/audit and current independent cryptographic review before any approved build, install, runtime, or operational secret usage. Distinguish reference validation from actual authenticated result, real provider and durable authority.

**Owner decision (22 December 2026, Harare):** Samuel explicitly selected “Keep strict rule; encryption held.” The P-SAFE requirement remains unchanged, including third-party selected dependency closure. No provider exception, alternative isolated cryptographic service, disabling secure clearing, weakened secret custody, plaintext/toy fallback or actual encryption activation approved. Provider-independent contracts and source-screening evidence serve only to preserve the future qualified handoff. Do not count this role toward scoped D4 until a compliant provider is identified and an exact design closure separately approved.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [09-security-and-crypto-profile.md](../../../docs/implementation/09-security-and-crypto-profile.md) · [key_management.contract.md](key_management.contract.md) · [key_registry.contract.md](key_registry.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-C755CDAD906B91E06E84-R197-01.** P1R1 encryption MUST preserve exact existing AAD, nonce, extent and immutable one-attempt custody boundaries; no inspected noncompliant dependency, key-cleanup weakening, ad hoc cipher or provider may be selected. Actual encryption D4 remains held.

**TEST-C755CDAD906B91E06E84-R197-01 (NotRun; verifies REQ-C755CDAD906B91E06E84-R197-01).** ENC-R197 (NotRun): use exact RFC8439 §2.8.2 and actual P1R1 adapter vectors only after independently qualified provider; changed scope/prefix/loan/tag causes no plaintext; unknown seal never re-encrypts. Unqualified Orion/cmov, tc_zeroize and cryptoxide selections fail build eligibility, no provider invoked.

**Design handoff disposition:** Owner-confirmed held under strict P-SAFE; substantive provider seam and screening documented; NotRun.

**Remaining gate:** Owner explicitly retained P-SAFE and held encryption. No compliant exact selected provider established. Identify and qualify actual provider/custody/clearing/nonce/freshness and exact dependency closure before any positive authenticated role qualification..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Owner-confirmed encryption hold

Final owner decision 22 December 2026: Samuel explicitly selected “Approve final 22; keep encryption held”, reaffirming his earlier “Keep strict rule; encryption held.” The P-SAFE normative rule remains unchanged (no unsafe authored or selected third-party/FFI boundary; no unreviewed provider). Rev197 exact provider screens and P1R1 associated-data, nonce, custody, extent and authentication handoff remain governing. Structural-only protected frame/verification designs do not confer actual encryption or authenticated plaintext, key erasure, randomness, freshness, operational protected storage or runtime qualification. No external service or exception is selected. Refuse protected operations when compliant provider unavailable; no plaintext, toy cipher, or alternate suite fallback. This is the sole active source-companion role outside approved scoped D4; retired C SDK trace is separately excluded. Reopen only upon actual compliant provider evidence and separately reviewed exact design scope; no code/build/runtime approval from this decision.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [protected_frame.contract.md](../../samueldb-storage-native/src/protected_frame.contract.md).

**REQ-C755CDAD906B91E06E84-R198-01.** Keep encryption held under unchanged P-SAFE; do not activate, weaken, substitute or count protected encryption on structural frame evidence.

**TEST-C755CDAD906B91E06E84-R198-01 (NotRun; verifies REQ-C755CDAD906B91E06E84-R198-01).** RV198-ENC-HOLD (NotRun design control): independently verify final approved role-set excludes encryption even when P1R1-FRAME0 structural candidate is approved; no protected plaintext or actual encryption authority. Preserve the exact held provider decision and no fallback.

**Design handoff disposition:** Owner-approved HOLD; strict P-SAFE retained; no encryption D4 credit.

**Remaining gate:** No qualified compliant selected ChaCha20-Poly1305 provider and exact dependency/custody/clearing/freshness closure identified. Explicit owner hold; no waiver or external service authorized. NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 246 — Independent provider rescreen and unchanged strict hold

**Screen date:** 23 December 2026. Exact public release archives were downloaded read-only from static.crates.io into isolated inspection scratch, hashed and their published manifests, locks and relevant Rust sources inspected. No candidate added to Cargo.toml/Cargo.lock, installed, compiled, executed, audited, used for cryptographic operations, or deployed. Published lock checksums for the named dependency subpaths matched their actual release archives. This is a negative qualification screen, not an application dependency resolution, proof that every possible backend is unsafe, or a complete positive selected-closure review. A disqualifying actual selected path or unqualified required secret cleanup is sufficient to keep the role held. The findings preserve all earlier P1R1/R197/R198 requirements and the exact IETF RFC8439 suite.

| Candidate and exact source archive | New direct source observations and disposition |
|---|---|
| [aead-kit 0.1.0](https://static.crates.io/crates/aead-kit/aead-kit-0.1.0.crate), SHA-256 `57560efbc0e4bcad1eefb6e2e34bd17babb07a0ff40b60ed482fd9bc4027fd55` | Recent [published package](https://docs.rs/crate/aead-kit/0.1.0), advertises local forbid(unsafe_code) and RFC vectors. Actual Cargo.toml lines 41–45 declare mandatory thiserror ^2 and dev proptest ^1. Upstream Cargo.lock: thiserror 2.0.21 → thiserror-impl 2.0.21 → proc-macro2 1.0.107, quote 1.0.47, syn 3.0.6 → unicode-ident 1.0.26; all six exact archive checksums matched. [proc-macro2 1.0.107 archive](https://static.crates.io/crates/proc-macro2/proc-macro2-1.0.107.crate), SHA-256 `985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9`: src/lib.rs line 155 includes fallback module without cfg, line 1421 declares unsafe function, src/fallback.rs line 107 unsafe reads. P-SAFE covers build/proc-macro closure as well as runtime; the lock's normal macro graph is not a clean closure. Independent hard hold even if this graph changes: src/aead.rs lines 130 and 167 retain ordinary derived one-time-key arrays; success and authentication-failed exits have no qualified wipe; src/chacha.rs lines 173–194 copy and retain secret-dependent state, line 249 produces keystream, src/poly1305.rs lines 202–210 and 297–301 derive and hold key material without a qualified wiping owner. Source-level verify-before-decrypt and full-tag accumulator (src/aead.rs lines 83–89, 182–190) are encouraging but do not establish target-specific constant-time, secure clearing or audit. The input nonce is caller supplied, not freshness proof. Reject current package for P1R1; an independent audited safe-closure provider including actual secret cleanup would require a new review, not vendoring/reimplementing AEAD here. |
| [carbyne-crypto 0.1.0](https://static.crates.io/crates/carbyne-crypto/carbyne-crypto-0.1.0.crate), SHA-256 `659c4fe2ac8a2c035055a65ea69210ba404a7dca7f05ba2015f4676c91419482` | The locally safe secret module delegates all zeroization to mandatory carbyne-sys per src/secret.rs lines 3, 37, 68 and 170; Cargo.toml lines 64–77 declare carbyne-alloc, bytes, math, rand and sys (all normal, not removed by disabling default native feature). [carbyne-sys 0.1.0](https://static.crates.io/crates/carbyne-sys/carbyne-sys-0.1.0.crate), SHA-256 `20058eccb2819f213578a5a5834bfe986ca9d6d733022135a65880384d661398`, src/mem.rs lines 187–197 unsafe raw function and selected x86_64 path; 205–228 unsafe volatile fallback; lines 241–243 safe-facing wrapper invokes unsafe implementation. The [published secret module](https://docs.rs/carbyne-crypto/0.1.0/carbyne_crypto/secret/) confirms delegation. Wiping/constant-time claims at the portable algorithm interface cannot waive the mandatory unsafe dependency; reject. |
| [chacha20poly1305-nostd 0.1.0](https://static.crates.io/crates/chacha20poly1305-nostd/chacha20poly1305-nostd-0.1.0.crate), SHA-256 `42aa3b7f03e7c5c2446fbbf51881ce4c572b7fba2d084c83cf5e9bd2f0a55a5c` | Actual manifest normal dependencies chacha20 ^0.9 defaults off and poly1305-nostd ^0.1. Upstream lock pins [chacha20 0.9.1](https://static.crates.io/crates/chacha20/chacha20-0.9.1.crate), SHA-256 `c3613f74bd2eac03dad61bd53dbe620703d4371614fe0bc3b9f04dd36fe4e818` with source src/lib.rs lines 255–275 selected default x86_64 unsafe dispatch. The wrapper retains a copied raw 32-byte key at src/lib.rs lines 57–72 and derives Debug on the raw-key-bearing structure; no qualified clearing found. [poly1305-nostd 0.1.0](https://static.crates.io/crates/poly1305-nostd/poly1305-nostd-0.1.0.crate), SHA-256 `fb7b7ffbf3f8e29501ef1b0f657ca6958dd568ea7ead724ae3d3949eae2cc70e` locally forbids unsafe, but cannot repair the selected chacha20 dependency or missing key custody. Bare-metal/no_std claims not an exact safe closure. Reject. |
| [RustCrypto chacha20poly1305 0.11.0](https://static.crates.io/crates/chacha20poly1305/chacha20poly1305-0.11.0.crate), SHA-256 `9b89e1c441e926b9c82a8d023f6e1b7ae0adcfaa7d621814e4d60789bac751cb` | [Published current release](https://docs.rs/crate/chacha20poly1305/0.11.0). Normal dependencies chacha20 ^0.10, cipher ^0.5, poly1305 ^0.9, aead ^0.6; upstream lock pins [chacha20 0.10.1](https://static.crates.io/crates/chacha20/chacha20-0.10.1.crate), SHA-256 `d524456ba66e72eb8b115ff89e01e497f8e6d11d78b70b1aa13c0fbd97540a81`, src/lib.rs lines 246–281 x86 target unsafe backend; [poly1305 0.9.0](https://static.crates.io/crates/poly1305/poly1305-0.9.0.crate), SHA-256 `a00baa632505d05512f48a963e16051c54fda9a95cc9acea1a4e3c90991c4a2e` src/lib.rs x86 selection and src/backend/avx2.rs unsafe blocks. Cipher Drop wiping is cfg(feature="zeroize") only at src/lib.rs 296–306. Upstream lock zeroize 1.9.0 SHA-256 `e13c156562582aa81c60cb29407084cdb54c4164760106ab78e6c5b0858cf64e`, src/lib.rs line 736 unsafe volatile write, 748–762 unsafe path; currently [zeroize 1.9.2](https://static.crates.io/crates/zeroize/zeroize-1.9.2.crate), SHA-256 `85ccff8a4805aba1eaa4cd4afcd49f7557dd2cf5fd79ffc37f8959466effc5aa`, src/lib.rs 730 and 800 unsafe, src/bulk.rs 44–57, src/barrier.rs 67–68 inline assembly. Neither removing necessary clearing nor forcing portable backend around one unsafe branch qualifies the whole graph. Upstream source audit is useful evidence, not P-SAFE exemption. Reject. |

**Upstream provenance and audit status:** exact normalized manifests report [aead-kit/Keymoat](https://github.com/WyattAu/keymoat) Apache-2.0, [carbyne-crypto](https://github.com/jcalabro/carbyne) MIT OR Apache-2.0, [chacha20poly1305-nostd](https://github.com/artst3in/chacha20poly1305-nostd) Apache-2.0, and [RustCrypto AEADs](https://github.com/RustCrypto/AEADs) Apache-2.0 OR MIT. These are source-reported licenses, not completed compatibility review. aead-kit's published README and requirement vectors are author-supplied conformance claims; no independent audit of that exact artifact was established in this screen. Carbyne README reports project testing and constant-time audits, but no independent provider/dependency/target audit sufficing for this scope was established. Nostd README reports support and vectors; no independent security audit of that exact artifact identified. RustCrypto README identifies an [NCC Group audit](https://docs.rs/crate/chacha20poly1305/0.11.0/source/README.md); this is a relevant upstream audit statement, not proof of exact 0.11.0 graph qualification or compliance with P-SAFE. No unreviewed license or audit claim constitutes authorization.

Earlier Orion 0.18.1, libcrux-chacha20poly1305 0.0.10 and other disqualifications remain in R197; current [Orion](https://docs.rs/orion/0.18.1/orion/) and [libcrux](https://docs.rs/crate/libcrux-chacha20poly1305/0.0.10) version documentation does not supersede those exact-source findings. The primary Rust documentation for [black_box](https://doc.rust-lang.org/std/hint/fn.black_box.html) states its optimization barriers are best effort and not a cryptographic guarantee; [write_volatile](https://doc.rust-lang.org/std/ptr/fn.write_volatile.html) provides non-elision but is an unsafe API. Therefore do not replace required clearing with a Rust fill, black_box, ordinary fence, unsafe-backed safe wrapper, or unqualified hand-written crypto. P-SAFE's existing std/toolchain trust boundary is unchanged; it does not exempt new provider or macro code. A selected locked graph proof still requires source, target and generated-source audit including dev/build/proc macros, licensed provenance, secret lifetime/clearing on success/refusal/cancel/unwind, target-specific constant-time evidence, known-answer/authentication negatives, approved actual entropy/freshness owner and per-object one-shot nonce custody. A known-answer vector or absence of local unsafe text alone cannot qualify any of these requirements. Keep all conforming P1R1 exact RFC8439 parameters, ciphertext/tag and mandatory refusal boundaries as defined in R197. No arbitrary suite change, no external local or remote service selection, no plaintext fallback, no unqualified dependency, no encryption.rs, no positive D4/runtime/production claim. No fully qualified candidate identified by this screen; owner-confirmed strict hold remains.

**REQ-C755CDAD906B91E06E84-R246-01.** P-SAFE remains strict for exact selected suite and dependency closure; reject the independently screened candidates above; retain protected encryption held until the exact provider and actual owner lifecycle/clearing/side-channel/freshness closure is reviewed and separately admitted.

**TEST-C755CDAD906B91E06E84-R246-01 (NotRun; verifies REQ-C755CDAD906B91E06E84-R246-01).** Provider source screen is read-only evidence of deficiencies, not executable crypto acceptance. Future qualification repeats complete selected target/build/dependency checks and all R197 actual conformance/negative/freshness and cleanup cases before activation; default/off and unavailable-profile paths must never return authenticated plaintext.

Earlier contract body preserved; no source, build or runtime qualification.
