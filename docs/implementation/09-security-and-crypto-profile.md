---
document_id: "SDB-DOC-F2E2878DF3A00F19F08F"
title: "Principal, policy, keys and authenticated store profile"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/09-security-and-crypto-profile"
contract_level: 3
design_path: "docs/implementation/09-security-and-crypto-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F2E2878DF3A00F19F08F-R163-01"]
test_ids: ["TEST-F2E2878DF3A00F19F08F-R163-01"]
referenced_requirement_ids: []
prior_document_sha256: "31a1db37eec6fe831b24869336d0e7c2196abfac78b11a4cfdc3da3ec5c949c2"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5b4ead3372693cfa7b3b531b0af0abb17feed8e27df9005498744f45781a5bcb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-F2E2878DF3A00F19F08F-R163-01","test":"TEST-F2E2878DF3A00F19F08F-R163-01","status":"NotRun"}]
---

# Principal, policy, keys and authenticated store profile

**Revision 039:** [Candidate profile supplement](176-sdl-pol1-syntax.md) narrows the initial gate without silently enabling previously unsupported capabilities.

**Revision 038:** [AUTH1](172-auth1-permission-and-policy-decision.md) controls scoped role and attribute decisions, [query enforcement](173-auth1-row-field-and-plan-obligations.md), and [atomic revocation](174-auth1-live-revocation-and-publication.md) for the first local profile.

**Revision 037 controlling protected format:** [P1R1](168-p1r1-protected-object-format.md) uses required bits 0 and 8, immutable key-slot identity, and off-object contextual wrapping. The inline-wrapped bit-0-only P1 text below is a superseded historical sketch, not a supported format. [Rotation](169-p1r1-key-registry-and-rotation.md) and [authority/restore](170-p1r1-authority-backup-and-restore.md) control current lifecycle and publication.

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Require independently reviewed Safe Rust-only cryptographic/TLS dependency path for enabled profile; disable if no qualified provider, never downgrade transport/storage security.

**Owners:** security, governance, platform. **G2 local scoped authorizer, G3 protected and network.** External provider is opt-in. No authorization result cached past its epoch.
 
PrincipalContext binds tenant, issuer, subject, session, credential expiry, grants, claims and policy epoch. G2 embedded default: explicit local capability created by authorized host/process; no anonymous full access. G3 first user entry: transport-authenticated session with configured issuer/issuer-provided opaque credential or qualified mTLS identity mapping; node certificates use different role and trust roots from user data. Fail closed on missing verifier, stale expiry or mismatched audience. Authentication cannot set user-supplied tenant as trusted; authorize scoped membership. Each access check takes operation ID and object/field/reference scope. Policy combines only verified attributes; any matching denial wins, missing required attributes fail closed. Execution applies row predicate before materialization, masks permitted columns, counts authorized rows only and protects timing/error/plan surface reasonably. Commit revalidates policy under its serialized decision. Streams refresh at batch boundaries; revoked client cannot resume old cursor.
 
Protected native profile P1 candidate: vetted ChaCha20-Poly1305 (256-bit key, 96-bit nonce) under [RFC 8439](https://www.rfc-editor.org/rfc/rfc8439). Avoid inventing crypto. Use a fresh CSPRNG-generated data key for every newly created physical file, wrap through approved KeyCustodian (development custodian synthetic only). Nonce for appendable F1 file is 4-byte zero prefix + 8-byte big-endian frame ordinal; safe only because each physical file has its own non-reused key and an ordinal is written/encrypted at most once per key, even after interruption. After crash, re-open former writable files read-only, seal validated prefix and start a fresh object/key before new writes; no resumed counter with possibly reused key. Bind store/tenant or approved shared-scope ID, writer ID, file ID, envelope kind/version, feature masks, key-id and frame prefix as AAD. Physical frame CRC checks stored payload; confirm AEAD before decoding contents. Never use file-derived predictable keys or globally shared production fallback. S1 audit/checkpoint signatures use approved custodian; suggested Ed25519 public verification [RFC 8032](https://www.rfc-editor.org/rfc/rfc8032) only when signed audit profile enabled. File wraps/manifest authority must also be authenticated, preventing misbinding or fallback to older trusted-but-stale metadata.
 
Keys are Wrap→Active→ReadOnly→Retired→Destroyed with eviction/retention policy, never delete a needed backup authority silently. Rotate by writing successors then publishing version/rewrapping existing file keys with audited transaction. Compromised trust anchor or eligible key missing returns Denied/Unavailable and stops protected write. Operator mints permissions, keys and identity providers externally; no fixed global ADMIN identity.
 
## Required tests
Cross-tenant access via query, explain, stats, restore, index, CDC, idempotency lookup. Policy revocation during Tx and stream. Validate library vectors, modified AAD/tag, failed rotation, cloned writer identity/new key, no repeated ordinal/key after power cut, missing keys, authorization test at every adapter before production.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L13: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L20: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: Principal, policy, keys and authenticated store profile | Review section |
| Errors | L13: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L19: Required tests | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected candidate composition boundary. Keep P1R1, D1C-ID1 and B1-ID1/H1-ID1 separately identified. A future protected strong-ID profile is a distinct candidate; do not assign a mode, required bit, wire kind or Cargo feature here. Its first admissible native store target shall require the three independent proofs (1) current scoped authority and policy/fence; (2) qualified authenticated bytes and custody/registry linkage; (3) complete allocation ledger and logical/outcome witnesses of that same root. The typed decision input must distinguish previous and successor authority generation, writer fence, active key epoch, policy generation, exact protected frontier (object identity, offset/ordinal) and allocation H/coverage/digest from visible F/E and terminal outcome. Root CAS is the linearization boundary after required storage barriers; allocation-only successor increments authority generation and H but not F/E. No key/nonce stream reuse after uncertain publication. Initial offline protection requires independently rooted monotonic freshness outside the rollback domain; an ordinary filesystem, cached signed root, wall clock or structural digest is not that authority. A future independently operated wire custody provider is only an option after its exact transport, identity, proof/freshness and custody qualifications, not permission to bypass P-SAFE or to transmit keys. Source audit of two common AEAD dependency families in the Safe Rust contract records concrete disqualifying paths; no crypto package is selected.

Controlling design references: [168-p1r1-protected-object-format.md](168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](214-p012-protected-wal-frontier.md) · [52-safe-rust-and-contract-governance.md](52-safe-rust-and-contract-governance.md) · [169-p1r1-key-registry-and-rotation.md](169-p1r1-key-registry-and-rotation.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md).

**REQ-F2E2878DF3A00F19F08F-R163-01.** For the prospective protected strong-ID combination the admission owner MUST require jointly matched current scope, authority, authenticated extent, custody/registry, and complete allocation/outcome witnesses under one exact registered profile; no plaintext fallback or implication from a prior D4 handoff.

**TEST-F2E2878DF3A00F19F08F-R163-01 (NotRun; verifies REQ-F2E2878DF3A00F19F08F-R163-01).** NotRun: present a P1R1 authenticated manifest with valid current-key proof but only live-ID maximum H instead of the complete reservation history; refuse the combined profile before issuing or revealing an ID; mode3 plaintext remains separately available only if explicitly selected.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
